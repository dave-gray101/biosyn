use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{TraitBoundModifier, parse_quote};

#[test]
fn extract_trait_bound_modifier_maybe() {
    let mut items = vec![
        TraitBoundModifier::None,
        TraitBoundModifier::Maybe(parse_quote! { ? }),
    ];

    let disc = trait_bound_modifier_maybe_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let maybes: Vec<&mut syn::Token![?]> = ext.extract(disc).expect("should find maybe group");
    assert_eq!(maybes.len(), 1);
}

#[test]
fn all_trait_bound_modifier_variants_in_one_split() {
    let mut items = vec![
        TraitBoundModifier::None,
        TraitBoundModifier::Maybe(parse_quote! { ? }),
    ];

    let disc_maybe = trait_bound_modifier_maybe_discriminant();
    let discs = [disc_maybe];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(ext.extract::<syn::Token![?]>(disc_maybe).unwrap().len() == 1);
}
