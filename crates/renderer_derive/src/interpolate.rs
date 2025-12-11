use crate::shared::type_contains_ident;
use quote::{quote, quote_spanned};
use syn::{spanned::Spanned, Data, DeriveInput, Field, Fields, GenericParam};

pub(crate) fn derive_interpolate_impl(
    input: &DeriveInput,
) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let data_struct = match &input.data {
        Data::Struct(data) => data,
        Data::Enum(_) => {
            return Err(syn::Error::new_spanned(
                input,
                format!(
                    "cannot derive `Interpolable` for enum `{}`\n\
                     help: `Interpolable` can only be derived for structs",
                    name
                ),
            ));
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                input,
                format!(
                    "cannot derive `Interpolable` for union `{}`\n\
                     help: `Interpolable` can only be derived for structs",
                    name
                ),
            ));
        }
    };

    let interpolated_fields = generate_interpolate_fields(name, &input.generics, &data_struct.fields)?;
    let generics = add_interpolate_trait_bounds(&input.generics, &data_struct.fields)?;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics ::renderer::Interpolable for #name #ty_generics #where_clause {
            #[inline]
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::redundant_closure_call)]
            fn interpolate(
                a: &Self,
                b: &Self,
                c: &Self,
                weights: ::glam::Vec3,
            ) -> Self {
                #interpolated_fields
            }
        }
    })
}

enum CustomInterpolator {
    Path(syn::Path),
    Closure(syn::ExprClosure),
}

enum InterpolateMode {
    Standard,
    Normalize,
    Ignore,
    Custom {
        interpolator: CustomInterpolator,
        span: proc_macro2::Span,
    },
}

impl Default for InterpolateMode {
    fn default() -> Self {
        Self::Standard
    }
}

fn parse_interpolate_attrs(field: &Field) -> syn::Result<InterpolateMode> {
    let mut mode: Option<(InterpolateMode, proc_macro2::Span)> = None;

    for attr in &field.attrs {
        let new_mode = if attr.path().is_ident("skip_interpolation") {
            Some((InterpolateMode::Ignore, attr.path().span()))
        } else if attr.path().is_ident("normalize_interpolation") {
            Some((InterpolateMode::Normalize, attr.path().span()))
        } else if attr.path().is_ident("interpolate_with") {
            let expr: syn::Expr = attr.parse_args(). map_err(|_| {
                syn::Error::new(
                    attr.span(),
                    "invalid expression \n\
                     help: expected `#[interpolate_with(path::to::function)]` or `#[interpolate_with(|a, b, c, weights| ... )]`",
                )
            })?;

            let interpolator = match expr {
                syn::Expr::Path(expr_path) => CustomInterpolator::Path(expr_path.path),
                syn::Expr::Closure(closure) => {
                    if closure.inputs.len() != 4 {
                        return Err(syn::Error::new(
                            closure.span(),
                            format!(
                                "closure must have exactly 4 parameters (a, b, c, weights) \n\
                                 help: found {} parameters",
                                closure.inputs.len()
                            ),
                        ));
                    }
                    CustomInterpolator::Closure(closure)
                }
                _ => {
                    return Err(syn::Error::new(
                        expr.span(),
                        "expected a function path or closure \n\
                         help: use `#[interpolate_with(path::to::function)]` or `#[interpolate_with(|a, b, c, weights| ... )]`",
                    ));
                }
            };

            Some((
                InterpolateMode::Custom {
                    interpolator,
                    span: attr.path().span(),
                },
                attr.path().span(),
            ))
        } else {
            return Err(syn::Error::new(
                attr.path().span(),
                "unknown interpolate attribute \n\
                 help: valid attributes are: `skip_interpolation`, `normalize_interpolation` or `interpolate_with`",
            ));
        };

        if let Some((new, span)) = new_mode {
            if let Some((_, prev_span)) = &mode {
                let mut err = syn::Error::new(span, "conflicting interpolate attribute");
                err.combine(syn::Error::new(
                    *prev_span,
                    "previous attribute defined here",
                ));
                return Err(err);
            }
            mode = Some((new, span));
        }
    }

    Ok(mode.map(|(m, _)| m).unwrap_or_default())
}

fn generate_interpolate_field_value(
    field_access_a: proc_macro2::TokenStream,
    field_access_b: proc_macro2::TokenStream,
    field_access_c: proc_macro2::TokenStream,
    field_type: &syn::Type,
    mode: &InterpolateMode,
    self_ty: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let type_span = field_type.span();

    match mode {
        InterpolateMode::Standard => {
            quote_spanned! { type_span =>
                {
                    fn __assert_interpolable<__T: ::renderer::Interpolable>() {}
                    __assert_interpolable::<#field_type>();
                    <#field_type as ::renderer::Interpolable>::interpolate(
                        &#field_access_a,
                        &#field_access_b,
                        &#field_access_c,
                        weights,
                    )
                }
            }
        }
        InterpolateMode::Normalize => {
            quote_spanned! { type_span =>
                {
                    fn __assert_interpolable<__T: ::renderer::Interpolable>() {}
                    fn __assert_normalizable<__T: ::renderer::Normalizable>() {}
                    __assert_interpolable::<#field_type>();
                    __assert_normalizable::<#field_type>();
                    <#field_type as ::renderer::Normalizable>::normalize(
                        <#field_type as ::renderer::Interpolable>::interpolate(
                            &#field_access_a,
                            &#field_access_b,
                            &#field_access_c,
                            weights,
                        )
                    )
                }
            }
        }
        InterpolateMode::Ignore => {
            quote_spanned! { type_span =>
                {
                    fn __assert_clone<__T: ::core::clone::Clone>() {}
                    __assert_clone::<#field_type>();
                    <#field_type as ::core::clone::Clone>::clone(&#field_access_a)
                }
            }
        }
        InterpolateMode::Custom { interpolator, span } => {
            let span = *span;
            match interpolator {
                CustomInterpolator::Path(path) => {
                    println!("path!");
                    quote_spanned! { span =>
                        {
                            #[inline(always)]
                            fn __assert_interpolate_fn<__T>(
                                f: fn(&__T, &__T, &__T, ::glam::Vec3) -> __T,
                            ) -> fn(&__T, &__T, &__T, ::glam::Vec3) -> __T {
                                f
                            }
                            __assert_interpolate_fn::<#field_type>(#path)(
                                &#field_access_a,
                                &#field_access_b,
                                &#field_access_c,
                                weights,
                            )
                        }
                    }
                }
                CustomInterpolator::Closure(closure) => {
                    let params: Vec<_> = closure.inputs.iter().collect();
                    let body = &closure.body;

                    quote_spanned! { span =>
                        {
                            #[inline(always)]
                            fn __custom_interpolate(
                                a: &#field_type,
                                b: &#field_type,
                                c: &#field_type,
                                weights: ::glam::Vec3,
                                f: impl FnOnce(&#field_type, &#field_type, &#field_type, ::glam::Vec3) -> #field_type,
                            ) -> #field_type {
                                f(a, b, c, weights)
                            }
                            __custom_interpolate(&#field_access_a, &#field_access_b, &#field_access_c, weights, |#(#params,)*| #body)
                        }
                    }
                }
            }
        }
    }
}

fn generate_interpolate_fields(
    name: &syn::Ident,
    generics: &syn::Generics,
    fields: &Fields,
) -> syn::Result<proc_macro2::TokenStream> {
    let (_, ty_generics, _) = generics.split_for_impl();
    let self_ty = quote! { #name #ty_generics };

    match fields {
        Fields::Named(fields) => {
            let interpolations = fields
                .named
                .iter()
                .map(|field| {
                    let field_name = field.ident.as_ref().unwrap();
                    let field_type = &field.ty;
                    let mode = parse_interpolate_attrs(field)?;
                    let value = generate_interpolate_field_value(
                        quote! { a.#field_name },
                        quote! { b.#field_name },
                        quote! { c.#field_name },
                        field_type,
                        &mode,
                        &self_ty
                    );
                    Ok(quote! { #field_name: #value })
                })
                .collect::<syn::Result<Vec<_>>>()?;

            Ok(quote! { Self { #(#interpolations),* } })
        }
        Fields::Unnamed(fields) => {
            let interpolations = fields
                .unnamed
                .iter()
                .enumerate()
                .map(|(i, field)| {
                    let index = syn::Index::from(i);
                    let field_type = &field.ty;
                    let mode = parse_interpolate_attrs(field)?;
                    let value = generate_interpolate_field_value(
                        quote! { a.#index },
                        quote! { b.#index },
                        quote! { c.#index },
                        field_type,
                        &mode,
                        &self_ty
                    );
                    Ok(value)
                })
                .collect::<syn::Result<Vec<_>>>()?;

            Ok(quote! { Self(#(#interpolations),*) })
        }
        Fields::Unit => Ok(quote! { Self }),
    }
}

fn requires_interpolate_bound(mode: &InterpolateMode) -> bool {
    matches!(mode, InterpolateMode::Standard | InterpolateMode::Normalize)
}

fn add_interpolate_trait_bounds(
    generics: &syn::Generics,
    fields: &Fields,
) -> syn::Result<syn::Generics> {
    let mut generics = generics.clone();

    let interpolated_types: Vec<_> = match fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .filter_map(|f| {
                parse_interpolate_attrs(f)
                    .ok()
                    .filter(requires_interpolate_bound)
                    .map(|_| &f.ty)
            })
            .collect(),
        Fields::Unnamed(fields) => fields
            .unnamed
            .iter()
            .filter_map(|f| {
                parse_interpolate_attrs(f)
                    .ok()
                    .filter(requires_interpolate_bound)
                    .map(|_| &f.ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    for param in &mut generics.params {
        if let GenericParam::Type(type_param) = param {
            let ident = &type_param.ident;
            let is_used = interpolated_types
                .iter()
                .any(|ty| type_contains_ident(ty, ident));

            if is_used {
                type_param
                    .bounds
                    .push(syn::parse_quote!(::renderer::Interpolable));
            }
        }
    }

    Ok(generics)
}
