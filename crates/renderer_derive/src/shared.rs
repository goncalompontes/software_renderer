pub(crate) fn type_contains_ident(ty: &syn::Type, ident: &syn::Ident) -> bool {
    match ty {
        syn::Type::Path(type_path) => type_path. path.segments.iter().any(|seg| {
            if seg.ident == *ident {
                return true;
            }
            match &seg.arguments {
                syn::PathArguments::AngleBracketed(args) => args.args.iter().any(|arg| match arg {
                    syn::GenericArgument::Type(inner_ty) => type_contains_ident(inner_ty, ident),
                    _ => false,
                }),
                _ => false,
            }
        }),
        syn::Type::Reference(type_ref) => type_contains_ident(&type_ref.elem, ident),
        syn::Type::Slice(type_slice) => type_contains_ident(&type_slice.elem, ident),
        syn::Type::Array(type_array) => type_contains_ident(&type_array.elem, ident),
        syn::Type::Tuple(type_tuple) => type_tuple
            .elems
            .iter()
            .any(|ty| type_contains_ident(ty, ident)),
        syn::Type::Paren(type_paren) => type_contains_ident(&type_paren.elem, ident),
        syn::Type::Group(type_group) => type_contains_ident(&type_group. elem, ident),
        _ => false,
    }
}