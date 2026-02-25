use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use proc_macro2::TokenStream;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Expr, parse_quote};

#[test]
fn extract_expr_lit_and_binary() {
    let mut exprs: Vec<Expr> = vec![
        parse_quote! { 1 },
        parse_quote! { 2 + 3 },
        parse_quote! { foo() },
    ];

    let lit_disc = expr_lit_discriminant();
    let bin_disc = expr_binary_discriminant();
    let mut ext = make_biosyn_extractor(&mut exprs, &[lit_disc, bin_disc]);

    let lits: Vec<&mut syn::ExprLit> = ext.extract(lit_disc).expect("should find lit");
    assert_eq!(lits.len(), 1);

    let bins: Vec<&mut syn::ExprBinary> = ext.extract(bin_disc).expect("should find binary");
    assert_eq!(bins.len(), 1);
}

#[test]
fn extract_expr_verbatim() {
    let ts: TokenStream = "unparseable #".parse().unwrap();
    let mut exprs: Vec<Expr> = vec![Expr::Verbatim(ts.clone()), parse_quote! { 0 }];

    let disc = std::mem::discriminant(&Expr::Verbatim(ts));
    let split = split_by_discriminant(&mut exprs, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verb: Vec<&mut TokenStream> = ext.extract(disc).expect("should find verbatim");
    assert_eq!(verb.len(), 1);
}

#[test]
fn all_expr_variants_in_one_split() {
    // pick a sample of each variant to ensure extractor supports them all
    let verb_ts: TokenStream = "unparseable".parse().unwrap();

    let mut exprs: Vec<Expr> = vec![
        parse_quote! { [1,2] },
        parse_quote! { a = b },
        parse_quote! { async { } },
        parse_quote! { fut.await },
        parse_quote! { 1 + 2 },
        parse_quote! { { } },
        parse_quote! { break },
        parse_quote! { foo() },
        parse_quote! { x as u8 },
        parse_quote! { |x| x },
        parse_quote! { const { 3 } },
        parse_quote! { continue },
        parse_quote! { foo.bar },
        parse_quote! { for x in y {} },
        // group variant not produced by parser
        Expr::Group(syn::ExprGroup {
            attrs: Vec::new(),
            group_token: Default::default(),
            expr: Box::new(parse_quote! { 1 }),
        }),
        parse_quote! { if true { } else { } },
        parse_quote! { arr[0] },
        parse_quote! { _ },
        parse_quote! { let x = 1 },
        parse_quote! { 42 },
        parse_quote! { loop { break } },
        parse_quote! { foo!() },
        parse_quote! { match x { _ => 0 } },
        parse_quote! { x.foo() },
        parse_quote! { (x) },
        parse_quote! { std::mem::drop },
        parse_quote! { 0..1 },
        parse_quote! { &raw const 0 },
        parse_quote! { &x },
        parse_quote! { [0;3] },
        parse_quote! { return 5 },
        parse_quote! { S { f: 1 } },
        parse_quote! { foo? },
        parse_quote! { try { Ok(()) } },
        parse_quote! { (1,2) },
        parse_quote! { !x },
        parse_quote! { unsafe { 1 } },
        Expr::Verbatim(verb_ts.clone()),
        parse_quote! { while false {} },
        parse_quote! { yield 1 },
    ];

    let discs: Vec<std::mem::Discriminant<Expr>> =
        exprs.iter().map(|e| std::mem::discriminant(e)).collect();

    let split = split_by_discriminant(&mut exprs, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    // make sure we can ask for each concrete variant we inserted
    assert!(
        ext.extract::<syn::ExprArray>(expr_array_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprAssign>(expr_assign_discriminant())
            .is_some()
    );
    // assign_op no longer exists
    assert!(
        ext.extract::<syn::ExprAsync>(expr_async_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprAwait>(expr_await_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprBinary>(expr_binary_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprBlock>(expr_block_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprBreak>(expr_break_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprCall>(expr_call_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprCast>(expr_cast_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprClosure>(expr_closure_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprConst>(expr_const_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprContinue>(expr_continue_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprField>(expr_field_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprForLoop>(expr_for_loop_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprGroup>(expr_group_discriminant())
            .is_some()
    );
    assert!(ext.extract::<syn::ExprIf>(expr_if_discriminant()).is_some());
    assert!(
        ext.extract::<syn::ExprIndex>(expr_index_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprInfer>(expr_infer_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprLet>(expr_let_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprLit>(expr_lit_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprLoop>(expr_loop_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprMacro>(expr_macro_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprMatch>(expr_match_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprMethodCall>(expr_method_call_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprParen>(expr_paren_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprPath>(expr_path_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprRange>(expr_range_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprRawAddr>(expr_raw_addr_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprReference>(expr_reference_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprRepeat>(expr_repeat_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprReturn>(expr_return_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprStruct>(expr_struct_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprTry>(expr_try_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprTryBlock>(expr_try_block_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprTuple>(expr_tuple_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprUnary>(expr_unary_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprUnsafe>(expr_unsafe_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprWhile>(expr_while_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<proc_macro2::TokenStream>(expr_verbatim_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::ExprYield>(expr_yield_discriminant())
            .is_some()
    );
}
