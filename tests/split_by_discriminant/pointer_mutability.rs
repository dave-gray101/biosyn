use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::parse_quote;
use syn::{PointerMutability, token};

#[test]
fn extract_pointer_mutability_const() {
    let const_tok: token::Const = parse_quote! { const };
    let mut_tok: token::Mut = parse_quote! { mut };

    let mut items: Vec<PointerMutability> = vec![
        PointerMutability::Const(const_tok.clone()),
        PointerMutability::Mut(mut_tok.clone()),
        PointerMutability::Const(const_tok.clone()),
    ];

    let disc = pointer_mutability_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let consts: Vec<&mut token::Const> = ext.extract(disc).expect("should find Const group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_pointer_mutability_mut() {
    let const_tok: token::Const = parse_quote! { const };
    let mut_tok: token::Mut = parse_quote! { mut };

    let mut items: Vec<PointerMutability> = vec![
        PointerMutability::Const(const_tok.clone()),
        PointerMutability::Mut(mut_tok.clone()),
        PointerMutability::Mut(mut_tok.clone()),
    ];

    let disc = pointer_mutability_mut_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let muts: Vec<&mut token::Mut> = ext.extract(disc).expect("should find Mut group");
    assert_eq!(muts.len(), 2);
}

#[test]
fn all_variants_in_one_split() {
    let const_tok: token::Const = parse_quote! { const };
    let mut_tok: token::Mut = parse_quote! { mut };

    let mut items: Vec<PointerMutability> = vec![
        PointerMutability::Const(const_tok.clone()),
        PointerMutability::Mut(mut_tok.clone()),
    ];

    let discs = [
        pointer_mutability_const_discriminant(),
        pointer_mutability_mut_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<token::Const>(pointer_mutability_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<token::Mut>(pointer_mutability_mut_discriminant())
            .unwrap()
            .len(),
        1
    );
}
