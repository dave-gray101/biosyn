use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Meta, parse_quote};

#[test]
fn extract_meta_path() {
    let mut metas: Vec<Meta> = vec![
        parse_quote! { foo },
        parse_quote! { foo(bar) },
        parse_quote! { foo = "bar" },
    ];
    let disc = meta_path_discriminant();
    let mut ext = make_biosyn_extractor(&mut metas, &[disc]);
    let paths: Vec<&mut syn::Path> = ext.extract(disc).expect("should find Meta::Path group");
    assert_eq!(paths.len(), 1);
}

#[test]
fn extract_meta_list() {
    let mut metas: Vec<Meta> = vec![
        parse_quote! { foo(bar) },
        parse_quote! { foo },
        parse_quote! { foo = "bar" },
    ];
    let disc = meta_list_discriminant();
    let mut ext = make_biosyn_extractor(&mut metas, &[disc]);
    let lists: Vec<&mut syn::MetaList> = ext.extract(disc).expect("should find Meta::List group");
    assert_eq!(lists.len(), 1);
}

#[test]
fn extract_meta_name_value() {
    let mut metas: Vec<Meta> = vec![
        parse_quote! { foo = "bar" },
        parse_quote! { foo },
        parse_quote! { foo(bar) },
    ];
    let disc = meta_name_value_discriminant();
    let mut ext = make_biosyn_extractor(&mut metas, &[disc]);
    let name_vals: Vec<&mut syn::MetaNameValue> = ext
        .extract(disc)
        .expect("should find Meta::NameValue group");
    assert_eq!(name_vals.len(), 1);
}

#[test]
fn all_meta_variants_in_one_split() {
    let mut metas: Vec<Meta> = vec![
        parse_quote! { foo },
        parse_quote! { foo(bar) },
        parse_quote! { foo = "bar" },
    ];

    let path_disc = meta_path_discriminant();
    let list_disc = meta_list_discriminant();
    let name_disc = meta_name_value_discriminant();
    let discs = [path_disc, list_disc, name_disc];

    let split = split_by_discriminant(&mut metas, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<syn::Path>(path_disc).unwrap().len(), 1);
    assert_eq!(ext.extract::<syn::MetaList>(list_disc).unwrap().len(), 1);
    assert_eq!(
        ext.extract::<syn::MetaNameValue>(name_disc).unwrap().len(),
        1
    );
}
