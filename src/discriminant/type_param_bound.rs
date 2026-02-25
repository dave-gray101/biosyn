use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::TypeParamBound variants ===

/// Discriminant value for `TypeParamBound::Trait`.
///
/// Use a simple trait bound (`Sized`) and wrap it manually; the parser for
/// `TypeParamBound` expects just the trait itself, not a predicate like
/// `T: Sized`.
pub fn type_param_bound_trait_discriminant() -> Discriminant<syn::TypeParamBound> {
    let tb: syn::TraitBound = parse_quote! { Sized };
    let bound = syn::TypeParamBound::Trait(tb);
    discriminant(&bound)
}

/// Discriminant value for `TypeParamBound::Lifetime`.
pub fn type_param_bound_lifetime_discriminant() -> Discriminant<syn::TypeParamBound> {
    // `TypeParamBound` does not parse directly from a lone lifetime token, so
    // build the enum variant manually.
    let lt: syn::Lifetime = parse_quote! { 'a };
    let bound = syn::TypeParamBound::Lifetime(lt);
    discriminant(&bound)
}

/// Discriminant value for `TypeParamBound::PreciseCapture`.
pub fn type_param_bound_precise_capture_discriminant() -> Discriminant<syn::TypeParamBound> {
    let pc: syn::PreciseCapture = parse_quote! { use<'a, T> };
    let bound = syn::TypeParamBound::PreciseCapture(pc);
    discriminant(&bound)
}

/// Discriminant value for `TypeParamBound::Verbatim`.
pub fn type_param_bound_verbatim_discriminant() -> Discriminant<syn::TypeParamBound> {
    // use `parse_quote!` to generate a token stream, so we don't have to
    // invoke `parse::<TokenStream>` and unwrap.  `TokenStream` implements
    // `Parse`, so this works cleanly.
    let ts: TokenStream = parse_quote! { unparseable };
    let bound = syn::TypeParamBound::Verbatim(ts.clone());
    discriminant(&bound)
}

// === end syn::TypeParamBound variants ===
