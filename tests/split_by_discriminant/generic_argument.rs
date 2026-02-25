use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{GenericArgument, parse_quote};

#[test]
fn extract_generic_argument_lifetime() {
    let mut args: Vec<GenericArgument> =
        vec![parse_quote! { 'a }, parse_quote! { u8 }, parse_quote! { 3 }];
    let disc = generic_argument_lifetime_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[disc]);
    let lts: Vec<&mut syn::Lifetime> = ext.extract(disc).expect("should find Lifetime group");
    assert_eq!(lts.len(), 1);
}

#[test]
fn extract_generic_argument_type() {
    let mut args: Vec<GenericArgument> =
        vec![parse_quote! { u8 }, parse_quote! { T }, parse_quote! { 'a }];
    let disc = generic_argument_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[disc]);
    let tys: Vec<&mut syn::Type> = ext.extract(disc).expect("should find Type group");
    assert_eq!(tys.len(), 2);
}

#[test]
fn extract_generic_argument_const() {
    let mut args: Vec<GenericArgument> =
        vec![parse_quote! { 1 }, parse_quote! { 2 }, parse_quote! { T }];
    let disc = generic_argument_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[disc]);
    let consts: Vec<&mut syn::Expr> = ext.extract(disc).expect("should find Const group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_generic_argument_associated() {
    let mut args: Vec<GenericArgument> = vec![
        parse_quote! { Item = u8 },
        parse_quote! { PANIC = false },
        parse_quote! { Item: Display },
    ];
    let assoc_type_disc = generic_argument_assoc_type_discriminant();
    let assoc_const_disc = generic_argument_assoc_const_discriminant();
    let constraint_disc = generic_argument_constraint_discriminant();

    let discs = [assoc_type_disc, assoc_const_disc, constraint_disc];
    let split = split_by_discriminant(&mut args, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::AssocType>(assoc_type_disc)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::AssocConst>(assoc_const_disc)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::Constraint>(constraint_disc)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn all_generic_arguments_in_one_split() {
    let mut args: Vec<GenericArgument> = vec![
        parse_quote! { 'a },
        parse_quote! { u8 },
        parse_quote! { 3 },
        parse_quote! { Item = u8 },
        parse_quote! { PANIC = false },
        parse_quote! { Item: Display },
    ];

    let discs = [
        generic_argument_lifetime_discriminant(),
        generic_argument_type_discriminant(),
        generic_argument_const_discriminant(),
        generic_argument_assoc_type_discriminant(),
        generic_argument_assoc_const_discriminant(),
        generic_argument_constraint_discriminant(),
    ];

    let split = split_by_discriminant(&mut args, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::Lifetime>(generic_argument_lifetime_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::Type>(generic_argument_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::Expr>(generic_argument_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::AssocType>(generic_argument_assoc_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::AssocConst>(generic_argument_assoc_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::Constraint>(generic_argument_constraint_discriminant())
            .unwrap()
            .len(),
        1
    );
}
