use std::mem::{Discriminant, discriminant};
use syn::{Data, DeriveInput, parse_quote};

// === syn::Data variants ===

/// Discriminant value for `Data::Struct`.  Use an example `ItemStruct` and
/// take its `data` field because `Data` itself does not implement `Parse`.
pub fn data_struct_discriminant() -> Discriminant<Data> {
    let input: DeriveInput = parse_quote! { struct S; };
    discriminant(&input.data)
}

/// Discriminant value for `Data::Enum`.
pub fn data_enum_discriminant() -> Discriminant<Data> {
    let input: DeriveInput = parse_quote! { enum S {} };
    discriminant(&input.data)
}

/// Discriminant value for `Data::Union`.
pub fn data_union_discriminant() -> Discriminant<Data> {
    let input: DeriveInput = parse_quote! { union S { f: u8 } };
    discriminant(&input.data)
}

// === end syn::Data variants ===
