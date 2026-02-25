use std::mem::{Discriminant, discriminant};
use syn::{TraitItem, parse_quote};

// === syn::TraitItem variants ===

/// Returns the discriminant for [`syn::TraitItem::Const`] (an associated constant declaration).
pub fn trait_item_const_discriminant() -> Discriminant<TraitItem> {
    discriminant(&parse_quote! { const __: (); })
}

/// Returns the discriminant for [`syn::TraitItem::Fn`] (a method declaration).
pub fn trait_item_fn_discriminant() -> Discriminant<TraitItem> {
    discriminant(&parse_quote! { fn __(); })
}

/// Returns the discriminant for [`syn::TraitItem::Type`] (an associated type declaration).
pub fn trait_item_type_discriminant() -> Discriminant<TraitItem> {
    discriminant(&parse_quote! { type __; })
}

/// Returns the discriminant for [`syn::TraitItem::Macro`] (a macro invocation inside a trait).
pub fn trait_item_macro_discriminant() -> Discriminant<TraitItem> {
    // parse a macro invocation rather than a `macro` declaration; the variant
    // represents an invocation inside a trait definition.
    discriminant(&parse_quote! { foo!(); })
}

/// Returns the discriminant for [`syn::TraitItem::Verbatim`] (tokens that could not be parsed).
pub fn trait_item_verbatim_discriminant() -> Discriminant<TraitItem> {
    let verb = TraitItem::Verbatim(parse_quote! { __ });
    discriminant(&verb)
}

// === end syn::TraitItem variants ===
