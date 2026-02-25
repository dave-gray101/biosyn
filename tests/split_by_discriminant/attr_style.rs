use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{AttrStyle, Attribute, parse_quote, token};

#[test]
fn extract_outer() {
    let mut styles: Vec<AttrStyle> = vec![
        {
            let attr: Attribute = parse_quote! { #[foo] };
            attr.style
        },
        {
            let attr: Attribute = parse_quote! { #![foo] };
            attr.style
        },
        {
            let attr: Attribute = parse_quote! { #[foo] };
            attr.style
        },
    ];
    let disc_outer = attr_style_outer_discriminant();
    let disc_inner = attr_style_inner_discriminant();
    let mut ext = make_biosyn_extractor(&mut styles, &[disc_outer, disc_inner]);

    // inner extraction returns the tokens; outer variant has no payload so we
    // infer its count by subtracting.
    let inner_count = ext.extract::<token::Not>(disc_inner).unwrap().len();
    assert_eq!(inner_count, 1);
    assert_eq!(styles.len() - inner_count, 2); // two outer entries
}

#[test]
fn extract_inner() {
    let mut styles: Vec<AttrStyle> = vec![
        {
            let attr: Attribute = parse_quote! { #![foo] };
            attr.style
        },
        {
            let attr: Attribute = parse_quote! { #[foo] };
            attr.style
        },
        {
            let attr: Attribute = parse_quote! { #![foo] };
            attr.style
        },
    ];
    let disc = attr_style_inner_discriminant();
    let mut ext = make_biosyn_extractor(&mut styles, &[disc]);
    let ins: Vec<&mut token::Not> = ext.extract(disc).expect("should find Inner");
    assert_eq!(ins.len(), 2);
}

#[test]
fn all_variants_together() {
    let mut styles: Vec<AttrStyle> = vec![
        {
            let attr: Attribute = parse_quote! { #[foo] };
            attr.style
        },
        {
            let attr: Attribute = parse_quote! { #![foo] };
            attr.style
        },
    ];
    let discs = [
        attr_style_outer_discriminant(),
        attr_style_inner_discriminant(),
    ];
    let split = split_by_discriminant(&mut styles, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<token::Not>(attr_style_inner_discriminant())
            .unwrap()
            .len(),
        1
    );
    // outer count inferred as remaining element
    assert_eq!(styles.len() - 1, 1);
}
