use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{TraitBoundModifier, parse_quote};

#[test]
fn trait_bound_modifier_discriminants_match_manual_parse() {
    assert_eq!(
        trait_bound_modifier_none_discriminant(),
        mem_discriminant(&TraitBoundModifier::None)
    );

    let q: syn::Token![?] = parse_quote! { ? };
    assert_eq!(
        trait_bound_modifier_maybe_discriminant(),
        mem_discriminant(&TraitBoundModifier::Maybe(q.clone()))
    );
}

#[test]
fn trait_bound_modifier_discriminants_are_unique() {
    let variants = vec![
        trait_bound_modifier_none_discriminant(),
        trait_bound_modifier_maybe_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "trait_bound_modifier discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
