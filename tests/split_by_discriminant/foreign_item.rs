use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{ForeignItem, parse_quote};

#[test]
fn extract_foreign_item_fn() {
    let mut items: Vec<ForeignItem> = vec![
        parse_quote! { fn a(); },
        parse_quote! { fn b() -> i32; },
        parse_quote! { static S: u8; },
    ];
    let disc = foreign_item_fn_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let fns: Vec<&mut syn::ForeignItemFn> = ext.extract(disc).expect("should find Fn group");
    assert_eq!(fns.len(), 2);
}

#[test]
fn extract_foreign_item_static() {
    let mut items: Vec<ForeignItem> = vec![
        parse_quote! { static A: u8; },
        parse_quote! { static B: i32; },
        parse_quote! { type T; },
    ];
    let disc = foreign_item_static_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let stats: Vec<&mut syn::ForeignItemStatic> =
        ext.extract(disc).expect("should find Static group");
    assert_eq!(stats.len(), 2);
}

#[test]
fn extract_foreign_item_type() {
    let mut items: Vec<ForeignItem> = vec![
        parse_quote! { type A; },
        parse_quote! { type B; },
        parse_quote! { fn f(); },
    ];
    let disc = foreign_item_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let types: Vec<&mut syn::ForeignItemType> = ext.extract(disc).expect("should find Type group");
    assert_eq!(types.len(), 2);
}

#[test]
fn extract_foreign_item_macro() {
    let mut items: Vec<ForeignItem> = vec![
        parse_quote! { foo!(); },
        parse_quote! { bar!(x); },
        parse_quote! { fn f(); },
    ];
    let disc = foreign_item_macro_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let macros: Vec<&mut syn::ForeignItemMacro> =
        ext.extract(disc).expect("should find Macro group");
    assert_eq!(macros.len(), 2);
}

#[test]
fn extract_foreign_item_verbatim() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let ts: TokenStream = "unparseable # garbage".parse().unwrap();
    let mut items: Vec<ForeignItem> =
        vec![ForeignItem::Verbatim(ts.clone()), parse_quote! { fn f(); }];
    let disc = mem_discriminant(&ForeignItem::Verbatim(ts));
    let split = split_by_discriminant(&mut items, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verb: Vec<&mut TokenStream> = ext.extract(disc).expect("should find verbatim");
    assert_eq!(verb.len(), 1);
}

#[test]
fn all_foreign_variants_in_one_split() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let verbatim_ts: TokenStream = "unparseable #".parse().unwrap();

    let mut items: Vec<ForeignItem> = vec![
        parse_quote! { fn a(); },
        parse_quote! { static S: u8; },
        parse_quote! { type T; },
        parse_quote! { foo!(); },
        ForeignItem::Verbatim(verbatim_ts.clone()),
    ];

    let verbatim_disc = mem_discriminant(&ForeignItem::Verbatim(verbatim_ts));
    let discs = [
        foreign_item_fn_discriminant(),
        foreign_item_static_discriminant(),
        foreign_item_type_discriminant(),
        foreign_item_macro_discriminant(),
        verbatim_disc,
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::ForeignItemFn>(foreign_item_fn_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ForeignItemStatic>(foreign_item_static_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ForeignItemType>(foreign_item_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ForeignItemMacro>(foreign_item_macro_discriminant())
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
