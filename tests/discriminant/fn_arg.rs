use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn fn_arg_discriminants_match_manual_parse() {
    assert_eq!(
        fn_arg_receiver_discriminant(),
        mem_discriminant(&parse_quote! { self })
    );
    assert_eq!(
        fn_arg_typed_discriminant(),
        mem_discriminant(&parse_quote! { x: i32 })
    );
}

#[test]
fn fn_arg_discriminants_are_unique() {
    let variants = vec![fn_arg_receiver_discriminant(), fn_arg_typed_discriminant()];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "fn_arg discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
