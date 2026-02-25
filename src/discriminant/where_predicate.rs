use std::mem::{Discriminant, discriminant};
use syn::{WherePredicate, parse_quote};

// === syn::WherePredicate variants ===

/// Returns the discriminant for [`syn::WherePredicate::Type`] (e.g. `T: Trait`).
pub fn where_predicate_type_discriminant() -> Discriminant<WherePredicate> {
    discriminant(&parse_quote! { T: Trait })
}

/// Returns the discriminant for [`syn::WherePredicate::Lifetime`] (e.g. `'a: 'b`).
pub fn where_predicate_lifetime_discriminant() -> Discriminant<WherePredicate> {
    discriminant(&parse_quote! { 'a: 'b })
}

// === end syn::WherePredicate variants ===
