use std::mem::{Discriminant, discriminant};
use syn::{AttrStyle, Attribute, parse_quote};

// === syn::AttrStyle variants ===

/// Returns the discriminant for [`syn::AttrStyle::Outer`] (`#[...]`).
pub fn attr_style_outer_discriminant() -> Discriminant<AttrStyle> {
    let attr: Attribute = parse_quote! { #[foo] };
    discriminant(&attr.style)
}

/// Returns the discriminant for [`syn::AttrStyle::Inner`] (`#![...]`).
pub fn attr_style_inner_discriminant() -> Discriminant<AttrStyle> {
    let attr: Attribute = parse_quote! { #![foo] };
    discriminant(&attr.style)
}

// === end syn::AttrStyle variants ===
