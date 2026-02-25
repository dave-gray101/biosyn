use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{WherePredicate, parse_quote};

#[test]
fn where_predicate_discriminants_match_manual_parse() {
    let type_pred: WherePredicate = parse_quote! { T: Trait };
    assert_eq!(
        where_predicate_type_discriminant(),
        mem_discriminant(&type_pred)
    );

    let lt_pred: WherePredicate = parse_quote! { 'a: 'b };
    assert_eq!(
        where_predicate_lifetime_discriminant(),
        mem_discriminant(&lt_pred)
    );
}

#[test]
fn where_predicate_discriminants_are_unique() {
    let variants = vec![
        where_predicate_type_discriminant(),
        where_predicate_lifetime_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "where_predicate discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
