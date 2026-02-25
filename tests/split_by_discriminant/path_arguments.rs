use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{PathArguments, parse_quote};

#[test]
fn extract_angle_and_parenthesized() {
    let mut args: Vec<PathArguments> = vec![
        PathArguments::None,
        PathArguments::AngleBracketed(parse_quote! { <T> }),
        PathArguments::Parenthesized(parse_quote! { (A) -> B }),
    ];

    let angle_disc = path_arguments_angle_bracketed_discriminant();
    let paren_disc = path_arguments_parenthesized_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[angle_disc, paren_disc]);

    let angles: Vec<&mut syn::AngleBracketedGenericArguments> = ext
        .extract(angle_disc)
        .expect("should find angle-bracketed group");
    assert_eq!(angles.len(), 1);

    let parens: Vec<&mut syn::ParenthesizedGenericArguments> = ext
        .extract(paren_disc)
        .expect("should find parenthesized group");
    assert_eq!(parens.len(), 1);
}

#[test]
fn all_path_arguments_in_one_split() {
    let mut args: Vec<PathArguments> = vec![
        PathArguments::None,
        PathArguments::AngleBracketed(parse_quote! { <T> }),
        PathArguments::Parenthesized(parse_quote! { (A) -> B }),
    ];

    let discs: Vec<std::mem::Discriminant<PathArguments>> =
        args.iter().map(|a| std::mem::discriminant(a)).collect();

    let split = split_by_discriminant(&mut args, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(
        ext.extract::<syn::AngleBracketedGenericArguments>(
            path_arguments_angle_bracketed_discriminant()
        )
        .is_some()
    );
    assert!(
        ext.extract::<syn::ParenthesizedGenericArguments>(
            path_arguments_parenthesized_discriminant()
        )
        .is_some()
    );
}
