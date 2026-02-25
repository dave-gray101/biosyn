use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn data_discriminants_match_manual_parse() {
    let struct_input: syn::DeriveInput = parse_quote! { struct S; };
    assert_eq!(
        data_struct_discriminant(),
        mem_discriminant(&struct_input.data)
    );

    let enum_input: syn::DeriveInput = parse_quote! { enum S {} };
    assert_eq!(data_enum_discriminant(), mem_discriminant(&enum_input.data));

    let union_input: syn::DeriveInput = parse_quote! { union S { f: u8 } };
    assert_eq!(
        data_union_discriminant(),
        mem_discriminant(&union_input.data)
    );
}

#[test]
fn data_discriminants_are_unique() {
    let variants = vec![
        data_struct_discriminant(),
        data_enum_discriminant(),
        data_union_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
