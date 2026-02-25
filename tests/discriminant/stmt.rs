use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::{Expr, Stmt, parse_quote};

#[test]
fn stmt_discriminants_match_manual_parse() {
    // build each statement manually to avoid parsing ambiguities.
    let local_stmt: Stmt = parse_quote! { let _ = 1; };
    assert_eq!(stmt_local_discriminant(), mem_discriminant(&local_stmt));

    let item_stmt: Stmt = parse_quote! { struct S; };
    assert_eq!(stmt_item_discriminant(), mem_discriminant(&item_stmt));

    let expr: Expr = parse_quote! { 1 + 2 };
    assert_eq!(
        stmt_expr_discriminant(),
        mem_discriminant(&Stmt::Expr(expr.clone(), None))
    );

    let expr2: Expr = parse_quote! { 1 + 2 };
    assert_eq!(
        stmt_semi_discriminant(),
        mem_discriminant(&Stmt::Expr(expr2.clone(), Some(Default::default())))
    );

    let mac_stmt: Stmt = parse_quote! { foo!(); };
    assert_eq!(stmt_macro_discriminant(), mem_discriminant(&mac_stmt));
}

#[test]
fn stmt_discriminants_are_unique() {
    let variants = vec![
        stmt_local_discriminant(),
        stmt_item_discriminant(),
        stmt_expr_discriminant(),
        stmt_macro_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}

#[test]
fn stmt_expr_semi_discriminants_equal() {
    assert_eq!(stmt_expr_discriminant(), stmt_semi_discriminant());
}
