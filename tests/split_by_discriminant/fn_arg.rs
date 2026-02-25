use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{FnArg, PatType, Receiver, parse_quote};

#[test]
fn extract_fn_arg_receiver() {
    let mut args: Vec<FnArg> = vec![
        parse_quote! { self },
        parse_quote! { x: i32 },
        parse_quote! { self },
    ];

    let disc = fn_arg_receiver_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[disc]);
    let recs: Vec<&mut Receiver> = ext.extract(disc).expect("should find Receiver group");
    assert_eq!(recs.len(), 2);
}

#[test]
fn extract_fn_arg_typed() {
    let mut args: Vec<FnArg> = vec![
        parse_quote! { a: u8 },
        parse_quote! { self },
        parse_quote! { b: bool },
    ];

    let disc = fn_arg_typed_discriminant();
    let mut ext = make_biosyn_extractor(&mut args, &[disc]);
    let tys: Vec<&mut PatType> = ext.extract(disc).expect("should find Typed group");
    assert_eq!(tys.len(), 2);
}

#[test]
fn all_fn_arg_variants_in_one_split() {
    let mut args: Vec<FnArg> = vec![
        parse_quote! { self },
        parse_quote! { x: i32 },
        parse_quote! { &self },
        parse_quote! { y: String },
    ];

    let disc_recv = fn_arg_receiver_discriminant();
    let disc_typed = fn_arg_typed_discriminant();
    let discs = [disc_recv, disc_typed];

    let split = split_by_discriminant(&mut args, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<Receiver>(disc_recv).unwrap().len(),
        2,
        "expected two receivers"
    );
    assert_eq!(
        ext.extract::<PatType>(disc_typed).unwrap().len(),
        2,
        "expected two typed args"
    );
}
