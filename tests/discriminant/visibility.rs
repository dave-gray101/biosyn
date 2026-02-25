use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{Visibility, parse_quote};

#[test]
fn visibility_discriminants_match_manual_parse() {
    let v_pub: Visibility = parse_quote! { pub };
    assert_eq!(visibility_public_discriminant(), mem_discriminant(&v_pub));

    let v_restricted: Visibility = parse_quote! { pub(crate) };
    assert_eq!(
        visibility_restricted_discriminant(),
        mem_discriminant(&v_restricted)
    );

    let v_inherited: Visibility = parse_quote! {};
    assert_eq!(
        visibility_inherited_discriminant(),
        mem_discriminant(&v_inherited)
    );
}

#[test]
fn visibility_discriminants_are_unique() {
    let variants = vec![
        visibility_public_discriminant(),
        visibility_restricted_discriminant(),
        visibility_inherited_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
