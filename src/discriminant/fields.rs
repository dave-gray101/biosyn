use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::Fields variants ===

/// Discriminant value for `Fields::Named`.
///
/// We parse a simple struct with named members and take its `fields` field
/// because `Fields` itself does not implement `Parse`/`ParseQuote`.
pub fn fields_named_discriminant() -> Discriminant<syn::Fields> {
    let item: syn::ItemStruct = parse_quote! { struct S { a: u8 } };
    discriminant(&item.fields)
}

/// Discriminant value for `Fields::Unnamed` (tuple-like).
pub fn fields_unnamed_discriminant() -> Discriminant<syn::Fields> {
    let item: syn::ItemStruct = parse_quote! { struct S(u8, u16); };
    discriminant(&item.fields)
}

/// Discriminant value for `Fields::Unit`.
pub fn fields_unit_discriminant() -> Discriminant<syn::Fields> {
    let item: syn::ItemStruct = parse_quote! { struct S; };
    discriminant(&item.fields)
}

// === end syn::Fields variants ===
