use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::parse_quote;
use syn::{RangeLimits, token};

#[test]
fn extract_range_limits_half_open() {
    let dotdot: token::DotDot = parse_quote! { .. };
    let dotdoteq: token::DotDotEq = parse_quote! { ..= };

    let mut items: Vec<RangeLimits> = vec![
        RangeLimits::HalfOpen(dotdot.clone()),
        RangeLimits::Closed(dotdoteq.clone()),
        RangeLimits::HalfOpen(dotdot.clone()),
    ];

    let disc = range_limits_half_open_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let vec: Vec<&mut token::DotDot> = ext.extract(disc).expect("should find HalfOpen group");
    assert_eq!(vec.len(), 2);
}

#[test]
fn extract_range_limits_closed() {
    let dotdot: token::DotDot = parse_quote! { .. };
    let dotdoteq: token::DotDotEq = parse_quote! { ..= };

    let mut items: Vec<RangeLimits> = vec![
        RangeLimits::Closed(dotdoteq.clone()),
        RangeLimits::HalfOpen(dotdot.clone()),
        RangeLimits::Closed(dotdoteq.clone()),
    ];

    let disc = range_limits_closed_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let vec: Vec<&mut token::DotDotEq> = ext.extract(disc).expect("should find Closed group");
    assert_eq!(vec.len(), 2);
}

#[test]
fn all_variants_in_one_split() {
    let dotdot: token::DotDot = parse_quote! { .. };
    let dotdoteq: token::DotDotEq = parse_quote! { ..= };

    let mut items: Vec<RangeLimits> = vec![
        RangeLimits::HalfOpen(dotdot.clone()),
        RangeLimits::Closed(dotdoteq.clone()),
    ];

    let discs = [
        range_limits_half_open_discriminant(),
        range_limits_closed_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<token::DotDot>(range_limits_half_open_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<token::DotDotEq>(range_limits_closed_discriminant())
            .unwrap()
            .len(),
        1
    );
}
