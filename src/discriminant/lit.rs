use proc_macro2::Literal;
use std::mem::{Discriminant, discriminant};
use syn::{Lit, parse_quote};

// helpers for the various `syn::Lit` variants.  Each function builds a little
// literal of the appropriate kind and returns its discriminant.  The pattern
// follows the other modules in this directory.

/// Returns the discriminant for [`syn::Lit::Str`] (e.g. `"foo"`).
pub fn lit_str_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { "foo" })
}

/// Returns the discriminant for [`syn::Lit::ByteStr`] (e.g. `b"foo"`).
pub fn lit_bytestr_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { b"foo" })
}

/// Returns the discriminant for [`syn::Lit::CStr`] (e.g. `c"foo"`).
pub fn lit_cstr_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { c"foo" })
}

/// Returns the discriminant for [`syn::Lit::Byte`] (e.g. `b'a'`).
pub fn lit_byte_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { b'a' })
}

/// Returns the discriminant for [`syn::Lit::Char`] (e.g. `'a'`).
pub fn lit_char_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { 'a' })
}

/// Returns the discriminant for [`syn::Lit::Int`] (e.g. `1`).
pub fn lit_int_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { 1 })
}

/// Returns the discriminant for [`syn::Lit::Float`] (e.g. `1.0`).
pub fn lit_float_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { 1.0 })
}

/// Returns the discriminant for [`syn::Lit::Bool`] (e.g. `true`).
pub fn lit_bool_discriminant() -> Discriminant<Lit> {
    discriminant(&parse_quote! { true })
}

/// Returns the discriminant for [`syn::Lit::Verbatim`] (a literal that could not be parsed into a known kind).
pub fn lit_verbatim_discriminant() -> Discriminant<Lit> {
    // use `parse_quote!` to build a *valid* literal and then pull the
    // underlying `proc_macro2::Literal` out of the parsed value.  this keeps
    // the style consistent with the other helpers, and avoids calling
    // `Literal::parse` on an intentionally unparseable string.
    let lit: Lit = parse_quote! { "unparseable" };
    let ts: Literal = match lit {
        Lit::Str(s) => s.token().clone(),
        _ => unreachable!("parse_quote! produced a non-str literal"),
    };

    discriminant(&Lit::Verbatim(ts))
}
