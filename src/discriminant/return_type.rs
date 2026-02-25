use std::mem::{Discriminant, discriminant};
use syn::{ReturnType, parse_quote};

// === syn::ReturnType variants ===

/// Discriminant for `ReturnType::Default`.
///
/// The `Default` variant carries no payload; this helper simply returns the
/// discriminant of the unit value.
pub fn return_type_default_discriminant() -> Discriminant<ReturnType> {
    discriminant(&ReturnType::Default)
}

/// Discriminant for `ReturnType::Type`.
///
/// We construct a tiny return type using `parse_quote!` so we get the proper
/// internals (arrow token plus boxed `Type`).
pub fn return_type_type_discriminant() -> Discriminant<ReturnType> {
    let rt: ReturnType = parse_quote! { -> () };
    discriminant(&rt)
}

// === end syn::ReturnType variants ===
