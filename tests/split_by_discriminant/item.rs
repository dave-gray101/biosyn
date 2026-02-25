use biosyn::discriminant::*;
use biosyn::split_by_discriminant::BiosynExtractor;
use biosyn::split_by_discriminant::make_biosyn_extractor;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Item, parse_quote};

#[test]
fn extract_item_const() {
    let mut items: Vec<Item> = vec![
        parse_quote! { const A: u32 = 1; },
        parse_quote! { const B: u32 = 2; },
        parse_quote! { fn foo() {} },
    ];
    let disc = item_const_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let consts: Vec<&mut syn::ItemConst> = ext.extract(disc).expect("should find ItemConst group");
    assert_eq!(consts.len(), 2);
}

#[test]
fn extract_item_enum() {
    let mut items: Vec<Item> = vec![
        parse_quote! { enum Color { Red, Green, Blue } },
        parse_quote! { struct Foo; },
    ];
    let disc = item_enum_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let enums: Vec<&mut syn::ItemEnum> = ext.extract(disc).expect("should find ItemEnum group");
    assert_eq!(enums.len(), 1);
}

#[test]
fn extract_item_extern_crate() {
    let mut items: Vec<Item> = vec![
        parse_quote! { extern crate alloc; },
        parse_quote! { extern crate std; },
        parse_quote! { use std::mem; },
    ];
    let disc = item_extern_crate_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let crates: Vec<&mut syn::ItemExternCrate> = ext
        .extract(disc)
        .expect("should find ItemExternCrate group");
    assert_eq!(crates.len(), 2);
}

#[test]
fn extract_item_fn() {
    let mut items: Vec<Item> = vec![
        parse_quote! { fn alpha() {} },
        parse_quote! { fn beta(x: i32) -> i32 { x } },
        parse_quote! { fn gamma() -> bool { true } },
        parse_quote! { struct NotAFn; },
    ];
    let disc = item_fn_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let fns: Vec<&mut syn::ItemFn> = ext.extract(disc).expect("should find ItemFn group");
    assert_eq!(fns.len(), 3);
}

#[test]
fn extract_item_foreign_mod() {
    let mut items: Vec<Item> = vec![
        parse_quote! { extern "C" { fn c_func(); } },
        parse_quote! { fn rust_func() {} },
    ];
    let disc = item_foreign_mod_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let mods: Vec<&mut syn::ItemForeignMod> =
        ext.extract(disc).expect("should find ItemForeignMod group");
    assert_eq!(mods.len(), 1);
}

#[test]
fn extract_item_impl() {
    let mut items: Vec<Item> = vec![
        parse_quote! { impl Foo {} },
        parse_quote! { impl Bar {} },
        parse_quote! { trait Baz {} },
    ];
    let disc = item_impl_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let impls: Vec<&mut syn::ItemImpl> = ext.extract(disc).expect("should find ItemImpl group");
    assert_eq!(impls.len(), 2);
}

#[test]
fn extract_item_macro() {
    let mut items: Vec<Item> = vec![
        parse_quote! { macro_rules! foo { () => {} } },
        parse_quote! { macro_rules! bar { ($x:expr) => { $x } } },
        parse_quote! { const X: u8 = 0; },
    ];
    let disc = item_macro_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let macros: Vec<&mut syn::ItemMacro> = ext.extract(disc).expect("should find ItemMacro group");
    assert_eq!(macros.len(), 2);
}

#[test]
fn extract_item_mod() {
    let mut items: Vec<Item> = vec![
        parse_quote! { mod foo {} },
        parse_quote! { mod bar {} },
        parse_quote! { use self::baz::*; },
    ];
    let disc = item_mod_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let mods: Vec<&mut syn::ItemMod> = ext.extract(disc).expect("should find ItemMod group");
    assert_eq!(mods.len(), 2);
}

#[test]
fn extract_item_static() {
    let mut items: Vec<Item> = vec![
        parse_quote! { static FOO: u8 = 0; },
        parse_quote! { static BAR: &str = "hi"; },
        parse_quote! { const BAZ: u8 = 1; },
    ];
    let disc = item_static_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let statics: Vec<&mut syn::ItemStatic> =
        ext.extract(disc).expect("should find ItemStatic group");
    assert_eq!(statics.len(), 2);
}

#[test]
fn extract_item_struct() {
    let mut items: Vec<Item> = vec![
        parse_quote! { struct Unit; },
        parse_quote! { struct Tuple(u8, u16); },
        parse_quote! { enum NotAStruct {} },
    ];
    let disc = item_struct_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let structs: Vec<&mut syn::ItemStruct> =
        ext.extract(disc).expect("should find ItemStruct group");
    assert_eq!(structs.len(), 2);
}

#[test]
fn extract_item_trait() {
    let mut items: Vec<Item> = vec![
        parse_quote! { trait Foo {} },
        parse_quote! { trait Bar: Foo {} },
        parse_quote! { impl Foo for () {} },
    ];
    let disc = item_trait_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let traits: Vec<&mut syn::ItemTrait> = ext.extract(disc).expect("should find ItemTrait group");
    assert_eq!(traits.len(), 2);
}

#[test]
fn extract_item_trait_alias() {
    let mut items: Vec<Item> = vec![
        parse_quote! { trait Printable = std::fmt::Display; },
        parse_quote! { trait Regular {} },
    ];
    let disc = item_trait_alias_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let aliases: Vec<&mut syn::ItemTraitAlias> =
        ext.extract(disc).expect("should find ItemTraitAlias group");
    assert_eq!(aliases.len(), 1);
}

#[test]
fn extract_item_type() {
    let mut items: Vec<Item> = vec![
        parse_quote! { type Meters = f64; },
        parse_quote! { type Seconds = f64; },
        parse_quote! { struct NotAType; },
    ];
    let disc = item_type_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let types: Vec<&mut syn::ItemType> = ext.extract(disc).expect("should find ItemType group");
    assert_eq!(types.len(), 2);
}

#[test]
fn extract_item_union() {
    let mut items: Vec<Item> = vec![
        parse_quote! { union SmallInt { u: u8, i: i8 } },
        parse_quote! { struct AlsoNot; },
    ];
    let disc = item_union_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let unions: Vec<&mut syn::ItemUnion> = ext.extract(disc).expect("should find ItemUnion group");
    assert_eq!(unions.len(), 1);
}

#[test]
fn extract_item_use() {
    let mut items: Vec<Item> = vec![
        parse_quote! { use std::collections::HashMap; },
        parse_quote! { use std::fmt; },
        parse_quote! { use std::mem::discriminant; },
        parse_quote! { fn not_a_use() {} },
    ];
    let disc = item_use_discriminant();
    let mut ext = make_biosyn_extractor(&mut items, &[disc]);
    let uses: Vec<&mut syn::ItemUse> = ext.extract(disc).expect("should find ItemUse group");
    assert_eq!(uses.len(), 3);
}

#[test]
fn extract_item_verbatim() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let ts: TokenStream = "unparseable # garbage".parse().unwrap();
    let mut items: Vec<Item> = vec![
        Item::Verbatim(ts.clone()),
        parse_quote! { fn not_verbatim() {} },
    ];
    let disc = mem_discriminant(&Item::Verbatim(ts));
    let split = split_by_discriminant(&mut items, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verbatim: Vec<&mut TokenStream> = ext.extract(disc).expect("should find Verbatim group");
    assert_eq!(verbatim.len(), 1);
}

/// Smoke test: split a heterogeneous Vec by all Item discriminants at once and
/// verify that each variant extracts to exactly the expected count.
#[test]
fn all_variants_in_one_split() {
    use proc_macro2::TokenStream;
    use std::mem::discriminant as mem_discriminant;

    let verbatim_ts: TokenStream = "unparseable #".parse().unwrap();

    let mut items: Vec<Item> = vec![
        parse_quote! { const A: u8 = 0; },
        parse_quote! { enum E {} },
        parse_quote! { extern crate alloc; },
        parse_quote! { fn f() {} },
        parse_quote! { extern "C" {} },
        parse_quote! { impl () {} },
        parse_quote! { macro_rules! m { () => {} } },
        parse_quote! { mod m {} },
        parse_quote! { static S: u8 = 0; },
        parse_quote! { struct S; },
        parse_quote! { trait T {} },
        parse_quote! { trait TA = Clone; },
        parse_quote! { type T = (); },
        parse_quote! { union U { f: u8 } },
        parse_quote! { use std::mem; },
        Item::Verbatim(verbatim_ts.clone()),
    ];

    let verbatim_disc = mem_discriminant(&Item::Verbatim(verbatim_ts));
    let discs = [
        item_const_discriminant(),
        item_enum_discriminant(),
        item_extern_crate_discriminant(),
        item_fn_discriminant(),
        item_foreign_mod_discriminant(),
        item_impl_discriminant(),
        item_macro_discriminant(),
        item_mod_discriminant(),
        item_static_discriminant(),
        item_struct_discriminant(),
        item_trait_discriminant(),
        item_trait_alias_discriminant(),
        item_type_discriminant(),
        item_union_discriminant(),
        item_use_discriminant(),
        verbatim_disc,
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::ItemConst>(item_const_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemEnum>(item_enum_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemExternCrate>(item_extern_crate_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemFn>(item_fn_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemForeignMod>(item_foreign_mod_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemImpl>(item_impl_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemMacro>(item_macro_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemMod>(item_mod_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemStatic>(item_static_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemStruct>(item_struct_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemTrait>(item_trait_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemTraitAlias>(item_trait_alias_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemType>(item_type_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemUnion>(item_union_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::ItemUse>(item_use_discriminant())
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
