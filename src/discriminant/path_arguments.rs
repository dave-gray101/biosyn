use std::mem::{Discriminant, discriminant};
use syn::{
    AngleBracketedGenericArguments, ParenthesizedGenericArguments, PathArguments, parse_quote,
};

// === syn::PathArguments variants ===

/// Returns the discriminant for [`syn::PathArguments::None`] (no generic arguments, e.g. `Vec`).
pub fn path_arguments_none_discriminant() -> Discriminant<PathArguments> {
    // the `None` variant has no data
    discriminant(&PathArguments::None)
}

/// Returns the discriminant for [`syn::PathArguments::AngleBracketed`] (e.g. `Vec<T>`).
pub fn path_arguments_angle_bracketed_discriminant() -> Discriminant<PathArguments> {
    let args: AngleBracketedGenericArguments = parse_quote! { <T> };
    discriminant(&PathArguments::AngleBracketed(args))
}

/// Returns the discriminant for [`syn::PathArguments::Parenthesized`] (e.g. `Fn(A) -> B`).
pub fn path_arguments_parenthesized_discriminant() -> Discriminant<PathArguments> {
    let args: ParenthesizedGenericArguments = parse_quote! { (A) -> B };
    discriminant(&PathArguments::Parenthesized(args))
}

// === end syn::PathArguments variants ===
