use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::CapturedParam variants ===

/// Returns the discriminant for [`syn::CapturedParam::Lifetime`].
pub fn captured_param_lifetime_discriminant() -> Discriminant<syn::CapturedParam> {
    let cp: syn::CapturedParam = syn::CapturedParam::Lifetime(parse_quote! { 'a });
    discriminant(&cp)
}

/// Returns the discriminant for [`syn::CapturedParam::Ident`].
pub fn captured_param_ident_discriminant() -> Discriminant<syn::CapturedParam> {
    let cp: syn::CapturedParam = syn::CapturedParam::Ident(parse_quote! { T });
    discriminant(&cp)
}

// === syn::CapturedParam variants ===
