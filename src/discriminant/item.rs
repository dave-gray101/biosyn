use std::mem::{Discriminant, discriminant};
use syn::{Item, parse_quote};

// === syn::Item variants ===

/// Returns the discriminant for [`syn::Item::Const`].
pub fn item_const_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { const __: () = (); })
}
/// Returns the discriminant for [`syn::Item::Static`].
pub fn item_static_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { static __: () = (); })
}
/// Returns the discriminant for [`syn::Item::Enum`].
pub fn item_enum_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { enum __ {} })
}
/// Returns the discriminant for [`syn::Item::ExternCrate`].
pub fn item_extern_crate_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { extern crate foo; })
}
/// Returns the discriminant for [`syn::Item::Fn`].
pub fn item_fn_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { fn __() {} })
}
/// Returns the discriminant for [`syn::Item::ForeignMod`] (`extern "C" { }`).
pub fn item_foreign_mod_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { extern "C" {} })
}
/// Returns the discriminant for [`syn::Item::Impl`].
pub fn item_impl_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { impl () {} })
}
/// Returns the discriminant for [`syn::Item::Macro`].
pub fn item_macro_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { macro_rules! __ { () => {} } })
}
/// Returns the discriminant for [`syn::Item::Mod`].
pub fn item_mod_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { mod __ {} })
}
/// Returns the discriminant for [`syn::Item::Struct`].
pub fn item_struct_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { struct __; })
}
/// Returns the discriminant for [`syn::Item::Trait`].
pub fn item_trait_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { trait __ {} })
}
/// Returns the discriminant for [`syn::Item::TraitAlias`].
pub fn item_trait_alias_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { trait __ = Clone; })
}
/// Returns the discriminant for [`syn::Item::Type`] (a type alias).
pub fn item_type_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { type __ = (); })
}
/// Returns the discriminant for [`syn::Item::Union`].
pub fn item_union_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { union __ { f: u8 } })
}
/// Returns the discriminant for [`syn::Item::Use`].
pub fn item_use_discriminant() -> Discriminant<Item> {
    discriminant(&parse_quote! { use std::mem; })
}

// === end syn::Item variants ===
