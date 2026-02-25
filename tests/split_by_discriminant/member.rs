use biosyn::discriminant::*;
use biosyn::split_by_discriminant::BiosynExtractor;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Member, parse_quote};

#[test]
fn extract_member_variants() {
    let mut members: Vec<Member> = vec![
        Member::Named(parse_quote! { foo }),
        Member::Unnamed(parse_quote! { 0 }),
    ];

    let named_disc = member_named_discriminant();
    let unnamed_disc = member_unnamed_discriminant();

    let discs = [named_disc, unnamed_disc];
    let split = split_by_discriminant(&mut members, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<syn::Ident>(named_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::Index>(unnamed_disc).unwrap().len(), 1);
}
