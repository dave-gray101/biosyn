use biosyn::discriminant::*;
use proc_macro2::TokenStream;
use std::mem::discriminant as mem_discriminant;
use syn::{Pat, parse_quote};

#[test]
fn pat_discriminants_match_manual_parse() {
    let p_const: Pat = parse_quote! { const { 1 } };
    assert_eq!(pat_const_discriminant(), mem_discriminant(&p_const));

    let p_ident: Pat = parse_quote! { ref x };
    assert_eq!(pat_ident_discriminant(), mem_discriminant(&p_ident));

    let p_lit: Pat = parse_quote! { 42 };
    assert_eq!(pat_lit_discriminant(), mem_discriminant(&p_lit));

    let p_macro: Pat = parse_quote! { foo!() };
    assert_eq!(pat_macro_discriminant(), mem_discriminant(&p_macro));

    let p_or: Pat = parse_quote! { a | b };
    assert_eq!(pat_or_discriminant(), mem_discriminant(&p_or));

    let p_paren: Pat = parse_quote! { (a) };
    assert_eq!(pat_paren_discriminant(), mem_discriminant(&p_paren));

    let p_path: Pat = parse_quote! { Color::Red };
    assert_eq!(pat_path_discriminant(), mem_discriminant(&p_path));

    let p_range: Pat = parse_quote! { 1..2 };
    assert_eq!(pat_range_discriminant(), mem_discriminant(&p_range));

    let p_ref: Pat = parse_quote! { &x };
    assert_eq!(pat_reference_discriminant(), mem_discriminant(&p_ref));

    let p_rest: Pat = parse_quote! { .. };
    assert_eq!(pat_rest_discriminant(), mem_discriminant(&p_rest));

    let p_slice: Pat = parse_quote! { [a, b, ..] };
    assert_eq!(pat_slice_discriminant(), mem_discriminant(&p_slice));

    let p_struct: Pat = parse_quote! { S { x, .. } };
    assert_eq!(pat_struct_discriminant(), mem_discriminant(&p_struct));

    let p_tuple: Pat = parse_quote! { (a, b) };
    assert_eq!(pat_tuple_discriminant(), mem_discriminant(&p_tuple));

    let p_tuple_struct: Pat = parse_quote! { S(a, b) };
    assert_eq!(
        pat_tuple_struct_discriminant(),
        mem_discriminant(&p_tuple_struct)
    );

    // direct `parse_quote!` of a `Pat` containing a type ascription fails
    // on stable Rust (see `pat_type_discriminant`). parse an argument and
    // pull out the pattern instead.
    let fa: syn::FnArg = parse_quote! { x: u8 };
    let p_type: Pat = if let syn::FnArg::Typed(pt) = fa {
        // rebuild the `Pat` from the `PatType` so we compare the same
        // variant that `pat_type_discriminant` produces.
        pt.into()
    } else {
        unreachable!()
    };
    assert_eq!(pat_type_discriminant(), mem_discriminant(&p_type));

    let ts: TokenStream = parse_quote! { unparseable };
    let p_verb = Pat::Verbatim(ts.clone());
    assert_eq!(pat_verbatim_discriminant(), mem_discriminant(&p_verb));

    let p_wild: Pat = parse_quote! { _ };
    assert_eq!(pat_wild_discriminant(), mem_discriminant(&p_wild));
}

#[test]
fn pat_discriminants_are_unique() {
    let variants = vec![
        pat_const_discriminant(),
        pat_ident_discriminant(),
        pat_lit_discriminant(),
        pat_macro_discriminant(),
        pat_or_discriminant(),
        pat_paren_discriminant(),
        pat_path_discriminant(),
        pat_range_discriminant(),
        pat_reference_discriminant(),
        pat_rest_discriminant(),
        pat_slice_discriminant(),
        pat_struct_discriminant(),
        pat_tuple_discriminant(),
        pat_tuple_struct_discriminant(),
        pat_type_discriminant(),
        pat_verbatim_discriminant(),
        pat_wild_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "pat {} vs {}", i, j);
        }
    }
}
