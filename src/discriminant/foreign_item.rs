use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::{ForeignItem, parse_quote};

// === syn::ForeignItem variants ===

/// Returns the discriminant for [`syn::ForeignItem::Fn`] (e.g. `fn foo();` inside `extern "C"`).
pub fn foreign_item_fn_discriminant() -> Discriminant<ForeignItem> {
    discriminant(&parse_quote! { fn __(); })
}

/// Returns the discriminant for [`syn::ForeignItem::Static`] (e.g. `static X: u8;`).
pub fn foreign_item_static_discriminant() -> Discriminant<ForeignItem> {
    discriminant(&parse_quote! { static __: u8; })
}

/// Returns the discriminant for [`syn::ForeignItem::Type`] (e.g. `type T;`).
pub fn foreign_item_type_discriminant() -> Discriminant<ForeignItem> {
    discriminant(&parse_quote! { type __; })
}

/// Returns the discriminant for [`syn::ForeignItem::Macro`] (a macro invocation).
pub fn foreign_item_macro_discriminant() -> Discriminant<ForeignItem> {
    discriminant(&parse_quote! { foo!(); })
}

/// Returns the discriminant for [`syn::ForeignItem::Verbatim`] (tokens that could not be parsed).
pub fn foreign_item_verbatim_discriminant() -> Discriminant<ForeignItem> {
    let ts: TokenStream = parse_quote! { unparseable };
    discriminant(&ForeignItem::Verbatim(ts.clone()))
}

// === end syn::ForeignItem variants ===
