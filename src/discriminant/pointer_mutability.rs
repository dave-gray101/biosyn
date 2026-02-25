use std::mem::{Discriminant, discriminant};
use syn::{PointerMutability, parse_quote};

// === syn::PointerMutability variants ===

/// Returns the discriminant for [`syn::PointerMutability::Const`] (`*const T`).
pub fn pointer_mutability_const_discriminant() -> Discriminant<PointerMutability> {
    let pm = PointerMutability::Const(parse_quote! { const });
    discriminant(&pm)
}

/// Returns the discriminant for [`syn::PointerMutability::Mut`] (`*mut T`).
pub fn pointer_mutability_mut_discriminant() -> Discriminant<PointerMutability> {
    let pm = PointerMutability::Mut(parse_quote! { mut });
    discriminant(&pm)
}

// === end syn::PointerMutability variants ===
