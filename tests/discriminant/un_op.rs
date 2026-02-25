use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn unop_discriminants_match_manual_parse() {
    assert_eq!(
        unop_deref_discriminant(),
        mem_discriminant(&parse_quote! { * })
    );
    assert_eq!(
        unop_not_discriminant(),
        mem_discriminant(&parse_quote! { ! })
    );
    assert_eq!(
        unop_neg_discriminant(),
        mem_discriminant(&parse_quote! { - })
    );
}

#[test]
fn unop_discriminants_are_unique() {
    let variants = vec![
        unop_deref_discriminant(),
        unop_not_discriminant(),
        unop_neg_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
