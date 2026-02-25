use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn use_tree_discriminants_match_manual_parse() {
    assert_eq!(
        use_tree_path_discriminant(),
        mem_discriminant(&parse_quote! { core::foo })
    );
    assert_eq!(
        use_tree_name_discriminant(),
        mem_discriminant(&parse_quote! { Foo })
    );
    assert_eq!(
        use_tree_rename_discriminant(),
        mem_discriminant(&parse_quote! { Foo as Bar })
    );
    assert_eq!(
        use_tree_glob_discriminant(),
        mem_discriminant(&parse_quote! { * })
    );
    assert_eq!(
        use_tree_group_discriminant(),
        mem_discriminant(&parse_quote! { {A, B} })
    );
}

#[test]
fn use_tree_discriminants_are_unique() {
    let variants = vec![
        use_tree_path_discriminant(),
        use_tree_name_discriminant(),
        use_tree_rename_discriminant(),
        use_tree_glob_discriminant(),
        use_tree_group_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
