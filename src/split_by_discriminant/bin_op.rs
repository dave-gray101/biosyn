use split_by_discriminant::ExtractFrom;
use syn::BinOp;
use syn::token::*;

use super::BiosynExtractor;

// arithmetic
impl_extract_from!(BinOp, Add, Plus);
impl_extract_from!(BinOp, Sub, Minus);
impl_extract_from!(BinOp, Mul, Star);
impl_extract_from!(BinOp, Div, Slash);
impl_extract_from!(BinOp, Rem, Percent);

// logical
impl_extract_from!(BinOp, And, AndAnd);
impl_extract_from!(BinOp, Or, OrOr);

// bitwise
impl_extract_from!(BinOp, BitXor, Caret);
impl_extract_from!(BinOp, BitAnd, And);
impl_extract_from!(BinOp, BitOr, Or);

// shifts
impl_extract_from!(BinOp, Shl, Shl);
impl_extract_from!(BinOp, Shr, Shr);

// comparisons
impl_extract_from!(BinOp, Eq, EqEq);
impl_extract_from!(BinOp, Lt, Lt);
impl_extract_from!(BinOp, Le, Le);
impl_extract_from!(BinOp, Ne, Ne);
impl_extract_from!(BinOp, Ge, Ge);
impl_extract_from!(BinOp, Gt, Gt);

// assignment operators
impl_extract_from!(BinOp, AddAssign, PlusEq);
impl_extract_from!(BinOp, SubAssign, MinusEq);
impl_extract_from!(BinOp, MulAssign, StarEq);
impl_extract_from!(BinOp, DivAssign, SlashEq);
impl_extract_from!(BinOp, RemAssign, PercentEq);
impl_extract_from!(BinOp, BitXorAssign, CaretEq);
impl_extract_from!(BinOp, BitAndAssign, AndEq);
impl_extract_from!(BinOp, BitOrAssign, OrEq);
impl_extract_from!(BinOp, ShlAssign, ShlEq);
impl_extract_from!(BinOp, ShrAssign, ShrEq);
