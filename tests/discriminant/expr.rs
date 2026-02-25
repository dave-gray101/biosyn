use biosyn::discriminant::*;
use proc_macro2::TokenStream;
use std::mem::discriminant as mem_discriminant;
use syn::Expr;
use syn::parse_quote;

#[test]
fn expr_discriminants_match_manual_parse() {
    assert_eq!(
        expr_array_discriminant(),
        mem_discriminant(&parse_quote! { [1,2] })
    );
    assert_eq!(
        expr_assign_discriminant(),
        mem_discriminant(&parse_quote! { a = b })
    );
    assert_eq!(
        expr_async_discriminant(),
        mem_discriminant(&parse_quote! { async { 0 } })
    );
    assert_eq!(
        expr_await_discriminant(),
        mem_discriminant(&parse_quote! { fut.await })
    );
    assert_eq!(
        expr_binary_discriminant(),
        mem_discriminant(&parse_quote! { 1 + 2 })
    );
    assert_eq!(
        expr_block_discriminant(),
        mem_discriminant(&parse_quote! { { 1 } })
    );
    assert_eq!(
        expr_break_discriminant(),
        mem_discriminant(&parse_quote! { break })
    );
    assert_eq!(
        expr_call_discriminant(),
        mem_discriminant(&parse_quote! { foo() })
    );
    assert_eq!(
        expr_cast_discriminant(),
        mem_discriminant(&parse_quote! { x as u8 })
    );
    assert_eq!(
        expr_closure_discriminant(),
        mem_discriminant(&parse_quote! { |x| x })
    );
    assert_eq!(
        expr_const_discriminant(),
        mem_discriminant(&parse_quote! { const { 3 } })
    );
    assert_eq!(
        expr_continue_discriminant(),
        mem_discriminant(&parse_quote! { continue })
    );
    assert_eq!(
        expr_field_discriminant(),
        mem_discriminant(&parse_quote! { foo.bar })
    );
    assert_eq!(
        expr_for_loop_discriminant(),
        mem_discriminant(&parse_quote! { for x in y {} })
    );
    assert_eq!(
        expr_group_discriminant(),
        mem_discriminant(&{
            let grp = syn::Expr::Group(syn::ExprGroup {
                attrs: Vec::new(),
                group_token: Default::default(),
                expr: Box::new(parse_quote! { 1 }),
            });
            grp
        })
    );
    assert_eq!(
        expr_if_discriminant(),
        mem_discriminant(&parse_quote! { if true { } else { } })
    );
    assert_eq!(
        expr_index_discriminant(),
        mem_discriminant(&parse_quote! { arr[0] })
    );
    assert_eq!(
        expr_infer_discriminant(),
        mem_discriminant(&parse_quote! { _ })
    );
    assert_eq!(
        expr_let_discriminant(),
        mem_discriminant(&parse_quote! { let x = 1 })
    );
    assert_eq!(
        expr_lit_discriminant(),
        mem_discriminant(&parse_quote! { 42 })
    );
    assert_eq!(
        expr_loop_discriminant(),
        mem_discriminant(&parse_quote! { loop { break } })
    );
    assert_eq!(
        expr_macro_discriminant(),
        mem_discriminant(&parse_quote! { foo!() })
    );
    assert_eq!(
        expr_match_discriminant(),
        mem_discriminant(&parse_quote! { match x { _ => 0 } })
    );
    assert_eq!(
        expr_method_call_discriminant(),
        mem_discriminant(&parse_quote! { x.foo() })
    );
    assert_eq!(
        expr_paren_discriminant(),
        mem_discriminant(&parse_quote! { (x) })
    );
    assert_eq!(
        expr_path_discriminant(),
        mem_discriminant(&parse_quote! { std::mem::drop })
    );
    assert_eq!(
        expr_range_discriminant(),
        mem_discriminant(&parse_quote! { 0..1 })
    );
    assert_eq!(
        expr_raw_addr_discriminant(),
        mem_discriminant(&parse_quote! { &raw const 0 })
    );
    assert_eq!(
        expr_reference_discriminant(),
        mem_discriminant(&parse_quote! { &x })
    );
    assert_eq!(
        expr_repeat_discriminant(),
        mem_discriminant(&parse_quote! { [0;3] })
    );
    assert_eq!(
        expr_return_discriminant(),
        mem_discriminant(&parse_quote! { return 5 })
    );
    assert_eq!(
        expr_struct_discriminant(),
        mem_discriminant(&parse_quote! { S { f: 1 } })
    );
    assert_eq!(
        expr_try_discriminant(),
        mem_discriminant(&parse_quote! { foo? })
    );
    assert_eq!(
        expr_try_block_discriminant(),
        mem_discriminant(&parse_quote! { try { Ok(()) } })
    );
    assert_eq!(
        expr_tuple_discriminant(),
        mem_discriminant(&parse_quote! { (1,2) })
    );
    assert_eq!(
        expr_unary_discriminant(),
        mem_discriminant(&parse_quote! { !x })
    );
    assert_eq!(
        expr_unsafe_discriminant(),
        mem_discriminant(&parse_quote! { unsafe { 1 } })
    );
    assert_eq!(
        expr_while_discriminant(),
        mem_discriminant(&parse_quote! { while false {} })
    );
    assert_eq!(
        expr_yield_discriminant(),
        mem_discriminant(&parse_quote! { yield 1 })
    );
    assert_eq!(
        expr_verbatim_discriminant(),
        mem_discriminant(&{
            let ts: TokenStream = parse_quote! { abc };
            Expr::Verbatim(ts)
        })
    );
}

#[test]
fn expr_discriminants_are_unique() {
    let variants = vec![
        expr_array_discriminant(),
        expr_assign_discriminant(),
        expr_async_discriminant(),
        expr_await_discriminant(),
        expr_binary_discriminant(),
        expr_block_discriminant(),
        expr_break_discriminant(),
        expr_call_discriminant(),
        expr_cast_discriminant(),
        expr_closure_discriminant(),
        expr_const_discriminant(),
        expr_continue_discriminant(),
        expr_field_discriminant(),
        expr_for_loop_discriminant(),
        expr_group_discriminant(),
        expr_if_discriminant(),
        expr_index_discriminant(),
        expr_infer_discriminant(),
        expr_let_discriminant(),
        expr_lit_discriminant(),
        expr_loop_discriminant(),
        expr_macro_discriminant(),
        expr_match_discriminant(),
        expr_method_call_discriminant(),
        expr_paren_discriminant(),
        expr_path_discriminant(),
        expr_range_discriminant(),
        expr_raw_addr_discriminant(),
        expr_reference_discriminant(),
        expr_repeat_discriminant(),
        expr_return_discriminant(),
        expr_struct_discriminant(),
        expr_try_discriminant(),
        expr_try_block_discriminant(),
        expr_tuple_discriminant(),
        expr_unary_discriminant(),
        expr_unsafe_discriminant(),
        expr_verbatim_discriminant(),
        expr_while_discriminant(),
        expr_yield_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
