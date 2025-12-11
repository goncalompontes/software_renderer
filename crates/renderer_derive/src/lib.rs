use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

mod interpolate;
mod normalize;
mod shared;
mod vertex;

#[proc_macro_derive(Interpolate, attributes(skip_interpolation, normalize_interpolation, interpolate_with))]
pub fn derive_interpolate(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match interpolate::derive_interpolate_impl(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(Normalize, attributes(skip_normalization))]
pub fn derive_normalize(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match normalize::derive_normalize_impl(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(Vertex, attributes(vertex))]
pub fn derive_vertex(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    todo!()
    //match  {  }
}

