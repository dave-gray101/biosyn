use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Stmt, parse_quote};

#[test]
fn extract_stmt_local() {
    let mut stmts: Vec<Stmt> = vec![
        parse_quote! { let a = 1; },
        parse_quote! { let b = 2; },
        parse_quote! { 42; },
    ];
    let disc = stmt_local_discriminant();
    let mut ext = make_biosyn_extractor(&mut stmts, &[disc]);
    let locals: Vec<&mut syn::Local> = ext.extract(disc).expect("should find Local group");
    assert_eq!(locals.len(), 2);
}

#[test]
fn extract_stmt_item() {
    let mut stmts: Vec<Stmt> = vec![
        parse_quote! { struct S; },
        parse_quote! { enum E {} },
        parse_quote! { 1 + 1; },
    ];
    let disc = stmt_item_discriminant();
    let mut ext = make_biosyn_extractor(&mut stmts, &[disc]);
    let items: Vec<&mut syn::Item> = ext.extract(disc).expect("should find Item group");
    assert_eq!(items.len(), 2);
}

#[test]
fn extract_stmt_expr_and_semi() {
    let mut stmts: Vec<Stmt> = vec![
        parse_quote! { 1 + 2; },
        parse_quote! { 3 + 4; },
        parse_quote! { let x = 0; },
    ];

    let expr_disc = stmt_expr_discriminant();
    let semi_disc = stmt_semi_discriminant();
    let discs = [expr_disc, semi_disc];

    let split = split_by_discriminant(&mut stmts, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    let exprs: Vec<&mut syn::Expr> = ext.extract(expr_disc).expect("expr group");
    // `stmt_expr_discriminant()` and `stmt_semi_discriminant()` are deliberately
    // identical (see `stmt_expr_semi_discriminants_equal` in
    // `tests/discriminant/stmt.rs`), so both statements end up in the same bucket
    // when splitting.  We therefore expect two expressions rather than one.
    assert_eq!(exprs.len(), 2);

    let semis: Vec<&mut syn::Expr> = ext.extract(semi_disc).expect("semi group");
    assert_eq!(semis.len(), 2);
}

#[test]
fn extract_stmt_macro() {
    let mut stmts: Vec<Stmt> = vec![
        parse_quote! { foo!(); },
        parse_quote! { bar!(); },
        parse_quote! { 0; },
    ];

    let disc = stmt_macro_discriminant();
    let mut ext = make_biosyn_extractor(&mut stmts, &[disc]);
    let macros: Vec<&mut syn::StmtMacro> = ext.extract(disc).expect("should find StmtMacro group");
    assert_eq!(macros.len(), 2);
}

#[test]
fn all_stmt_variants_in_one_split() {
    let mut stmts: Vec<Stmt> = vec![
        parse_quote! { let a = 1; },
        parse_quote! { struct S; },
        parse_quote! { 5 + 6; },
        parse_quote! { 7 + 8; },
        parse_quote! { foo!(); },
    ];

    let discs = [
        stmt_local_discriminant(),
        stmt_item_discriminant(),
        stmt_expr_discriminant(),
        stmt_semi_discriminant(),
        stmt_macro_discriminant(),
    ];

    let split = split_by_discriminant(&mut stmts, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(
        ext.extract::<syn::Local>(stmt_local_discriminant())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ext.extract::<syn::Item>(stmt_item_discriminant())
            .unwrap()
            .len(),
        1
    );
    // expr and semi share the same discriminant, so both of the expression
    // statements should be visible through either key.
    assert_eq!(
        ext.extract::<syn::Expr>(stmt_expr_discriminant())
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        ext.extract::<syn::Expr>(stmt_semi_discriminant())
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        ext.extract::<syn::StmtMacro>(stmt_macro_discriminant())
            .unwrap()
            .len(),
        1
    );
}
