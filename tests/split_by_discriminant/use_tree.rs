#![cfg(feature = "split_by_discriminant")]

use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{UseTree, parse_quote};

#[test]
fn extract_use_tree_variants_individually() {
    let mut items: Vec<UseTree> = vec![
        parse_quote! { core::foo },
        parse_quote! { Foo },
        parse_quote! { Foo as Bar },
        parse_quote! { * },
        parse_quote! { {A, B} },
    ];

    let path_disc = use_tree_path_discriminant();
    let name_disc = use_tree_name_discriminant();
    let rename_disc = use_tree_rename_discriminant();
    let glob_disc = use_tree_glob_discriminant();
    let group_disc = use_tree_group_discriminant();

    let mut ext = make_biosyn_extractor(
        &mut items,
        &[path_disc, name_disc, rename_disc, glob_disc, group_disc],
    );

    let paths: Vec<&mut syn::UsePath> = ext.extract(path_disc).expect("should find UsePath");
    assert_eq!(paths.len(), 1);
    let names: Vec<&mut syn::UseName> = ext.extract(name_disc).expect("should find UseName");
    assert_eq!(names.len(), 1);
    let renames: Vec<&mut syn::UseRename> =
        ext.extract(rename_disc).expect("should find UseRename");
    assert_eq!(renames.len(), 1);
    let globs: Vec<&mut syn::UseGlob> = ext.extract(glob_disc).expect("should find UseGlob");
    assert_eq!(globs.len(), 1);
    let groups: Vec<&mut syn::UseGroup> = ext.extract(group_disc).expect("should find UseGroup");
    assert_eq!(groups.len(), 1);
}

#[test]
fn all_use_tree_variants_in_one_split() {
    let mut items: Vec<UseTree> = vec![
        parse_quote! { core::foo },
        parse_quote! { Foo },
        parse_quote! { Foo as Bar },
        parse_quote! { * },
        parse_quote! { {A, B} },
    ];

    let discs = [
        use_tree_path_discriminant(),
        use_tree_name_discriminant(),
        use_tree_rename_discriminant(),
        use_tree_glob_discriminant(),
        use_tree_group_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::UsePath>(use_tree_path_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::UseName>(use_tree_name_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::UseRename>(use_tree_rename_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::UseGlob>(use_tree_glob_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::UseGroup>(use_tree_group_discriminant())
            .unwrap()
            .len(),
        1
    );
}
