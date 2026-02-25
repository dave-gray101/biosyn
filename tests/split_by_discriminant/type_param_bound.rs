use biosyn::discriminant::*;
use biosyn::split_by_discriminant::BiosynExtractor;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::parse_quote;

#[test]
fn extract_type_param_bound_variants() {
    let mut bounds: Vec<syn::TypeParamBound> = vec![
        syn::TypeParamBound::Trait(parse_quote! { Clone }),
        syn::TypeParamBound::Lifetime(parse_quote! { 'a }),
        syn::TypeParamBound::PreciseCapture(parse_quote! { use<'a, T> }),
        syn::TypeParamBound::Verbatim("aaa".parse().unwrap()),
    ];

    let trait_disc = type_param_bound_trait_discriminant();
    let lt_disc = type_param_bound_lifetime_discriminant();
    let pc_disc = type_param_bound_precise_capture_discriminant();
    let verb_disc = type_param_bound_verbatim_discriminant();

    let discs = [trait_disc, lt_disc, pc_disc, verb_disc];
    let split = split_by_discriminant(&mut bounds, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<syn::TraitBound>(trait_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::Lifetime>(lt_disc).unwrap().len(), 1);
    assert_eq!(
        ext.extract::<syn::PreciseCapture>(pc_disc).unwrap().len(),
        1
    );
    assert_eq!(
        ext.extract::<proc_macro2::TokenStream>(verb_disc)
            .unwrap()
            .len(),
        1
    );
}
