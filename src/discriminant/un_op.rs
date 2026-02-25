use std::mem::{Discriminant, discriminant};
use syn::{UnOp, parse_quote};

// === syn::UnOp variants ===

/// Returns the discriminant for [`syn::UnOp::Deref`] (`*x`).
pub fn unop_deref_discriminant() -> Discriminant<UnOp> {
    discriminant(&parse_quote! { * })
}

/// Returns the discriminant for [`syn::UnOp::Not`] (`!x`).
pub fn unop_not_discriminant() -> Discriminant<UnOp> {
    discriminant(&parse_quote! { ! })
}

/// Returns the discriminant for [`syn::UnOp::Neg`] (`-x`).
pub fn unop_neg_discriminant() -> Discriminant<UnOp> {
    discriminant(&parse_quote! { - })
}

// === end syn::UnOp variants ===
