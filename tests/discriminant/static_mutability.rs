use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::StaticMutability;
use syn::parse_quote;

#[test]
fn static_mutability_discriminants_match_manual_parse() {
    assert_eq!(
        static_mutability_mut_discriminant(),
        mem_discriminant(&StaticMutability::Mut(parse_quote! { mut }))
    );
    assert_eq!(
        static_mutability_none_discriminant(),
        mem_discriminant(&StaticMutability::None)
    );
}

#[test]
fn static_mutability_discriminants_are_unique() {
    let variants = vec![
        static_mutability_mut_discriminant(),
        static_mutability_none_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "static_mutability discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
