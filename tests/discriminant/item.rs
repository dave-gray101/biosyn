use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn item_discriminants_match_manual_parse() {
    assert_eq!(
        item_const_discriminant(),
        mem_discriminant(&parse_quote! { const __: () = (); })
    );
    assert_eq!(
        item_static_discriminant(),
        mem_discriminant(&parse_quote! { static __: () = (); })
    );
    assert_eq!(
        item_enum_discriminant(),
        mem_discriminant(&parse_quote! { enum __ {} })
    );
    assert_eq!(
        item_extern_crate_discriminant(),
        mem_discriminant(&parse_quote! { extern crate foo; })
    );
    assert_eq!(
        item_fn_discriminant(),
        mem_discriminant(&parse_quote! { fn __() {} })
    );
    assert_eq!(
        item_foreign_mod_discriminant(),
        mem_discriminant(&parse_quote! { extern "C" {} })
    );
    assert_eq!(
        item_impl_discriminant(),
        mem_discriminant(&parse_quote! { impl () {} })
    );
    assert_eq!(
        item_macro_discriminant(),
        mem_discriminant(&parse_quote! { macro_rules! __ { () => {} } })
    );
    assert_eq!(
        item_mod_discriminant(),
        mem_discriminant(&parse_quote! { mod __ {} })
    );
    assert_eq!(
        item_struct_discriminant(),
        mem_discriminant(&parse_quote! { struct __; })
    );
    assert_eq!(
        item_trait_discriminant(),
        mem_discriminant(&parse_quote! { trait __ {} })
    );
    assert_eq!(
        item_trait_alias_discriminant(),
        mem_discriminant(&parse_quote! { trait __ = Clone; })
    );
    assert_eq!(
        item_type_discriminant(),
        mem_discriminant(&parse_quote! { type __ = (); })
    );
    assert_eq!(
        item_union_discriminant(),
        mem_discriminant(&parse_quote! { union __ { f: u8 } })
    );
    assert_eq!(
        item_use_discriminant(),
        mem_discriminant(&parse_quote! { use std::mem; })
    );
}

#[test]
fn item_discriminants_are_unique() {
    let variants = vec![
        item_const_discriminant(),
        item_static_discriminant(),
        item_enum_discriminant(),
        item_extern_crate_discriminant(),
        item_fn_discriminant(),
        item_foreign_mod_discriminant(),
        item_impl_discriminant(),
        item_macro_discriminant(),
        item_mod_discriminant(),
        item_struct_discriminant(),
        item_trait_discriminant(),
        item_trait_alias_discriminant(),
        item_type_discriminant(),
        item_union_discriminant(),
        item_use_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "item discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
