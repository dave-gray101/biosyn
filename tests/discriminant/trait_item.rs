use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{TraitItem, parse_quote};

#[test]
fn trait_item_discriminants_match_manual_parse() {
    assert_eq!(
        trait_item_const_discriminant(),
        mem_discriminant(&parse_quote! { const __: (); })
    );
    assert_eq!(
        trait_item_fn_discriminant(),
        mem_discriminant(&parse_quote! { fn __(); })
    );
    assert_eq!(
        trait_item_type_discriminant(),
        mem_discriminant(&parse_quote! { type __; })
    );
    assert_eq!(
        trait_item_macro_discriminant(),
        // use a simple invocation so parsing succeeds
        mem_discriminant(&parse_quote! { foo!(); })
    );
    assert_eq!(
        trait_item_verbatim_discriminant(),
        mem_discriminant(&{
            let verb = TraitItem::Verbatim(parse_quote! { __ });
            verb
        })
    );
}

#[test]
fn trait_item_discriminants_are_unique() {
    let variants = vec![
        trait_item_const_discriminant(),
        trait_item_fn_discriminant(),
        trait_item_type_discriminant(),
        trait_item_macro_discriminant(),
        trait_item_verbatim_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "trait_item discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
