use std::mem::{Discriminant, discriminant};
use syn::{RangeLimits, parse_quote};

// === syn::RangeLimits variants ===

/// Returns the discriminant for [`syn::RangeLimits::HalfOpen`] (`..`).
pub fn range_limits_half_open_discriminant() -> Discriminant<RangeLimits> {
    let rl = RangeLimits::HalfOpen(parse_quote! { .. });
    discriminant(&rl)
}

/// Returns the discriminant for [`syn::RangeLimits::Closed`] (`..=`).
pub fn range_limits_closed_discriminant() -> Discriminant<RangeLimits> {
    let rl = RangeLimits::Closed(parse_quote! { ..= });
    discriminant(&rl)
}

// === end syn::RangeLimits variants ===
