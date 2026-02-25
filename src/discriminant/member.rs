use std::mem::{Discriminant, discriminant};
use syn::{Member, parse_quote};

// === syn::Member variants ===

/// Returns the discriminant for [`syn::Member::Named`] (a field accessed by name, e.g. `foo.bar`).
pub fn member_named_discriminant() -> Discriminant<Member> {
    let m: Member = Member::Named(parse_quote! { foo });
    discriminant(&m)
}

/// Returns the discriminant for [`syn::Member::Unnamed`] (a field accessed by index, e.g. `foo.0`).
pub fn member_unnamed_discriminant() -> Discriminant<Member> {
    let m: Member = Member::Unnamed(parse_quote! { 0 });
    discriminant(&m)
}

// === end syn::Member variants ===
