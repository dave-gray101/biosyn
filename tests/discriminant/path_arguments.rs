use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{PathArguments, parse_quote};

#[test]
fn path_arguments_discriminants_match_manual_parse() {
    assert_eq!(
        path_arguments_none_discriminant(),
        mem_discriminant(&PathArguments::None)
    );

    assert_eq!(
        path_arguments_angle_bracketed_discriminant(),
        mem_discriminant(&PathArguments::AngleBracketed(parse_quote! { <T> }))
    );

    assert_eq!(
        path_arguments_parenthesized_discriminant(),
        mem_discriminant(&PathArguments::Parenthesized(parse_quote! { (A) -> B }))
    );
}

#[test]
fn path_arguments_discriminants_are_unique() {
    let variants = vec![
        path_arguments_none_discriminant(),
        path_arguments_angle_bracketed_discriminant(),
        path_arguments_parenthesized_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "path arguments discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
