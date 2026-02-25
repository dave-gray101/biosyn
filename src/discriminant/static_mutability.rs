use std::mem::{Discriminant, discriminant};
use syn::{StaticMutability, parse_quote};

// === syn::StaticMutability variants ===

/// A `mut` keyword attached to a `static` declaration.
pub fn static_mutability_mut_discriminant() -> Discriminant<StaticMutability> {
    // The enum holds a `Token![mut]` inside; we just need a value to take the
    // discriminant of.  `parse_quote!` conveniently constructs the token.
    let v = StaticMutability::Mut(parse_quote! { mut });
    discriminant(&v)
}

/// The absence of a mutability modifier (i.e. `static` rather than
/// `static mut`).
pub fn static_mutability_none_discriminant() -> Discriminant<StaticMutability> {
    discriminant(&StaticMutability::None)
}

// === end syn::StaticMutability variants ===
