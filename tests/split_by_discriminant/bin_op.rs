use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{BinOp, parse_quote};

#[test]
fn extract_few_binops() {
    let mut ops: Vec<BinOp> = vec![parse_quote! { + }, parse_quote! { -= }, parse_quote! { && }];

    let add_disc = binop_add_discriminant();
    let sub_assign_disc = binop_sub_assign_discriminant();
    let mut ext = make_biosyn_extractor(&mut ops, &[add_disc, sub_assign_disc]);

    let adds: Vec<&mut syn::token::Plus> = ext.extract(add_disc).expect("should find Add group");
    assert_eq!(adds.len(), 1);

    let sub_assigns: Vec<&mut syn::token::MinusEq> = ext
        .extract(sub_assign_disc)
        .expect("should find SubAssign group");
    assert_eq!(sub_assigns.len(), 1);
}

#[test]
fn all_binop_variants_in_one_split() {
    // construct one example of each operator
    let mut ops: Vec<BinOp> = vec![
        parse_quote! { + },
        parse_quote! { - },
        parse_quote! { * },
        parse_quote! { / },
        parse_quote! { % },
        parse_quote! { && },
        parse_quote! { || },
        parse_quote! { ^ },
        parse_quote! { & },
        parse_quote! { | },
        parse_quote! { << },
        parse_quote! { >> },
        parse_quote! { == },
        parse_quote! { < },
        parse_quote! { <= },
        parse_quote! { != },
        parse_quote! { >= },
        parse_quote! { > },
        parse_quote! { += },
        parse_quote! { -= },
        parse_quote! { *= },
        parse_quote! { /= },
        parse_quote! { %= },
        parse_quote! { ^= },
        parse_quote! { &= },
        parse_quote! { |= },
        parse_quote! { <<= },
        parse_quote! { >>= },
    ];

    let discs: Vec<std::mem::Discriminant<BinOp>> =
        ops.iter().map(|op| std::mem::discriminant(op)).collect();
    let split = split_by_discriminant(&mut ops, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(
        ext.extract::<syn::token::Plus>(binop_add_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Minus>(binop_sub_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Star>(binop_mul_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Slash>(binop_div_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Percent>(binop_rem_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::AndAnd>(binop_and_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::OrOr>(binop_or_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Caret>(binop_bitxor_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::And>(binop_bitand_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Or>(binop_bitor_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Shl>(binop_shl_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Shr>(binop_shr_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::EqEq>(binop_eq_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Lt>(binop_lt_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Le>(binop_le_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Ne>(binop_ne_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Ge>(binop_ge_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::Gt>(binop_gt_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::PlusEq>(binop_add_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::MinusEq>(binop_sub_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::StarEq>(binop_mul_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::SlashEq>(binop_div_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::PercentEq>(binop_rem_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::CaretEq>(binop_bitxor_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::AndEq>(binop_bitand_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::OrEq>(binop_bitor_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::ShlEq>(binop_shl_assign_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::token::ShrEq>(binop_shr_assign_discriminant())
            .is_some()
    );
}
