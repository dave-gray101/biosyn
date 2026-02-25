use std::mem::{Discriminant, discriminant};
use syn::{ItemFn, Visibility, parse_quote};

// === syn::Visibility variants ===

/// Public visibility (`pub`).
pub fn visibility_public_discriminant() -> Discriminant<Visibility> {
    let item: ItemFn = parse_quote! { pub fn f() {} };
    discriminant(&item.vis)
}

/// Restricted visibility such as `pub(crate)` or `pub(in path)`.
pub fn visibility_restricted_discriminant() -> Discriminant<Visibility> {
    let item: ItemFn = parse_quote! { pub(crate) fn f() {} };
    discriminant(&item.vis)
}

/// Inherited visibility (no `pub` keyword).
pub fn visibility_inherited_discriminant() -> Discriminant<Visibility> {
    let item: ItemFn = parse_quote! { fn f() {} };
    discriminant(&item.vis)
}

// === end syn::Visibility variants ===
