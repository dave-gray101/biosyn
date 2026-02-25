use biosyn::discriminant::*;
use proc_macro2::TokenStream;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn type_discriminants_match_manual_parse() {
    assert_eq!(
        type_array_discriminant(),
        mem_discriminant(&parse_quote! { [u8; 3] })
    );
    assert_eq!(
        type_barefn_discriminant(),
        mem_discriminant(&parse_quote! { fn(u8) -> bool })
    );
    assert_eq!(
        type_group_discriminant(),
        mem_discriminant(&{
            let grp = syn::Type::Group(syn::TypeGroup {
                group_token: Default::default(),
                elem: Box::new(parse_quote! { u8 }),
            });
            grp
        })
    );
    assert_eq!(
        type_impl_trait_discriminant(),
        mem_discriminant(&parse_quote! { impl Send })
    );
    assert_eq!(
        type_infer_discriminant(),
        mem_discriminant(&parse_quote! { _ })
    );
    assert_eq!(
        type_macro_discriminant(),
        mem_discriminant(&parse_quote! { foo!() })
    );
    assert_eq!(
        type_never_discriminant(),
        mem_discriminant(&parse_quote! { ! })
    );
    assert_eq!(
        type_paren_discriminant(),
        mem_discriminant(&parse_quote! { (u8) })
    );
    assert_eq!(
        type_path_discriminant(),
        mem_discriminant(&parse_quote! { core::option::Option<u8> })
    );
    assert_eq!(
        type_ptr_discriminant(),
        mem_discriminant(&parse_quote! { *const u8 })
    );
    assert_eq!(
        type_reference_discriminant(),
        mem_discriminant(&parse_quote! { &u8 })
    );
    assert_eq!(
        type_slice_discriminant(),
        mem_discriminant(&parse_quote! { [u8] })
    );
    assert_eq!(
        type_trait_object_discriminant(),
        mem_discriminant(&parse_quote! { dyn std::fmt::Debug })
    );
    assert_eq!(
        type_tuple_discriminant(),
        mem_discriminant(&parse_quote! { (u8, i32) })
    );
    assert_eq!(
        type_verbatim_discriminant(),
        mem_discriminant(&{
            let ts: TokenStream = parse_quote! { unparseable };
            syn::Type::Verbatim(ts)
        })
    );
}

#[test]
fn type_discriminants_are_unique() {
    let variants = vec![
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

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
