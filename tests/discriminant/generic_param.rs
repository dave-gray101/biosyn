use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn generic_param_discriminants_match_manual_parse() {
    let lt: syn::GenericParam = parse_quote! { 'a };
    assert_eq!(generic_param_lifetime_discriminant(), mem_discriminant(&lt));

    let ty: syn::GenericParam = parse_quote! { T };
    assert_eq!(generic_param_type_discriminant(), mem_discriminant(&ty));

    let ct: syn::GenericParam = parse_quote! { const N: usize };
    assert_eq!(generic_param_const_discriminant(), mem_discriminant(&ct));
}

#[test]
fn generic_param_discriminants_are_unique() {
    let variants = vec![
        generic_param_lifetime_discriminant(),
        generic_param_type_discriminant(),
        generic_param_const_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
