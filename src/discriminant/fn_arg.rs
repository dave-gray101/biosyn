use std::mem::{Discriminant, discriminant};
use syn::{FnArg, parse_quote};

// === syn::FnArg variants ===

/// Returns the discriminant for [`syn::FnArg::Receiver`] (a `self` parameter).
pub fn fn_arg_receiver_discriminant() -> Discriminant<FnArg> {
    // `self` is parsed as a receiver
    discriminant(&parse_quote! { self })
}

/// Returns the discriminant for [`syn::FnArg::Typed`] (a `name: Type` parameter).
pub fn fn_arg_typed_discriminant() -> Discriminant<FnArg> {
    // a plain `name: Type` argument
    discriminant(&parse_quote! { x: i32 })
}

// === end syn::FnArg variants ===
