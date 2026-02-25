use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::GenericParam variants ===

/// Returns the discriminant for [`syn::GenericParam::Lifetime`] (e.g. `'a`).
pub fn generic_param_lifetime_discriminant() -> Discriminant<syn::GenericParam> {
    let param: syn::GenericParam = parse_quote! { 'a };
    discriminant(&param)
}

/// Returns the discriminant for [`syn::GenericParam::Type`] (e.g. `T`).
pub fn generic_param_type_discriminant() -> Discriminant<syn::GenericParam> {
    let param: syn::GenericParam = parse_quote! { T };
    discriminant(&param)
}

/// Returns the discriminant for [`syn::GenericParam::Const`] (e.g. `const N: usize`).
pub fn generic_param_const_discriminant() -> Discriminant<syn::GenericParam> {
    let param: syn::GenericParam = parse_quote! { const N: usize };
    discriminant(&param)
}

// === syn::GenericParam variants ===
