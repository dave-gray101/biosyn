use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn meta_discriminants_match_manual_parse() {
    assert_eq!(
        meta_path_discriminant(),
        mem_discriminant(&parse_quote! { foo })
    );
    assert_eq!(
        meta_list_discriminant(),
        mem_discriminant(&parse_quote! { foo(bar, baz) })
    );
    assert_eq!(
        meta_name_value_discriminant(),
        mem_discriminant(&parse_quote! { foo = "bar" })
    );
}

#[test]
fn meta_discriminants_are_unique() {
    let variants = vec![
        meta_path_discriminant(),
        meta_list_discriminant(),
        meta_name_value_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "meta discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
