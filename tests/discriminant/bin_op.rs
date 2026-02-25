use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::parse_quote;

#[test]
fn binop_discriminants_match_manual_parse() {
    assert_eq!(
        binop_add_discriminant(),
        mem_discriminant(&parse_quote! { + })
    );
    assert_eq!(
        binop_sub_discriminant(),
        mem_discriminant(&parse_quote! { - })
    );
    assert_eq!(
        binop_mul_discriminant(),
        mem_discriminant(&parse_quote! { * })
    );
    assert_eq!(
        binop_div_discriminant(),
        mem_discriminant(&parse_quote! { / })
    );
    assert_eq!(
        binop_rem_discriminant(),
        mem_discriminant(&parse_quote! { % })
    );
    assert_eq!(
        binop_and_discriminant(),
        mem_discriminant(&parse_quote! { && })
    );
    assert_eq!(
        binop_or_discriminant(),
        mem_discriminant(&parse_quote! { || })
    );
    assert_eq!(
        binop_bitxor_discriminant(),
        mem_discriminant(&parse_quote! { ^ })
    );
    assert_eq!(
        binop_bitand_discriminant(),
        mem_discriminant(&parse_quote! { & })
    );
    assert_eq!(
        binop_bitor_discriminant(),
        mem_discriminant(&parse_quote! { | })
    );
    assert_eq!(
        binop_shl_discriminant(),
        mem_discriminant(&parse_quote! { << })
    );
    assert_eq!(
        binop_shr_discriminant(),
        mem_discriminant(&parse_quote! { >> })
    );
    assert_eq!(
        binop_eq_discriminant(),
        mem_discriminant(&parse_quote! { == })
    );
    assert_eq!(
        binop_lt_discriminant(),
        mem_discriminant(&parse_quote! { < })
    );
    assert_eq!(
        binop_le_discriminant(),
        mem_discriminant(&parse_quote! { <= })
    );
    assert_eq!(
        binop_ne_discriminant(),
        mem_discriminant(&parse_quote! { != })
    );
    assert_eq!(
        binop_ge_discriminant(),
        mem_discriminant(&parse_quote! { >= })
    );
    assert_eq!(
        binop_gt_discriminant(),
        mem_discriminant(&parse_quote! { > })
    );
    assert_eq!(
        binop_add_assign_discriminant(),
        mem_discriminant(&parse_quote! { += })
    );
    assert_eq!(
        binop_sub_assign_discriminant(),
        mem_discriminant(&parse_quote! { -= })
    );
    assert_eq!(
        binop_mul_assign_discriminant(),
        mem_discriminant(&parse_quote! { *= })
    );
    assert_eq!(
        binop_div_assign_discriminant(),
        mem_discriminant(&parse_quote! { /= })
    );
    assert_eq!(
        binop_rem_assign_discriminant(),
        mem_discriminant(&parse_quote! { %= })
    );
    assert_eq!(
        binop_bitxor_assign_discriminant(),
        mem_discriminant(&parse_quote! { ^= })
    );
    assert_eq!(
        binop_bitand_assign_discriminant(),
        mem_discriminant(&parse_quote! { &= })
    );
    assert_eq!(
        binop_bitor_assign_discriminant(),
        mem_discriminant(&parse_quote! { |= })
    );
    assert_eq!(
        binop_shl_assign_discriminant(),
        mem_discriminant(&parse_quote! { <<= })
    );
    assert_eq!(
        binop_shr_assign_discriminant(),
        mem_discriminant(&parse_quote! { >>= })
    );
}

#[test]
fn binop_discriminants_are_unique() {
    let variants = vec![
        binop_add_discriminant(),
        binop_sub_discriminant(),
        binop_mul_discriminant(),
        binop_div_discriminant(),
        binop_rem_discriminant(),
        binop_and_discriminant(),
        binop_or_discriminant(),
        binop_bitxor_discriminant(),
        binop_bitand_discriminant(),
        binop_bitor_discriminant(),
        binop_shl_discriminant(),
        binop_shr_discriminant(),
        binop_eq_discriminant(),
        binop_lt_discriminant(),
        binop_le_discriminant(),
        binop_ne_discriminant(),
        binop_ge_discriminant(),
        binop_gt_discriminant(),
        binop_add_assign_discriminant(),
        binop_sub_assign_discriminant(),
        binop_mul_assign_discriminant(),
        binop_div_assign_discriminant(),
        binop_rem_assign_discriminant(),
        binop_bitxor_assign_discriminant(),
        binop_bitand_assign_discriminant(),
        binop_bitor_assign_discriminant(),
        binop_shl_assign_discriminant(),
        binop_shr_assign_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(variants[i], variants[j], "{} vs {}", i, j);
        }
    }
}
