use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::PointerMutability;
use syn::parse_quote;

#[test]
fn pointer_mutability_discriminants_match_manual_parse() {
    assert_eq!(
        pointer_mutability_const_discriminant(),
        mem_discriminant(&PointerMutability::Const(parse_quote! { const }))
    );
    assert_eq!(
        pointer_mutability_mut_discriminant(),
        mem_discriminant(&PointerMutability::Mut(parse_quote! { mut }))
    );
}

#[test]
fn pointer_mutability_discriminants_are_unique() {
    let variants = vec![
        pointer_mutability_const_discriminant(),
        pointer_mutability_mut_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "pointer_mutability discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
