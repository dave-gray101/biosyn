use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{Fields, parse_quote};

#[test]
fn fields_discriminants_match_manual_parse() {
    let named_item: syn::ItemStruct = parse_quote! { struct S { a: u8 } };
    let named: &Fields = &named_item.fields;
    assert_eq!(fields_named_discriminant(), mem_discriminant(named));

    let unnamed_item: syn::ItemStruct = parse_quote! { struct S(u8, u16); };
    let unnamed: &Fields = &unnamed_item.fields;
    assert_eq!(fields_unnamed_discriminant(), mem_discriminant(unnamed));

    let unit_item: syn::ItemStruct = parse_quote! { struct S; };
    let unit: &Fields = &unit_item.fields;
    assert_eq!(fields_unit_discriminant(), mem_discriminant(unit));
}

#[test]
fn fields_discriminants_are_unique() {
    let variants = vec![
        fields_named_discriminant(),
        fields_unnamed_discriminant(),
        fields_unit_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
