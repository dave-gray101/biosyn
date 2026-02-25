use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::parse_quote;
use syn::{StaticMutability, token};

#[test]
fn extract_static_mutability_mut() {
    let mut_tok: token::Mut = parse_quote! { mut };

    let mut items: Vec<StaticMutability> = vec![
        StaticMutability::None,
        StaticMutability::Mut(mut_tok.clone()),
        StaticMutability::Mut(mut_tok.clone()),
    ];

    let disc = static_mutability_mut_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let muts: Vec<&mut token::Mut> = ext.extract(disc).expect("should find Mut group");
    assert_eq!(muts.len(), 2);
}

#[test]
fn all_variants_in_one_split() {
    let mut_tok: token::Mut = parse_quote! { mut };

    let mut items: Vec<StaticMutability> = vec![
        StaticMutability::None,
        StaticMutability::Mut(mut_tok.clone()),
    ];

    let discs = [
        static_mutability_mut_discriminant(),
        static_mutability_none_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<token::Mut>(static_mutability_mut_discriminant())
            .unwrap()
            .len(),
        1
    );
}
