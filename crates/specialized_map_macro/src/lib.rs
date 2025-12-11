//!   Procedural macro for generating type-specialized map wrappers.
//!
//!  This crate provides the `specialized_map!  ` macro which generates
//! strongly-typed wrappers around `AnyMap` for improved type safety
//!   and ergonomics.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, parse_quote_spanned,
    punctuated::Punctuated,
    spanned::Spanned,
    Attribute, Generics, Ident, Token, Type, Visibility, WhereClause, WherePredicate,
};

/// Generates one or more specialized map types.
///
/// # Syntax
///
/// ```ignore
/// specialized_map! {
///     #[attributes...]
///     [visibility] Name<T, U, ...> map of Type [as Trait] where T: Bound, ...  ;
///
///     #[attributes...]
///     [visibility] AnotherName<V> map of AnotherType as AnotherTrait;
/// }
/// ```
///
/// # Trait Specification
///
/// You can optionally specify a trait for the underlying map implementation with the `as Trait` syntax.
/// When specified, the inner map will be `Map<dyn Trait>` instead of the default `AnyMap` (`Map<dyn Any>`):
///
/// ```ignore
/// specialized_map! {
///     // Uses AnyMap (Map<dyn Any>) internally
///     pub ComponentMap<T: Component> map of T;
///
///     // Uses Map<dyn Storage> internally
///     pub ResourceMap<R> map of R as Storage;
///
///     // Uses Map<dyn CloneableResource> internally
///     pub CloneableResourceMap<R> map of R as CloneableResource where R: Send + Sync;
/// }
/// ```
///
/// # Attributes
///
/// Attributes placed on a definition are forwarded to the generated struct.
/// Common uses include:
///
/// - `#[derive(...  )]` - Derive additional traits
/// - `#[doc = "..."]` or `/// ... ` - Documentation comments
/// - `#[cfg(... )]` - Conditional compilation
/// - `#[allow(...)]` / `#[warn(...)]` - Lint controls
///
/// # Examples
///
/// ```ignore
/// use specialized_map::specialized_map;
///
/// specialized_map! {
///     /// A map for storing game components by type.
///     #[derive(Clone)]
///     pub ComponentMap<T: Component> map of T;
///
///     /// Resource storage with a custom trait.
///     #[cfg(feature = "threaded")]
///     pub(crate) ResourceMap<R: Resource> map of R as Resource where R: Send + Sync;
/// }
/// ```
#[proc_macro]
pub fn specialized_map(input: TokenStream) -> TokenStream {
    let maps = parse_macro_input!(input as SpecializedMaps);

    let expanded = maps
        .items
        .into_iter()
        . map(|map| map.expand())
        .collect::<Vec<_>>();

    quote! {
        #(#expanded)*
    }
        . into()
}

// ============================================================================
// Parsing
// ============================================================================

/// A collection of specialized map definitions.
struct SpecializedMaps {
    items: Vec<SpecializedMap>,
}

impl Parse for SpecializedMaps {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let punctuated: Punctuated<SpecializedMap, Token![;]> =
            Punctuated::parse_terminated(input)?;

        let items: Vec<_> = punctuated.into_iter(). collect();

        if items.is_empty() {
            return Err(syn::Error::new(
                input.span(),
                "expected at least one specialized map definition",
            ));
        }

        Ok(Self { items })
    }
}

/// A single specialized map definition.
///
/// Parses: `#[attributes]* [visibility] Name<Generics> map of Type [as Trait] [where Clause]`
struct SpecializedMap {
    attributes: Vec<Attribute>,
    visibility: Visibility,
    name: Ident,
    generics: Generics,
    value_type: Type,
    as_trait: Option<Type>,
    where_clause: Option<WhereClause>,
}

impl Parse for SpecializedMap {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attributes: Vec<Attribute> = input.call(Attribute::parse_outer)?;
        let visibility: Visibility = input. parse()?;
        let name: Ident = input.parse()?;
        let generics: Generics = input.parse()? ;

        input.parse::<kw::map>()?;
        input.parse::<kw::of>()?;
        let value_type: Type = input.parse()?;

        // Parse optional `as Trait` clause
        let as_trait: Option<Type> = if input. peek(Token![as]) {
            input.parse::<Token![as]>()?;
            Some(input.parse()?)
        } else {
            None
        };

        let where_clause: Option<WhereClause> = if input.peek(Token![where]) {
            Some(input.parse()?)
        } else {
            None
        };

        Ok(Self {
            attributes,
            visibility,
            name,
            generics,
            value_type,
            as_trait,
            where_clause,
        })
    }
}

// ============================================================================
// Attribute Classification
// ============================================================================

/// Categories of attributes for selective forwarding.
struct ClassifiedAttributes {
    /// Attributes to apply to the struct definition (derive, cfg, doc, etc.)
    struct_attrs: Vec<Attribute>,
    /// Attributes to apply to the impl block (cfg only)
    impl_attrs: Vec<Attribute>,
}

impl ClassifiedAttributes {
    /// Classifies attributes into appropriate categories.
    fn from_attributes(attributes: Vec<Attribute>) -> Self {
        let mut struct_attrs = Vec::new();
        let mut impl_attrs = Vec::new();

        for attr in attributes {
            // cfg attributes need to be on both struct and impl
            if attr.path().is_ident("cfg") {
                impl_attrs.push(attr. clone());
                struct_attrs.push(attr);
            }
            // All other attributes go on the struct only
            else {
                struct_attrs. push(attr);
            }
        }

        Self {
            struct_attrs,
            impl_attrs,
        }
    }
}

// ============================================================================
// Code Generation
// ============================================================================

impl SpecializedMap {
    /// Expands this definition into the generated code.
    fn expand(self) -> proc_macro2::TokenStream {
        let Self {
            attributes,
            visibility,
            name,
            generics,
            value_type,
            as_trait,
            where_clause,
        } = self;

        let classified = ClassifiedAttributes::from_attributes(attributes);
        let struct_attrs = &classified.struct_attrs;
        let impl_attrs = &classified.impl_attrs;

        let generics = merge_generics(generics, where_clause, &value_type, as_trait. as_ref());
        let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();

        // Generate a unique internal type name to avoid conflicts
        let phantom_name = format_ident!("__{}Phantom", name);

        // Determine if we need PhantomData for unused generic parameters
        let phantom_struct = Self::generate_phantom_struct(&generics, &phantom_name, impl_attrs);

        // Generate different code based on whether `as Trait` is specified
        if let Some(trait_type) = as_trait {
            quote! {
                #phantom_struct

                #(#struct_attrs)*
                #visibility struct #name {
                    inner: ::specialized_map::anymap::Map<dyn #trait_type>,
                }

                #(#impl_attrs)*
                impl #name {
                    /// Creates a new empty map.
                    #[inline]
                    pub fn new() -> Self {
                        Self {
                            inner: ::specialized_map::anymap::Map::<dyn #trait_type>::new(),
                        }
                    }

                    /// Creates a new empty map with the specified capacity.
                    #[inline]
                    pub fn with_capacity(capacity: usize) -> Self {
                        Self {
                            inner: ::specialized_map::anymap::Map::<dyn #trait_type>::with_capacity(capacity),
                        }
                    }

                    /// Returns a reference to the value of type `T`, if present.
                    #[inline]
                    pub fn get #impl_generics (&self) -> ::core::option::Option<&#value_type> #where_clause {
                        self.inner. get::<#value_type>()
                    }

                    /// Returns a mutable reference to the value of type `T`, if present.
                    #[inline]
                    pub fn get_mut #impl_generics (&mut self) -> ::core::option::Option<&mut #value_type> #where_clause {
                        self.inner.get_mut::<#value_type>()
                    }

                    /// Inserts a value of type `T`, returning the previous value if present.
                    #[inline]
                    pub fn insert #impl_generics (&mut self, value: #value_type) -> ::core::option::Option<#value_type> #where_clause {
                        self.inner.insert(value)
                    }

                    /// Removes and returns the value of type `T`, if present.
                    #[inline]
                    pub fn remove #impl_generics (&mut self) -> ::core::option::Option<#value_type> #where_clause {
                        self.inner. remove::<#value_type>()
                    }

                    /// Returns `true` if the map contains a value of type `T`.
                    #[inline]
                    pub fn contains #impl_generics (&self) -> bool #where_clause {
                        self.inner.contains::<#value_type>()
                    }

                    /// Gets the entry for the value of type `T` for in-place manipulation.
                    #[inline]
                    pub fn entry #impl_generics (
                        &mut self,
                    ) -> ::specialized_map::anymap::Entry<'_, dyn #trait_type, #value_type> #where_clause {
                        self.inner.entry::<#value_type>()
                    }

                    /// Returns the number of elements in the map.
                    #[inline]
                    pub fn len(&self) -> usize {
                        self. inner.len()
                    }

                    /// Returns `true` if the map contains no elements.
                    #[inline]
                    pub fn is_empty(&self) -> bool {
                        self.inner.is_empty()
                    }

                    /// Clears the map, removing all values.
                    #[inline]
                    pub fn clear(&mut self) {
                        self.inner.clear()
                    }

                    /// Returns the number of elements the map can hold without reallocating.
                    #[inline]
                    pub fn capacity(&self) -> usize {
                        self.inner. capacity()
                    }

                    /// Reserves capacity for at least `additional` more elements.
                    #[inline]
                    pub fn reserve(&mut self, additional: usize) {
                        self.inner. reserve(additional)
                    }

                    /// Shrinks the capacity of the map as much as possible.
                    #[inline]
                    pub fn shrink_to_fit(&mut self) {
                        self.inner.shrink_to_fit()
                    }

                    #[inline]
                    pub fn as_ref(&self) -> &::specialized_map::anymap::raw::RawMap<dyn #trait_type> {
                        self.inner.as_ref()
                    }

                    #[inline]
                    pub fn as_mut(&mut self) -> &mut ::specialized_map::anymap::raw::RawMap<dyn #trait_type> {
                        self.inner.as_mut()
                    }
                }

                #(#impl_attrs)*
                impl ::core::default::Default for #name {
                    #[inline]
                    fn default() -> Self {
                        Self::new()
                    }
                }

                #(#impl_attrs)*
                impl ::core::fmt::Debug for #name {
                    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        f.debug_struct(::core::stringify!(#name))
                            .field("len", &self.len())
                            . field("capacity", &self.capacity())
                            . finish_non_exhaustive()
                    }
                }
            }
        } else {
            quote! {
                #phantom_struct

                #(#struct_attrs)*
                #visibility struct #name {
                    inner: ::specialized_map::anymap::AnyMap,
                }

                #(#impl_attrs)*
                impl #name {
                    /// Creates a new empty map.
                    #[inline]
                    pub fn new() -> Self {
                        Self {
                            inner: ::specialized_map::anymap::AnyMap::new(),
                        }
                    }

                    /// Creates a new empty map with the specified capacity.
                    #[inline]
                    pub fn with_capacity(capacity: usize) -> Self {
                        Self {
                            inner: ::specialized_map::anymap::AnyMap::with_capacity(capacity),
                        }
                    }

                    /// Returns a reference to the value of type `T`, if present.
                    #[inline]
                    pub fn get #impl_generics (&self) -> ::core::option::Option<&#value_type> #where_clause {
                        self.inner.get::<#value_type>()
                    }

                    /// Returns a mutable reference to the value of type `T`, if present.
                    #[inline]
                    pub fn get_mut #impl_generics (&mut self) -> ::core::option::Option<&mut #value_type> #where_clause {
                        self.inner.get_mut::<#value_type>()
                    }

                    /// Inserts a value of type `T`, returning the previous value if present.
                    #[inline]
                    pub fn insert #impl_generics (&mut self, value: #value_type) -> ::core::option::Option<#value_type> #where_clause {
                        self.inner. insert(value)
                    }

                    /// Removes and returns the value of type `T`, if present.
                    #[inline]
                    pub fn remove #impl_generics (&mut self) -> ::core::option::Option<#value_type> #where_clause {
                        self.inner.remove::<#value_type>()
                    }

                    /// Returns `true` if the map contains a value of type `T`.
                    #[inline]
                    pub fn contains #impl_generics (&self) -> bool #where_clause {
                        self. inner.contains::<#value_type>()
                    }

                    /// Gets the entry for the value of type `T` for in-place manipulation.
                    #[inline]
                    pub fn entry #impl_generics (
                        &mut self,
                    ) -> ::specialized_map::anymap::Entry<'_, dyn ::specialized_map::anymap::any::Any, #value_type> #where_clause {
                        self.inner. entry::<#value_type>()
                    }

                    /// Returns the number of elements in the map.
                    #[inline]
                    pub fn len(&self) -> usize {
                        self.inner.len()
                    }

                    /// Returns `true` if the map contains no elements.
                    #[inline]
                    pub fn is_empty(&self) -> bool {
                        self. inner.is_empty()
                    }

                    /// Clears the map, removing all values.
                    #[inline]
                    pub fn clear(&mut self) {
                        self.inner.clear()
                    }

                    /// Returns the number of elements the map can hold without reallocating.
                    #[inline]
                    pub fn capacity(&self) -> usize {
                        self.inner. capacity()
                    }

                    /// Reserves capacity for at least `additional` more elements.
                    #[inline]
                    pub fn reserve(&mut self, additional: usize) {
                        self. inner.reserve(additional)
                    }

                    /// Shrinks the capacity of the map as much as possible.
                    #[inline]
                    pub fn shrink_to_fit(&mut self) {
                        self. inner.shrink_to_fit()
                    }

                    #[inline]
                    pub fn as_ref(&self) -> &::specialized_map::anymap::raw::RawMap<dyn ::specialized_map::anymap::any::Any> {
                        self.inner.as_ref()
                    }

                    #[inline]
                    pub fn as_mut(&mut self) -> &mut ::specialized_map::anymap::raw::RawMap<dyn ::specialized_map::anymap::any::Any> {
                        self.inner.as_mut()
                    }
                }

                #(#impl_attrs)*
                impl ::core::default::Default for #name {
                    #[inline]
                    fn default() -> Self {
                        Self::new()
                    }
                }

                #(#impl_attrs)*
                impl ::core::fmt::Debug for #name {
                    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        f.debug_struct(::core::stringify!(#name))
                            .field("len", &self.len())
                            . field("capacity", &self.capacity())
                            .finish_non_exhaustive()
                    }
                }
            }
        }
    }

    /// Generates a phantom struct to hold generic parameters.
    fn generate_phantom_struct(
        generics: &Generics,
        phantom_name: &Ident,
        impl_attrs: &[Attribute],
    ) -> proc_macro2::TokenStream {
        if generics.params.is_empty() {
            return quote! {};
        }

        // Extract just the type/lifetime parameters for the phantom struct
        let phantom_params: Vec<_> = generics
            . params
            .iter()
            .map(|param| match param {
                syn::GenericParam::Type(ty) => {
                    let ident = &ty.ident;
                    quote! { *const #ident }
                }
                syn::GenericParam::Lifetime(lt) => {
                    let lifetime = &lt.lifetime;
                    quote! { &#lifetime () }
                }
                syn::GenericParam::Const(c) => {
                    let ident = &c.ident;
                    quote! { [(); #ident] }
                }
            })
            . collect();

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        quote! {
            #[doc(hidden)]
            #[allow(dead_code, non_camel_case_types)]
            #(#impl_attrs)*
            struct #phantom_name #impl_generics (
                #(#phantom_params),*
            ) #where_clause;
        }
    }
}

/// Merges generics with an optional where clause and adds the appropriate bounds.
/// If a trait is specified via `as Trait`, adds that trait bound instead of `Any`.
fn merge_generics(
    mut generics: Generics,
    additional_where: Option<WhereClause>,
    value_type: &Type,
    as_trait: Option<&Type>,
) -> Generics {
    // Ensure we have a where clause to work with
    generics.make_where_clause();

    // Add predicates from the user-provided where clause
    if let Some(additional) = additional_where {
        extend_where_clause(&mut generics, additional. predicates);
    }

    // Add the required bound for the value type
    let type_bound: WherePredicate = if let Some(trait_type) = as_trait {
        // When using `as Trait`, the value type must implement that trait
        parse_quote_spanned! {
            trait_type. span() =>
            #value_type: #trait_type
        }
    } else {
        // Default: value type must implement Any
        parse_quote_spanned! {
            value_type. span() =>
            #value_type: ::specialized_map::anymap::any::Any
        }
    };

    generics
        .where_clause
        . as_mut()
        .expect("where clause was created above")
        .predicates
        .push(type_bound);

    generics
}

/// Extends a where clause with additional predicates.
fn extend_where_clause(
    generics: &mut Generics,
    predicates: Punctuated<WherePredicate, Token![,]>,
) {
    match &mut generics. where_clause {
        Some(where_clause) => {
            where_clause. predicates.extend(predicates);
        }
        None => {
            generics.where_clause = Some(WhereClause {
                where_token: Default::default(),
                predicates,
            });
        }
    }
}

mod kw {
    syn::custom_keyword!(of);
    syn::custom_keyword!(map);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let input: proc_macro2::TokenStream = quote! {
            pub MyMap<T: Clone> map of T
        };

        let result: SpecializedMap = syn::parse2(input).unwrap();
        assert_eq!(result.name, "MyMap");
        assert!(result.attributes.is_empty());
        assert!(result.as_trait.is_none());
    }

    #[test]
    fn test_parse_with_attributes() {
        let input: proc_macro2::TokenStream = quote! {
            /// Documentation
            #[derive(Clone)]
            #[cfg(feature = "test")]
            pub MyMap<T> map of T
        };

        let result: SpecializedMap = syn::parse2(input).unwrap();
        assert_eq!(result. name, "MyMap");
        assert_eq!(result.attributes.len(), 3);
    }

    #[test]
    fn test_parse_multiple() {
        let input: proc_macro2::TokenStream = quote! {
            pub MapA<T> map of T;
            pub MapB<U> map of U;
        };

        let result: SpecializedMaps = syn::parse2(input).unwrap();
        assert_eq!(result. items.len(), 2);
    }

    #[test]
    fn test_parse_with_where_clause() {
        let input: proc_macro2::TokenStream = quote!  {
            pub MyMap<T> map of T where T: Send + Sync
        };

        let result: SpecializedMap = syn::parse2(input).unwrap();
        assert!(result.where_clause.is_some());
    }

    #[test]
    fn test_parse_with_as_trait() {
        let input: proc_macro2::TokenStream = quote!  {
            pub MyMap<T> map of T as Storage
        };

        let result: SpecializedMap = syn::parse2(input). unwrap();
        assert!(result.as_trait.is_some());
    }

    #[test]
    fn test_parse_with_as_trait_and_where_clause() {
        let input: proc_macro2::TokenStream = quote!  {
            pub MyMap<T> map of T as Storage where T: Send + Sync
        };

        let result: SpecializedMap = syn::parse2(input).unwrap();
        assert!(result.as_trait. is_some());
        assert!(result. where_clause.is_some());
    }

    #[test]
    fn test_classify_cfg_attribute() {
        let input: proc_macro2::TokenStream = quote! {
            #[cfg(feature = "test")]
            #[derive(Clone)]
            pub MyMap<T> map of T
        };

        let result: SpecializedMap = syn::parse2(input).unwrap();
        let classified = ClassifiedAttributes::from_attributes(result.attributes);

        // cfg goes to both, derive only to struct
        assert_eq!(classified. struct_attrs.len(), 2);
        assert_eq!(classified.impl_attrs.len(), 1);
    }

    #[test]
    fn test_empty_input_error() {
        let input: proc_macro2::TokenStream = quote! {};
        let result: syn::Result<SpecializedMaps> = syn::parse2(input);
        assert!(result.is_err());
    }
}