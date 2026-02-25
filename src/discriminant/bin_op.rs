use std::mem::{Discriminant, discriminant};
use syn::{BinOp, parse_quote};

// === syn::BinOp variants ===

/// Returns the discriminant for [`syn::BinOp::Add`] (`+`).
pub fn binop_add_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { + })
}

/// Returns the discriminant for [`syn::BinOp::Sub`] (`-`).
pub fn binop_sub_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { - })
}

/// Returns the discriminant for [`syn::BinOp::Mul`] (`*`).
pub fn binop_mul_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { * })
}

/// Returns the discriminant for [`syn::BinOp::Div`] (`/`).
pub fn binop_div_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { / })
}

/// Returns the discriminant for [`syn::BinOp::Rem`] (`%`).
pub fn binop_rem_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { % })
}

/// Returns the discriminant for [`syn::BinOp::And`] (`&&`).
pub fn binop_and_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { && })
}

/// Returns the discriminant for [`syn::BinOp::Or`] (`||`).
pub fn binop_or_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { || })
}

/// Returns the discriminant for [`syn::BinOp::BitXor`] (`^`).
pub fn binop_bitxor_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { ^ })
}

/// Returns the discriminant for [`syn::BinOp::BitAnd`] (`&`).
pub fn binop_bitand_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { & })
}

/// Returns the discriminant for [`syn::BinOp::BitOr`] (`|`).
pub fn binop_bitor_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { | })
}

/// Returns the discriminant for [`syn::BinOp::Shl`] (`<<`).
pub fn binop_shl_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { << })
}

/// Returns the discriminant for [`syn::BinOp::Shr`] (`>>`).
pub fn binop_shr_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { >> })
}

/// Returns the discriminant for [`syn::BinOp::Eq`] (`==`).
pub fn binop_eq_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { == })
}

/// Returns the discriminant for [`syn::BinOp::Lt`] (`<`).
pub fn binop_lt_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { < })
}

/// Returns the discriminant for [`syn::BinOp::Le`] (`<=`).
pub fn binop_le_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { <= })
}

/// Returns the discriminant for [`syn::BinOp::Ne`] (`!=`).
pub fn binop_ne_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { != })
}

/// Returns the discriminant for [`syn::BinOp::Ge`] (`>=`).
pub fn binop_ge_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { >= })
}

/// Returns the discriminant for [`syn::BinOp::Gt`] (`>`).
pub fn binop_gt_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { > })
}

/// Returns the discriminant for [`syn::BinOp::AddAssign`] (`+=`).
pub fn binop_add_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { += })
}

/// Returns the discriminant for [`syn::BinOp::SubAssign`] (`-=`).
pub fn binop_sub_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { -= })
}

/// Returns the discriminant for [`syn::BinOp::MulAssign`] (`*=`).
pub fn binop_mul_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { *= })
}

/// Returns the discriminant for [`syn::BinOp::DivAssign`] (`/=`).
pub fn binop_div_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { /= })
}

/// Returns the discriminant for [`syn::BinOp::RemAssign`] (`%=`).
pub fn binop_rem_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { %= })
}

/// Returns the discriminant for [`syn::BinOp::BitXorAssign`] (`^=`).
pub fn binop_bitxor_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { ^= })
}

/// Returns the discriminant for [`syn::BinOp::BitAndAssign`] (`&=`).
pub fn binop_bitand_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { &= })
}

/// Returns the discriminant for [`syn::BinOp::BitOrAssign`] (`|=`).
pub fn binop_bitor_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { |= })
}

/// Returns the discriminant for [`syn::BinOp::ShlAssign`] (`<<=`).
pub fn binop_shl_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { <<= })
}

/// Returns the discriminant for [`syn::BinOp::ShrAssign`] (`>>=`).
pub fn binop_shr_assign_discriminant() -> Discriminant<BinOp> {
    discriminant(&parse_quote! { >>= })
}

// === end syn::BinOp variants ===
