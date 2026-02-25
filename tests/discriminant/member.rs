use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{Member, parse_quote};

#[test]
fn member_discriminants_match_manual_parse() {
    assert_eq!(
        member_named_discriminant(),
        mem_discriminant(&Member::Named(parse_quote! { foo }))
    );
    assert_eq!(
        member_unnamed_discriminant(),
        mem_discriminant(&Member::Unnamed(parse_quote! { 0 }))
    );
}

#[test]
fn member_discriminants_are_unique() {
    let variants = vec![member_named_discriminant(), member_unnamed_discriminant()];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "member discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
