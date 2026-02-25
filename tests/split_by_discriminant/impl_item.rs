use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{ImplItem, parse_quote};

#[test]
fn extract_impl_item_const() {
    let mut items: Vec<ImplItem> = vec![
        parse_quote! { const A: u8 = 0; },
        parse_quote! { const B: bool = true; },
        parse_quote! { fn f() {} },
    ];
    let disc = impl_item_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let consts: Vec<&mut syn::ImplItemConst> =
        ext.extract(disc).expect("should find ImplItemConst group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_impl_item_fn() {
    let mut items: Vec<ImplItem> = vec![
        parse_quote! { fn a() {} },
        parse_quote! { fn b(x: i32) -> i32 { x } },
        parse_quote! { const C: (); },
    ];
    let disc = impl_item_fn_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let fns: Vec<&mut syn::ImplItemFn> = ext.extract(disc).expect("should find ImplItemFn group");
    assert_eq!(fns.len(), 2);
}

#[test]
fn extract_impl_item_type() {
    let mut items: Vec<ImplItem> = vec![
        parse_quote! { type A = u8; },
        parse_quote! { type B = usize; },
        parse_quote! { fn f() {} },
    ];
    let disc = impl_item_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let types: Vec<&mut syn::ImplItemType> =
        ext.extract(disc).expect("should find ImplItemType group");
    assert_eq!(types.len(), 2);
}

#[test]
fn extract_impl_item_macro() {
    let mut items: Vec<ImplItem> = vec![
        parse_quote! { foo!(); },
        parse_quote! { bar!(x); },
        parse_quote! { fn f() {} },
    ];
    let disc = impl_item_macro_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let macros: Vec<&mut syn::ImplItemMacro> =
        ext.extract(disc).expect("should find ImplItemMacro group");
    assert_eq!(macros.len(), 2);
}

#[test]
fn extract_impl_item_verbatim() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let ts: TokenStream = "unparseable # garbage".parse().unwrap();
    let mut items: Vec<ImplItem> = vec![ImplItem::Verbatim(ts.clone()), parse_quote! { fn f() {} }];
    let disc = mem_discriminant(&ImplItem::Verbatim(ts));
    let split = split_by_discriminant(&mut items, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verb: Vec<&mut TokenStream> = ext.extract(disc).expect("should find ImplItem verbatim");
    assert_eq!(verb.len(), 1);
}

#[test]
fn all_impl_variants_in_one_split() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let verbatim_ts: TokenStream = "unparseable #".parse().unwrap();

    let mut items: Vec<ImplItem> = vec![
        parse_quote! { const A: u8 = 0; },
        parse_quote! { fn f() {} },
        parse_quote! { type T = (); },
        parse_quote! { foo!(); },
        ImplItem::Verbatim(verbatim_ts.clone()),
    ];

    let verbatim_disc = mem_discriminant(&ImplItem::Verbatim(verbatim_ts));
    let discs = [
        impl_item_const_discriminant(),
        impl_item_fn_discriminant(),
        impl_item_type_discriminant(),
        impl_item_macro_discriminant(),
        verbatim_disc,
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::ImplItemConst>(impl_item_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ImplItemFn>(impl_item_fn_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ImplItemType>(impl_item_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ImplItemMacro>(impl_item_macro_discriminant())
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
