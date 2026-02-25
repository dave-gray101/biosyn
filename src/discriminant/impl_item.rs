use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::{ImplItem, parse_quote};

// === syn::ImplItem variants ===

/// Returns the discriminant for [`syn::ImplItem::Const`] (an associated constant).
pub fn impl_item_const_discriminant() -> Discriminant<ImplItem> {
    discriminant(&parse_quote! { const __: () = (); })
}

/// Returns the discriminant for [`syn::ImplItem::Fn`] (an associated function or method).
pub fn impl_item_fn_discriminant() -> Discriminant<ImplItem> {
    discriminant(&parse_quote! { fn __() {} })
}

/// Returns the discriminant for [`syn::ImplItem::Type`] (an associated type).
pub fn impl_item_type_discriminant() -> Discriminant<ImplItem> {
    discriminant(&parse_quote! { type __ = (); })
}

/// Returns the discriminant for [`syn::ImplItem::Macro`] (a macro invocation inside an impl block).
pub fn impl_item_macro_discriminant() -> Discriminant<ImplItem> {
    // macro invocation inside an impl block
    discriminant(&parse_quote! { foo!(); })
}

/// Returns the discriminant for [`syn::ImplItem::Verbatim`] (tokens that could not be parsed).
pub fn impl_item_verbatim_discriminant() -> Discriminant<ImplItem> {
    let ts: TokenStream = parse_quote! { unparseable };
    discriminant(&ImplItem::Verbatim(ts.clone()))
}

// === end syn::ImplItem variants ===
