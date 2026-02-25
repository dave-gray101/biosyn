use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{ReturnType, parse_quote};

#[test]
fn extract_return_type_type() {
    let mut items: Vec<ReturnType> = vec![
        ReturnType::Default,
        parse_quote! { -> u32 },
        parse_quote! { -> bool },
    ];

    let type_disc = return_type_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[type_disc]);

    let tys: Vec<&mut syn::Type> = ext.extract(type_disc).expect("should find Type group");
    assert_eq!(tys.len(), 2);
}

#[test]
fn all_return_types_in_one_split() {
    let mut items: Vec<ReturnType> = vec![
        ReturnType::Default,
        parse_quote! { -> u32 },
        parse_quote! { -> bool },
    ];

    let discs: Vec<std::mem::Discriminant<ReturnType>> =
        items.iter().map(|i| std::mem::discriminant(i)).collect();

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(
        ext.extract::<syn::Type>(return_type_type_discriminant())
            .is_some()
    );
}
