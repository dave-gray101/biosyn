use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{UnOp, parse_quote};

#[test]
fn extract_few_unops() {
    let mut ops: Vec<UnOp> = vec![parse_quote! { * }, parse_quote! { ! }, parse_quote! { - }];

    let deref_disc = unop_deref_discriminant();
    let not_disc = unop_not_discriminant();
    let mut ext = make_biosyn_extractor(&mut ops, &[deref_disc, not_disc]);

    let derefs: Vec<&mut syn::token::Star> =
        ext.extract(deref_disc).expect("should find Deref group");
    assert_eq!(derefs.len(), 1);

    let nots: Vec<&mut syn::token::Not> = ext.extract(not_disc).expect("should find Not group");
    assert_eq!(nots.len(), 1);
}

#[test]
fn all_unop_variants_in_one_split() {
    let mut ops: Vec<UnOp> = vec![parse_quote! { * }, parse_quote! { ! }, parse_quote! { - }];

    let discs: Vec<std::mem::Discriminant<UnOp>> =
        ops.iter().map(|o| std::mem::discriminant(o)).collect();
    let split = split_by_discriminant(&mut ops, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(
        ext.extract::<syn::token::Star>(unop_deref_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Not>(unop_not_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Minus>(unop_neg_discriminant())
            .is_some()
    );
}
