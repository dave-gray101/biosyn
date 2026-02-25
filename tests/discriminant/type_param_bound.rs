use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn type_param_bound_discriminants_match_manual_parse() {
    let tb: syn::TypeParamBound = syn::TypeParamBound::Trait(parse_quote! { Sized });
    assert_eq!(type_param_bound_trait_discriminant(), mem_discriminant(&tb));

    let lt_bound: syn::TypeParamBound = syn::TypeParamBound::Lifetime(parse_quote! { 'a });
    assert_eq!(
        type_param_bound_lifetime_discriminant(),
        mem_discriminant(&lt_bound)
    );

    let pc_bound: syn::TypeParamBound =
        syn::TypeParamBound::PreciseCapture(parse_quote! { use<'a, T> });
    assert_eq!(
        type_param_bound_precise_capture_discriminant(),
        mem_discriminant(&pc_bound)
    );

    let verb_ts: proc_macro2::TokenStream = parse_quote! { oops };
    let verb_bound: syn::TypeParamBound = syn::TypeParamBound::Verbatim(verb_ts.clone());
    assert_eq!(
        type_param_bound_verbatim_discriminant(),
        mem_discriminant(&verb_bound)
    );
}

#[test]
fn type_param_bound_discriminants_are_unique() {
    let variants = vec![
        type_param_bound_trait_discriminant(),
        type_param_bound_lifetime_discriminant(),
        type_param_bound_precise_capture_discriminant(),
        type_param_bound_verbatim_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
