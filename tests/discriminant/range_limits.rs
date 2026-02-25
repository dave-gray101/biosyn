use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::RangeLimits;
use syn::parse_quote;

#[test]
fn range_limits_discriminants_match_manual_parse() {
    assert_eq!(
        range_limits_half_open_discriminant(),
        mem_discriminant(&RangeLimits::HalfOpen(parse_quote! { .. }))
    );
    assert_eq!(
        range_limits_closed_discriminant(),
        mem_discriminant(&RangeLimits::Closed(parse_quote! { ..= }))
    );
}

#[test]
fn range_limits_discriminants_are_unique() {
    let variants = vec![
        range_limits_half_open_discriminant(),
        range_limits_closed_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "range_limits discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
