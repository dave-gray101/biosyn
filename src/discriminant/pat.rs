use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::Pat variants ===

/// Returns the discriminant for [`syn::Pat::Const`] (e.g. `const { 1 }`).
pub fn pat_const_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { const { 1 } };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Ident`] (e.g. `ref x`).
pub fn pat_ident_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { ref x };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Lit`] (e.g. `42`).
pub fn pat_lit_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { 42 };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Macro`] (e.g. `foo!()` in pattern position).
pub fn pat_macro_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { foo!() };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Or`] (e.g. `a | b`).
pub fn pat_or_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { a | b };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Paren`] (e.g. `(a)`).
pub fn pat_paren_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { (a) };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Path`] (e.g. `Color::Red`).
pub fn pat_path_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { Color::Red };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Range`] (e.g. `1..=2`).
pub fn pat_range_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { 1 ..= 2 };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Reference`] (e.g. `&x`).
pub fn pat_reference_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { &x };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Rest`] (`..`).
pub fn pat_rest_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { .. };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Slice`] (e.g. `[a, b, ..]`).
pub fn pat_slice_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { [a, b, ..] };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Struct`] (e.g. `S { x, .. }`).
pub fn pat_struct_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { S { x, .. } };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Tuple`] (e.g. `(a, b)`).
pub fn pat_tuple_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { (a, b) };
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::TupleStruct`] (e.g. `S(a, b)`).
pub fn pat_tuple_struct_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { S(a, b) };
    discriminant(&p)
}
/// Returns the discriminant for [`syn::Pat::Type`] (a type-ascription pattern, e.g. `x: u8`).
///
/// This variant does not parse standalone; see the function body for how it is constructed.
pub fn pat_type_discriminant() -> Discriminant<syn::Pat> {
    // `syn::Pat::Type` is a type‑ascription pattern (`foo: u8`). the Rust
    // parser doesn’t permit this syntax in a standalone `Pat` on stable,
    // so `parse_quote!` will fail with “unexpected token”. however this
    // same structure appears in function argument lists, where the
    // grammar allows `ident: Type`. we can parse a `FnArg` and extract the
    // inner `Pat` to get a valid `Pat::Type` value.
    let arg: syn::FnArg = parse_quote! { x: u8 };
    if let syn::FnArg::Typed(pat_type) = arg {
        // `pat_type` is a `PatType` representing `x: u8`. convert it back into
        // a `Pat` so the discriminant reflects the `PatType` variant itself
        // instead of just the inner identifier.
        let p: syn::Pat = pat_type.into();
        discriminant(&p)
    } else {
        unreachable!();
    }
}

/// Returns the discriminant for [`syn::Pat::Verbatim`] (tokens that could not be parsed).
pub fn pat_verbatim_discriminant() -> Discriminant<syn::Pat> {
    let ts: TokenStream = parse_quote! { unparseable };
    let p = syn::Pat::Verbatim(ts.clone());
    discriminant(&p)
}

/// Returns the discriminant for [`syn::Pat::Wild`] (`_`).
pub fn pat_wild_discriminant() -> Discriminant<syn::Pat> {
    let p: syn::Pat = parse_quote! { _ };
    discriminant(&p)
}

// === end syn::Pat variants ===
