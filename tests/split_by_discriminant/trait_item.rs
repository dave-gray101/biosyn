use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{TraitItem, parse_quote};

#[test]
fn extract_trait_item_const() {
    let mut items: Vec<TraitItem> = vec![
        parse_quote! { const A: (); },
        parse_quote! { const B: (); },
        parse_quote! { fn f(); },
    ];
    let disc = trait_item_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let consts: Vec<&mut syn::TraitItemConst> =
        ext.extract(disc).expect("should find TraitItemConst group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_trait_item_fn() {
    let mut items: Vec<TraitItem> = vec![
        parse_quote! { fn a(); },
        parse_quote! { fn b() -> i32; },
        parse_quote! { type T; },
    ];
    let disc = trait_item_fn_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let fns: Vec<&mut syn::TraitItemFn> = ext.extract(disc).expect("should find TraitItemFn group");
    assert_eq!(fns.len(), 2);
}

#[test]
fn extract_trait_item_type() {
    let mut items: Vec<TraitItem> = vec![
        parse_quote! { type A; },
        parse_quote! { type B = usize; },
        parse_quote! { fn f(); },
    ];
    let disc = trait_item_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let types: Vec<&mut syn::TraitItemType> =
        ext.extract(disc).expect("should find TraitItemType group");
    assert_eq!(types.len(), 2);
}

#[test]
fn extract_trait_item_macro() {
    let mut items: Vec<TraitItem> = vec![
        parse_quote! { foo!(); },
        parse_quote! { bar!(x); },
        parse_quote! { fn f(); },
    ];
    let disc = trait_item_macro_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let macros: Vec<&mut syn::TraitItemMacro> =
        ext.extract(disc).expect("should find TraitItemMacro group");
    assert_eq!(macros.len(), 2);
}

#[test]
fn extract_trait_item_verbatim() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let ts: TokenStream = "unparseable # garbage".parse().unwrap();
    let mut items: Vec<TraitItem> = vec![TraitItem::Verbatim(ts.clone()), parse_quote! { fn f(); }];
    let disc = mem_discriminant(&TraitItem::Verbatim(ts));
    let split = split_by_discriminant(&mut items, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verb: Vec<&mut TokenStream> = ext.extract(disc).expect("should find TraitItem verbatim");
    assert_eq!(verb.len(), 1);
}

#[test]
fn all_trait_variants_in_one_split() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let verbatim_ts: TokenStream = "unparseable #".parse().unwrap();

    let mut items: Vec<TraitItem> = vec![
        parse_quote! { const A: (); },
        parse_quote! { fn f(); },
        parse_quote! { type T; },
        parse_quote! { foo!(); },
        TraitItem::Verbatim(verbatim_ts.clone()),
    ];

    let verbatim_disc = mem_discriminant(&TraitItem::Verbatim(verbatim_ts));
    let discs = [
        trait_item_const_discriminant(),
        trait_item_fn_discriminant(),
        trait_item_type_discriminant(),
        trait_item_macro_discriminant(),
        verbatim_disc,
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::TraitItemConst>(trait_item_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TraitItemFn>(trait_item_fn_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TraitItemType>(trait_item_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TraitItemMacro>(trait_item_macro_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<proc_macro2::TokenStream>(verbatim_disc)
            .unwrap()
            .len(),
        1
    );
}
