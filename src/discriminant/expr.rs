use proc_macro2::TokenStream;
use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::Expr variants ===

/// Returns the discriminant for [`syn::Expr::Array`] (e.g. `[1, 2, 3]`).
pub fn expr_array_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { [1, 2, 3] })
}

/// Returns the discriminant for [`syn::Expr::Assign`] (e.g. `a = b`).
pub fn expr_assign_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { a = b })
}

/// Returns the discriminant for [`syn::Expr::Async`] (e.g. `async { }`).
pub fn expr_async_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { async { 0 } })
}

/// Returns the discriminant for [`syn::Expr::Await`] (e.g. `fut.await`).
pub fn expr_await_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { fut.await })
}

/// Returns the discriminant for [`syn::Expr::Binary`] (e.g. `1 + 2`).
pub fn expr_binary_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { 1 + 2 })
}

/// Returns the discriminant for [`syn::Expr::Block`] (a block expression `{ ... }`).
pub fn expr_block_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { { let x = 0; x } })
}

/// Returns the discriminant for [`syn::Expr::Break`] (e.g. `break`).
pub fn expr_break_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { break })
}

/// Returns the discriminant for [`syn::Expr::Call`] (e.g. `foo(1, 2)`).
pub fn expr_call_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { foo(1, 2) })
}

/// Returns the discriminant for [`syn::Expr::Cast`] (e.g. `x as u8`).
pub fn expr_cast_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { x as u8 })
}

/// Returns the discriminant for [`syn::Expr::Closure`] (e.g. `|a| a`).
pub fn expr_closure_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { |a| a })
}

/// Returns the discriminant for [`syn::Expr::Const`] (e.g. `const { 3 }`).
pub fn expr_const_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { const { 3 } })
}

/// Returns the discriminant for [`syn::Expr::Continue`].
pub fn expr_continue_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { continue })
}

/// Returns the discriminant for [`syn::Expr::Field`] (e.g. `foo.bar`).
pub fn expr_field_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { foo.bar })
}

/// Returns the discriminant for [`syn::Expr::ForLoop`] (e.g. `for x in y { }`).
pub fn expr_for_loop_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { for x in y { } })
}

/// Returns the discriminant for [`syn::Expr::Group`].
///
/// `Expr::Group` is not produced by normal parsing; this helper constructs it manually.
pub fn expr_group_discriminant() -> Discriminant<syn::Expr> {
    let grp = syn::Expr::Group(syn::ExprGroup {
        attrs: Vec::new(),
        group_token: Default::default(),
        expr: Box::new(parse_quote! { 1 }),
    });
    discriminant(&grp)
}

/// Returns the discriminant for [`syn::Expr::If`] (e.g. `if true { 1 } else { 2 }`).
pub fn expr_if_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { if true { 1 } else { 2 } })
}

/// Returns the discriminant for [`syn::Expr::Index`] (e.g. `arr[0]`).
pub fn expr_index_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { arr[0] })
}

/// Returns the discriminant for [`syn::Expr::Infer`] (`_`).
pub fn expr_infer_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { _ })
}

/// Returns the discriminant for [`syn::Expr::Let`] (e.g. `let x = 1`).
pub fn expr_let_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { let x = 1 })
}

/// Returns the discriminant for [`syn::Expr::Lit`] (e.g. `42`).
pub fn expr_lit_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { 42 })
}

/// Returns the discriminant for [`syn::Expr::Loop`] (e.g. `loop { break }`).
pub fn expr_loop_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { loop { break } })
}

/// Returns the discriminant for [`syn::Expr::Macro`] (e.g. `foo!()`).
pub fn expr_macro_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { foo!() })
}

/// Returns the discriminant for [`syn::Expr::Match`] (e.g. `match x { _ => () }`).
pub fn expr_match_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { match x { _ => () } })
}

/// Returns the discriminant for [`syn::Expr::MethodCall`] (e.g. `x.foo()`).
pub fn expr_method_call_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { x.foo() })
}

/// Returns the discriminant for [`syn::Expr::Paren`] (e.g. `(x)`).
pub fn expr_paren_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { (x) })
}

/// Returns the discriminant for [`syn::Expr::Path`] (e.g. `std::mem::drop`).
pub fn expr_path_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { std::mem::drop })
}

/// Returns the discriminant for [`syn::Expr::Range`] (e.g. `0..1`).
pub fn expr_range_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { 0..1 })
}

/// Returns the discriminant for [`syn::Expr::RawAddr`] (e.g. `&raw const 0`).
pub fn expr_raw_addr_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { &raw const 0 })
}

/// Returns the discriminant for [`syn::Expr::Reference`] (e.g. `&x`).
pub fn expr_reference_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { &x })
}

/// Returns the discriminant for [`syn::Expr::Repeat`] (e.g. `[0; 3]`).
pub fn expr_repeat_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { [0; 3] })
}

/// Returns the discriminant for [`syn::Expr::Return`] (e.g. `return 5`).
pub fn expr_return_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { return 5 })
}

/// Returns the discriminant for [`syn::Expr::Struct`] (e.g. `S { field: 1 }`).
pub fn expr_struct_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { S { field: 1 } })
}

/// Returns the discriminant for [`syn::Expr::Try`] (e.g. `foo?`).
pub fn expr_try_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { foo? })
}

/// Returns the discriminant for [`syn::Expr::TryBlock`] (e.g. `try { Ok(()) }`).
pub fn expr_try_block_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { try { Ok(()) } })
}

/// Returns the discriminant for [`syn::Expr::Tuple`] (e.g. `(1, 2, 3)`).
pub fn expr_tuple_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { (1, 2, 3) })
}

/// Returns the discriminant for [`syn::Expr::Unary`] (e.g. `!x`).
pub fn expr_unary_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { !x })
}

/// Returns the discriminant for [`syn::Expr::Unsafe`] (e.g. `unsafe { 1 }`).
pub fn expr_unsafe_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { unsafe { 1 } })
}

/// Returns the discriminant for [`syn::Expr::Verbatim`] (tokens that could not be parsed).
pub fn expr_verbatim_discriminant() -> Discriminant<syn::Expr> {
    let ts: TokenStream = parse_quote! { unparseable };
    discriminant(&syn::Expr::Verbatim(ts.clone()))
}

/// Returns the discriminant for [`syn::Expr::While`] (e.g. `while false { }`).
pub fn expr_while_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { while false { } })
}

/// Returns the discriminant for [`syn::Expr::Yield`] (e.g. `yield 1`).
pub fn expr_yield_discriminant() -> Discriminant<syn::Expr> {
    discriminant(&parse_quote! { yield 1 })
}

// === end syn::Expr variants ===
