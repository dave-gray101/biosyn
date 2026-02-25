use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{CapturedParam, parse_quote};

#[test]
fn captured_param_discriminants_match_manual_parse() {
    let lt: CapturedParam = parse_quote! { 'a };
    assert_eq!(
        captured_param_lifetime_discriminant(),
        mem_discriminant(&lt)
    );

    let id: CapturedParam = parse_quote! { T };
    assert_eq!(captured_param_ident_discriminant(), mem_discriminant(&id));
}

#[test]
fn captured_param_discriminants_are_unique() {
    let variants = vec![
        captured_param_lifetime_discriminant(),
        captured_param_ident_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
