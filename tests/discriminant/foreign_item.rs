use biosyn::discriminant::*;
use proc_macro2::TokenStream;
use std::mem::discriminant as mem_discriminant;
use syn::{ForeignItem, parse_quote};

#[test]
fn foreign_item_discriminants_match_manual_parse() {
    assert_eq!(
        foreign_item_fn_discriminant(),
        mem_discriminant(&parse_quote! { fn __(); })
    );
    assert_eq!(
        foreign_item_static_discriminant(),
        mem_discriminant(&parse_quote! { static __: u8; })
    );
    assert_eq!(
        foreign_item_type_discriminant(),
        mem_discriminant(&parse_quote! { type __; })
    );
    assert_eq!(
        foreign_item_macro_discriminant(),
        mem_discriminant(&parse_quote! { foo!(); })
    );
    assert_eq!(foreign_item_verbatim_discriminant(), {
        let ts: TokenStream = parse_quote! { unparseable };
        mem_discriminant(&ForeignItem::Verbatim(ts))
    });
}

#[test]
fn foreign_item_discriminants_are_unique() {
    let variants = vec![
        foreign_item_fn_discriminant(),
        foreign_item_static_discriminant(),
        foreign_item_type_discriminant(),
        foreign_item_macro_discriminant(),
        foreign_item_verbatim_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
