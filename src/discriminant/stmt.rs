use std::mem::{Discriminant, discriminant};
use syn::{Stmt, parse_quote};

// === syn::Stmt variants ===

/// A statement containing a local `let` binding.
pub fn stmt_local_discriminant() -> Discriminant<Stmt> {
    discriminant(&parse_quote! { let _x = 0; })
}

/// A statement that is an item definition.
pub fn stmt_item_discriminant() -> Discriminant<Stmt> {
    discriminant(&parse_quote! { struct S; })
}

/// An expression statement without a trailing semicolon.
pub fn stmt_expr_discriminant() -> Discriminant<Stmt> {
    let expr: syn::Expr = parse_quote! { 42 };
    discriminant(&Stmt::Expr(expr, None))
}

/// An expression statement with a trailing semicolon.
pub fn stmt_semi_discriminant() -> Discriminant<Stmt> {
    let expr: syn::Expr = parse_quote! { 42 };
    discriminant(&Stmt::Expr(expr, Some(Default::default())))
}

/// A macro invocation appearing in statement position.
pub fn stmt_macro_discriminant() -> Discriminant<Stmt> {
    discriminant(&parse_quote! { foo!(); })
}

// === end syn::Stmt variants ===
