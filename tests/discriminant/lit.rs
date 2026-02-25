use biosyn::discriminant::*;
use proc_macro2::Literal;
use std::mem::discriminant as mem_discriminant;
use syn::{Lit, parse_quote};

#[test]
fn lit_discriminants_match_manual_parse() {
    assert_eq!(
        lit_str_discriminant(),
        mem_discriminant(&parse_quote! { "foo" })
    );
    assert_eq!(
        lit_bytestr_discriminant(),
        mem_discriminant(&parse_quote! { b"foo" })
    );
    assert_eq!(
        lit_cstr_discriminant(),
        mem_discriminant(&parse_quote! { c"foo" })
    );
    assert_eq!(
        lit_byte_discriminant(),
        mem_discriminant(&parse_quote! { b'a' })
    );
    assert_eq!(
        lit_char_discriminant(),
        mem_discriminant(&parse_quote! { 'a' })
    );
    assert_eq!(
        lit_int_discriminant(),
        mem_discriminant(&parse_quote! { 1 })
    );
    assert_eq!(
        lit_float_discriminant(),
        mem_discriminant(&parse_quote! { 1.0 })
    );
    assert_eq!(
        lit_bool_discriminant(),
        mem_discriminant(&parse_quote! { true })
    );

    let ts: Literal = Literal::string("abc");
    assert_eq!(
        lit_verbatim_discriminant(),
        mem_discriminant(&Lit::Verbatim(ts))
    );
}

#[test]
fn lit_discriminants_are_unique() {
    let variants = vec![
        lit_str_discriminant(),
        lit_bytestr_discriminant(),
        lit_cstr_discriminant(),
        lit_byte_discriminant(),
        lit_char_discriminant(),
        lit_int_discriminant(),
        lit_float_discriminant(),
        lit_bool_discriminant(),
        lit_verbatim_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "variants {} and {} should differ",
                i, j
            );
        }
    }
}
