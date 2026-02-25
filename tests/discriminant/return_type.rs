use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{ReturnType, parse_quote};

#[test]
fn return_type_discriminants_match_manual_parse() {
    assert_eq!(
        return_type_default_discriminant(),
        mem_discriminant(&ReturnType::Default)
    );

    let rt: ReturnType = parse_quote! { -> () };
    assert_eq!(return_type_type_discriminant(), mem_discriminant(&rt));
}

#[test]
fn return_type_discriminants_are_unique() {
    let variants = vec![
        return_type_default_discriminant(),
        return_type_type_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
