use std::mem::{Discriminant, discriminant};
use syn::TraitBoundModifier;

// === syn::TraitBoundModifier variants ===

/// Returns the discriminant for [`syn::TraitBoundModifier::None`] (a plain trait bound, e.g. `T: Clone`).
pub fn trait_bound_modifier_none_discriminant() -> Discriminant<TraitBoundModifier> {
    discriminant(&TraitBoundModifier::None)
}

/// Returns the discriminant for [`syn::TraitBoundModifier::Maybe`] (an optional bound, e.g. `T: ?Sized`).
pub fn trait_bound_modifier_maybe_discriminant() -> Discriminant<TraitBoundModifier> {
    let q: syn::Token![?] = syn::parse_quote! { ? };
    discriminant(&TraitBoundModifier::Maybe(q))
}

// === end syn::TraitBoundModifier variants ===
