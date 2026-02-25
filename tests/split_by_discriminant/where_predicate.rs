use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{WherePredicate, parse_quote};

#[test]
fn extract_where_predicate_type() {
    let mut preds: Vec<WherePredicate> = vec![
        parse_quote! { T: Debug },
        parse_quote! { U: Clone },
        parse_quote! { 'a: 'b },
    ];
    let disc = where_predicate_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut preds, &[disc]);
    let types: Vec<&mut syn::PredicateType> =
        ext.extract(disc).expect("should find PredicateType group");
    assert_eq!(types.len(), 2);
}

#[test]
fn extract_where_predicate_lifetime() {
    let mut preds: Vec<WherePredicate> = vec![
        parse_quote! { 'a: 'b },
        parse_quote! { 'x: 'y },
        parse_quote! { T: Trait },
    ];
    let disc = where_predicate_lifetime_discriminant();
    let mut ext = make_biosyn_extractor(&mut preds, &[disc]);
    let lts: Vec<&mut syn::PredicateLifetime> = ext
        .extract(disc)
        .expect("should find PredicateLifetime group");
    assert_eq!(lts.len(), 2);
}

#[test]
fn all_where_predicates_in_one_split() {
    let mut preds: Vec<WherePredicate> = vec![parse_quote! { T: Debug }, parse_quote! { 'a: 'b }];

    let type_disc = where_predicate_type_discriminant();
    let lt_disc = where_predicate_lifetime_discriminant();

    let discs = [type_disc, lt_disc];
    let split = split_by_discriminant(&mut preds, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::PredicateType>(type_disc).unwrap().len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::PredicateLifetime>(lt_disc)
            .unwrap()
            .len(),
        1
    );
}
