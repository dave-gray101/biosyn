use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::Type variants ===

/// Returns the discriminant for [`syn::Type::Array`] (e.g. `[u8; 3]`).
pub fn type_array_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { [u8; 3] })
}

/// Returns the discriminant for [`syn::Type::BareFn`] (e.g. `fn(u8) -> bool`).
pub fn type_barefn_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { fn(u8) -> bool })
}

/// Returns the discriminant for [`syn::Type::Group`].
///
/// `Type::Group` is not produced by normal parsing; this helper constructs it manually.
pub fn type_group_discriminant() -> Discriminant<syn::Type> {
    // `Type::Group` is not produced by normal parsing; construct manually.
    let grp = syn::Type::Group(syn::TypeGroup {
        group_token: Default::default(),
        elem: Box::new(parse_quote! { u8 }),
    });
    discriminant(&grp)
}

/// Returns the discriminant for [`syn::Type::ImplTrait`] (e.g. `impl Send`).
pub fn type_impl_trait_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { impl Send })
}

/// Returns the discriminant for [`syn::Type::Infer`] (`_`).
pub fn type_infer_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { _ })
}

/// Returns the discriminant for [`syn::Type::Macro`] (e.g. `foo!()` in type position).
pub fn type_macro_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { foo!() })
}

/// Returns the discriminant for [`syn::Type::Never`] (`!`).
pub fn type_never_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { ! })
}

/// Returns the discriminant for [`syn::Type::Paren`] (e.g. `(u8)`).
pub fn type_paren_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { (u8) })
}

/// Returns the discriminant for [`syn::Type::Path`] (e.g. `core::option::Option<u8>`).
pub fn type_path_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { core::option::Option<u8> })
}

/// Returns the discriminant for [`syn::Type::Ptr`] (e.g. `*const u8`).
pub fn type_ptr_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { *const u8 })
}

/// Returns the discriminant for [`syn::Type::Reference`] (e.g. `&u8`).
pub fn type_reference_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { &u8 })
}

/// Returns the discriminant for [`syn::Type::Slice`] (e.g. `[u8]`).
pub fn type_slice_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { [u8] })
}

/// Returns the discriminant for [`syn::Type::TraitObject`] (e.g. `dyn std::fmt::Debug`).
pub fn type_trait_object_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { dyn std::fmt::Debug })
}

/// Returns the discriminant for [`syn::Type::Tuple`] (e.g. `(u8, i32)`).
pub fn type_tuple_discriminant() -> Discriminant<syn::Type> {
    discriminant(&parse_quote! { (u8, i32) })
}

/// Returns the discriminant for [`syn::Type::Verbatim`] (tokens that could not be parsed).
pub fn type_verbatim_discriminant() -> Discriminant<syn::Type> {
    let ts: TokenStream = parse_quote! { unparseable };
    let ty = syn::Type::Verbatim(ts.clone());
    discriminant(&ty)
}

// === end syn::Type variants ===
