use biosyn::discriminant::*;
use biosyn::split_by_discriminant::make_biosyn_extractor;
use syn::{Type, parse_quote};

#[test]
fn extract_type_variants() {
    let mut types: Vec<Type> = vec![
        parse_quote! { [u8; 3] },
        parse_quote! { fn(u8) -> bool },
        {
            let grp = syn::Type::Group(syn::TypeGroup {
                group_token: Default::default(),
                elem: Box::new(parse_quote! { u8 }),
            });
            grp
        },
        parse_quote! { impl Send },
        parse_quote! { _ },
        parse_quote! { foo!() },
        parse_quote! { ! },
        parse_quote! { (u8) },
        parse_quote! { core::option::Option<u8> },
        parse_quote! { *const u8 },
        parse_quote! { &u8 },
        parse_quote! { [u8] },
        parse_quote! { dyn std::fmt::Debug },
        parse_quote! { (u8, i32) },
        Type::Verbatim("garbage".parse().unwrap()),
    ];

    let discs = [
        type_array_discriminant(),
        type_barefn_discriminant(),
        type_group_discriminant(),
        type_impl_trait_discriminant(),
        type_infer_discriminant(),
        type_macro_discriminant(),
        type_never_discriminant(),
        type_paren_discriminant(),
        type_path_discriminant(),
        type_ptr_discriminant(),
        type_reference_discriminant(),
        type_slice_discriminant(),
        type_trait_object_discriminant(),
        type_tuple_discriminant(),
        type_verbatim_discriminant(),
    ];

    let mut ext = make_biosyn_extractor(&mut types, &discs);

    assert_eq!(
        ext.extract::<syn::TypeArray>(type_array_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeBareFn>(type_barefn_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeGroup>(type_group_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeImplTrait>(type_impl_trait_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeInfer>(type_infer_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeMacro>(type_macro_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeNever>(type_never_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeParen>(type_paren_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypePath>(type_path_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypePtr>(type_ptr_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeReference>(type_reference_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeSlice>(type_slice_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeTraitObject>(type_trait_object_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::TypeTuple>(type_tuple_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<proc_macro2::TokenStream>(type_verbatim_discriminant())
            .unwrap()
            .len(),
        1
    );
}
