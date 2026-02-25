use std::mem::{Discriminant, discriminant};
use syn::{GenericArgument, parse_quote};

// === syn::GenericArgument variants ===

/// Returns the discriminant for [`syn::GenericArgument::Lifetime`] (e.g. `'a`).
pub fn generic_argument_lifetime_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { 'a };
    discriminant(&arg)
}

/// Returns the discriminant for [`syn::GenericArgument::Type`] (e.g. `u8`).
pub fn generic_argument_type_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { u8 };
    discriminant(&arg)
}

/// Returns the discriminant for [`syn::GenericArgument::Const`] (e.g. `3`).
pub fn generic_argument_const_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { 3 };
    discriminant(&arg)
}

/// Returns the discriminant for [`syn::GenericArgument::AssocType`] (e.g. `Item = u8`).
pub fn generic_argument_assoc_type_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { Item = u8 };
    discriminant(&arg)
}

/// Returns the discriminant for [`syn::GenericArgument::AssocConst`] (e.g. `PANIC = false`).
pub fn generic_argument_assoc_const_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { PANIC = false };
    discriminant(&arg)
}

/// Returns the discriminant for [`syn::GenericArgument::Constraint`] (e.g. `Item: Display`).
pub fn generic_argument_constraint_discriminant() -> Discriminant<syn::GenericArgument> {
    let arg: GenericArgument = parse_quote! { Item: Display };
    discriminant(&arg)
}

// === syn::GenericArgument variants ===
