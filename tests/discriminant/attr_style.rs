use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{Attribute, parse_quote};

#[test]
fn attr_style_discriminants_match_manual_parse() {
    assert_eq!(
        attr_style_outer_discriminant(),
        mem_discriminant(&{
            let attr: Attribute = parse_quote! { #[foo] };
            attr.style
        })
    );
    assert_eq!(
        attr_style_inner_discriminant(),
        mem_discriminant(&{
            let attr: Attribute = parse_quote! { #![foo] };
            attr.style
        })
    );
}

#[test]
fn attr_style_discriminants_are_unique() {
    let variants = vec![
        attr_style_outer_discriminant(),
        attr_style_inner_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "attr_style discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
