use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use proc_macro2::TokenStream;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Pat, parse_quote};

#[test]
fn extract_pat_const() {
    let mut pats: Vec<Pat> = vec![
        parse_quote! { const { 1 } },
        parse_quote! { const { 2 } },
        parse_quote! { _ },
    ];
    let disc = pat_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut pats, &[disc]);
    let consts: Vec<&mut syn::PatConst> = ext.extract(disc).expect("should find PatConst group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_pat_ident_and_wild() {
    let mut pats: Vec<Pat> = vec![
        parse_quote! { ref x },
        parse_quote! { ref y },
        parse_quote! { _ },
    ];

    let ident_disc = pat_ident_discriminant();
    let wild_disc = pat_wild_discriminant();
    let mut ext = make_biosyn_extractor(&mut pats, &[ident_disc, wild_disc]);

    let ids: Vec<&mut syn::PatIdent> = ext.extract(ident_disc).expect("should find PatIdent");
    assert_eq!(ids.len(), 2);

    let wilds: Vec<&mut syn::PatWild> = ext.extract(wild_disc).expect("should find PatWild");
    assert_eq!(wilds.len(), 1);
}

#[test]
fn extract_other_simple_variants() {
    // build a `Pat::Type` via parsing a FnArg as `x: u8`
    let p_type: Pat = if let syn::FnArg::Typed(pt) = parse_quote! { x: u8 } {
        pt.into()
    } else {
        unreachable!()
    };
    let mut pats: Vec<Pat> = vec![
        parse_quote! { 42 },
        parse_quote! { foo!() },
        parse_quote! { a | b },
        parse_quote! { (a) },
        parse_quote! { Color::Red },
        parse_quote! { 1..=2 },
        parse_quote! { &x },
        parse_quote! { .. },
        parse_quote! { [a, b, ..] },
        parse_quote! { S { x, .. } },
        parse_quote! { (a, b) },
        parse_quote! { S(a, b) },
        p_type,
    ];

    let discs: Vec<std::mem::Discriminant<Pat>> =
        pats.iter().map(|p| std::mem::discriminant(p)).collect();
    let split = split_by_discriminant(&mut pats, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(ext.extract::<syn::PatLit>(pat_lit_discriminant()).is_some());
    assert!(
        ext.extract::<syn::PatMacro>(pat_macro_discriminant())
            .is_some()
    );
    assert!(ext.extract::<syn::PatOr>(pat_or_discriminant()).is_some());
    assert!(
        ext.extract::<syn::PatParen>(pat_paren_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatPath>(pat_path_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatRange>(pat_range_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatReference>(pat_reference_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatRest>(pat_rest_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatSlice>(pat_slice_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatStruct>(pat_struct_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatTuple>(pat_tuple_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatTupleStruct>(pat_tuple_struct_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatType>(pat_type_discriminant())
            .is_some()
    );
}

#[test]
fn all_pat_variants_in_one_split() {
    let verb_ts: TokenStream = "unparseable".parse().unwrap();

    // as above, construct a dedicated PatType
    let p_type: Pat = if let syn::FnArg::Typed(pt) = parse_quote! { x: u8 } {
        pt.into()
    } else {
        unreachable!()
    };

    let mut pats: Vec<Pat> = vec![
        parse_quote! { const { 0 } },
        parse_quote! { ref x },
        parse_quote! { 1 },
        parse_quote! { foo!() },
        parse_quote! { a | b },
        parse_quote! { (a) },
        parse_quote! { Color::Red },
        parse_quote! { 1..=2 },
        parse_quote! { &x },
        parse_quote! { .. },
        parse_quote! { [a, b, ..] },
        parse_quote! { S { x, .. } },
        parse_quote! { (a, b) },
        parse_quote! { S(a) },
        p_type,
        Pat::Verbatim(verb_ts.clone()),
        parse_quote! { _ },
    ];

    let discs: Vec<std::mem::Discriminant<Pat>> =
        pats.iter().map(|p| std::mem::discriminant(p)).collect();
    let split = split_by_discriminant(&mut pats, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(
        ext.extract::<syn::PatConst>(pat_const_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatIdent>(pat_ident_discriminant())
            .is_some()
    );
    assert!(ext.extract::<syn::PatLit>(pat_lit_discriminant()).is_some());
    assert!(
        ext.extract::<syn::PatMacro>(pat_macro_discriminant())
            .is_some()
    );
    assert!(ext.extract::<syn::PatOr>(pat_or_discriminant()).is_some());
    assert!(
        ext.extract::<syn::PatParen>(pat_paren_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatPath>(pat_path_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatRange>(pat_range_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatReference>(pat_reference_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatRest>(pat_rest_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatSlice>(pat_slice_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatStruct>(pat_struct_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatTuple>(pat_tuple_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatTupleStruct>(pat_tuple_struct_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatType>(pat_type_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<TokenStream>(pat_verbatim_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::PatWild>(pat_wild_discriminant())
            .is_some()
    );
}
