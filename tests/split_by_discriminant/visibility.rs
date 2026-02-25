use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::token;
use syn::{Visibility, parse_quote};

#[test]
fn extract_visibility_public() {
    let mut items: Vec<Visibility> = vec![
        parse_quote! { pub },
        parse_quote! { pub(crate) },
        parse_quote! {},
    ];

    let disc = visibility_public_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let pubs: Vec<&mut token::Pub> = ext.extract(disc).expect("should find public");
    assert_eq!(pubs.len(), 1);
}

#[test]
fn extract_visibility_restricted() {
    let mut items: Vec<Visibility> = vec![
        parse_quote! { pub(crate) },
        parse_quote! { pub },
        parse_quote! {},
    ];

    let disc = visibility_restricted_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let res: Vec<&mut syn::VisRestricted> = ext.extract(disc).expect("should find restricted");
    assert_eq!(res.len(), 1);
}

#[test]
fn all_visibility_variants_in_one_split() {
    let mut items: Vec<Visibility> = vec![
        parse_quote! { pub },
        parse_quote! { pub(crate) },
        parse_quote! {},
    ];

    let discs = [
        visibility_public_discriminant(),
        visibility_restricted_discriminant(),
        visibility_inherited_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<token::Pub>(visibility_public_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::VisRestricted>(visibility_restricted_discriminant())
            .unwrap()
            .len(),
        1
    );
    // inherited variant carries no payload; there isn't a concrete type to
    // request, so just verify the public/restricted counts above and assume
    // the remaining element is inherited.
}
