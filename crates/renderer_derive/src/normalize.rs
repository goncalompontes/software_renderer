use crate::shared::type_contains_ident;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Field, Fields, GenericParam};

pub(crate) fn derive_normalize_impl(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let data_struct = match &input.data {
        Data::Struct(data) => data,
        Data::Enum(_) => {
            return Err(syn::Error::new_spanned(
                input,
                format!(
                    "cannot derive `Normalizable` for enum `{}`\n\
                     help: `Normalizable` can only be derived for structs",
                    name
                ),
            ));
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                input,
                format!(
                    "cannot derive `Normalizable` for union `{}`\n\
                     help: `Normalizable` can only be derived for structs",
                    name
                ),
            ));
        }
    };

    let normalized_fields = generate_normalize_fields(&data_struct.fields)?;
    let generics = add_normalize_trait_bounds(&input.generics, &data_struct.fields)?;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics ::renderer::Normalizable for #name #ty_generics #where_clause {
            #[inline]
            fn normalize(self) -> Self {
                #normalized_fields
            }
        }
    })
}

enum NormalizeMode {
    Standard,
    Ignore,
}

impl Default for NormalizeMode {
    fn default() -> Self {
        Self::Standard
    }
}

fn parse_normalize_attrs(field: &Field) -> syn::Result<NormalizeMode> {
    let mut mode: Option<(NormalizeMode, proc_macro2::Span)> = None;

    for attr in &field.attrs {
        let new_mode = if attr.path().is_ident("skip_normalization") {
            Some((NormalizeMode::Ignore, attr.path().span()))
        } else { None };

        if let Some((_, prev_span)) = &mode {
            let mut err = syn::Error::new(attr.span(), "conflicting interpolate attribute");
            err.combine(syn::Error::new(*prev_span, "previous attribute defined here"));
            return Err(err);
        }

        if let Some((new, span)) = new_mode {
            if let Some((_, prev_span)) = &mode {
                let mut err = syn::Error::new(span, "conflicting interpolate attribute");
                err.combine(syn::Error::new(*prev_span, "previous attribute defined here"));
                return Err(err);
            }
            mode = Some((new, span));
        }
    }

    Ok(mode.map(|(m, _)| m).unwrap_or_default())
}

fn generate_normalize_field_value(
    field_access: proc_macro2::TokenStream,
    field_type: &syn::Type,
    mode: &NormalizeMode,
) -> proc_macro2::TokenStream {
    let type_span = field_type.span();

    match mode {
        NormalizeMode::Standard => {
            quote_spanned! { type_span =>
                {
                    fn __assert_normalizable<__T: ::renderer::Normalizable>() {}
                    __assert_normalizable::<#field_type>();
                    <#field_type as ::renderer::Normalizable>::normalize(#field_access)
                }
            }
        }
        NormalizeMode::Ignore => {
            quote_spanned! { type_span =>
                #field_access
            }
        }
    }
}

fn generate_normalize_fields(fields: &Fields) -> syn::Result<proc_macro2::TokenStream> {
    match fields {
        Fields::Named(fields) => {
            let normalizations = fields
                .named
                .iter()
                .map(|field| {
                    let field_name = field.ident.as_ref().unwrap();
                    let field_type = &field.ty;
                    let mode = parse_normalize_attrs(field)?;
                    let value = generate_normalize_field_value(
                        quote! { self.#field_name },
                        field_type,
                        &mode,
                    );
                    Ok(quote! { #field_name: #value })
                })
                .collect::<syn::Result<Vec<_>>>()?;

            Ok(quote! { Self { #(#normalizations),* } })
        }
        Fields::Unnamed(fields) => {
            let normalizations = fields
                .unnamed
                .iter()
                .enumerate()
                .map(|(i, field)| {
                    let index = syn::Index::from(i);
                    let field_type = &field.ty;
                    let mode = parse_normalize_attrs(field)?;
                    let value =
                        generate_normalize_field_value(quote! { self.#index }, field_type, &mode);
                    Ok(value)
                })
                .collect::<syn::Result<Vec<_>>>()?;

            Ok(quote! { Self(#(#normalizations),*) })
        }
        Fields::Unit => Ok(quote! { Self }),
    }
}

fn requires_normalize_bound(mode: &NormalizeMode) -> bool {
    matches!(mode, NormalizeMode::Standard)
}

fn add_normalize_trait_bounds(
    generics: &syn::Generics,
    fields: &Fields,
) -> syn::Result<syn::Generics> {
    let mut generics = generics.clone();

    let normalized_types: Vec<_> = match fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .filter_map(|f| {
                parse_normalize_attrs(f)
                    .ok()
                    .filter(requires_normalize_bound)
                    .map(|_| &f.ty)
            })
            .collect(),
        Fields::Unnamed(fields) => fields
            .unnamed
            .iter()
            .filter_map(|f| {
                parse_normalize_attrs(f)
                    .ok()
                    .filter(requires_normalize_bound)
                    .map(|_| &f.ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    for param in &mut generics.params {
        if let GenericParam::Type(type_param) = param {
            let ident = &type_param.ident;
            let is_used = normalized_types
                .iter()
                .any(|ty| type_contains_ident(ty, ident));

            if is_used {
                type_param
                    .bounds
                    .push(syn::parse_quote!(::renderer::Normalizable));
            }
        }
    }

    Ok(generics)
}
