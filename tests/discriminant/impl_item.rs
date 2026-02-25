use biosyn::discriminant::*;
use proc_macro2::TokenStream;
use std::mem::discriminant as mem_discriminant;
use syn::ImplItem;
use syn::parse_quote;

#[test]
fn impl_item_discriminants_match_manual_parse() {
    assert_eq!(
        impl_item_const_discriminant(),
        mem_discriminant(&parse_quote! { const __: () = (); })
    );
    assert_eq!(
        impl_item_fn_discriminant(),
        mem_discriminant(&parse_quote! { fn __() {} })
    );
    assert_eq!(
        impl_item_type_discriminant(),
        mem_discriminant(&parse_quote! { type __ = (); })
    );
    assert_eq!(
        impl_item_macro_discriminant(),
        mem_discriminant(&parse_quote! { foo!(); })
    );
    assert_eq!(
        impl_item_verbatim_discriminant(),
        mem_discriminant(&{
            let ts: TokenStream = parse_quote! { unparseable };
            ImplItem::Verbatim(ts)
        })
    );
}

#[test]
fn impl_item_discriminants_are_unique() {
    let variants = vec![
        impl_item_const_discriminant(),
        impl_item_fn_discriminant(),
        impl_item_type_discriminant(),
        impl_item_macro_discriminant(),
        impl_item_verbatim_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "impl_item discriminants at indices {} and {} should differ",
                i, j
            );
        }
    }
}
