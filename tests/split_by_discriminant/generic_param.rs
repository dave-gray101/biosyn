use biosyn::discriminant::*;
use biosyn::split_by_discriminant::BiosynExtractor;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{GenericParam, parse_quote};

#[test]
fn extract_generic_param_variants() {
    let mut params: Vec<GenericParam> = vec![
        parse_quote! { 'a },
        parse_quote! { T },
        parse_quote! { const N: usize },
    ];

    let lt_disc = generic_param_lifetime_discriminant();
    let ty_disc = generic_param_type_discriminant();
    let ct_disc = generic_param_const_discriminant();

    let discs = [lt_disc, ty_disc, ct_disc];
    let split = split_by_discriminant(&mut params, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<syn::LifetimeParam>(lt_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::TypeParam>(ty_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::ConstParam>(ct_disc).unwrap().len(), 1);
}
