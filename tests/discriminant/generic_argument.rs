use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{GenericArgument, parse_quote};

#[test]
fn generic_argument_discriminants_match_manual_parse() {
    let arg_lt: GenericArgument = parse_quote! { 'a };
    assert_eq!(
        generic_argument_lifetime_discriminant(),
        mem_discriminant(&arg_lt)
    );

    let arg_ty: GenericArgument = parse_quote! { u8 };
    assert_eq!(
        generic_argument_type_discriminant(),
        mem_discriminant(&arg_ty)
    );

    let arg_ct: GenericArgument = parse_quote! { 3 };
    assert_eq!(
        generic_argument_const_discriminant(),
        mem_discriminant(&arg_ct)
    );

    let arg_assoty: GenericArgument = parse_quote! { Item = u8 };
    assert_eq!(
        generic_argument_assoc_type_discriminant(),
        mem_discriminant(&arg_assoty)
    );

    let arg_assocconst: GenericArgument = parse_quote! { PANIC = false };
    assert_eq!(
        generic_argument_assoc_const_discriminant(),
        mem_discriminant(&arg_assocconst)
    );

    let arg_constraint: GenericArgument = parse_quote! { Item: Display };
    assert_eq!(
        generic_argument_constraint_discriminant(),
        mem_discriminant(&arg_constraint)
    );
}

#[test]
fn generic_argument_discriminants_are_unique() {
    let variants = vec![
        generic_argument_lifetime_discriminant(),
        generic_argument_type_discriminant(),
        generic_argument_const_discriminant(),
        generic_argument_assoc_type_discriminant(),
        generic_argument_assoc_const_discriminant(),
        generic_argument_constraint_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}
