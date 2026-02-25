use biosyn::discriminant::*;
use biosyn::split_by_discriminant::BiosynExtractor;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{CapturedParam, parse_quote};

#[test]
fn extract_captured_param_variants() {
    let mut params: Vec<CapturedParam> = vec![parse_quote! { 'a }, parse_quote! { T }];

    let lt_disc = captured_param_lifetime_discriminant();
    let id_disc = captured_param_ident_discriminant();

    let discs = [lt_disc, id_disc];
    let split = split_by_discriminant(&mut params, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<syn::Lifetime>(lt_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::Ident>(id_disc).unwrap().len(), 1);
}
