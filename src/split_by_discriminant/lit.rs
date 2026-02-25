use proc_macro2::Literal;
use split_by_discriminant::ExtractFrom;
use syn::{Lit, LitBool, LitByte, LitByteStr, LitCStr, LitChar, LitFloat, LitInt, LitStr};

use super::BiosynExtractor;

impl_extract_from!(Lit, Str, LitStr);

impl_extract_from!(Lit, ByteStr, LitByteStr);

impl_extract_from!(Lit, CStr, LitCStr);

impl_extract_from!(Lit, Byte, LitByte);

impl_extract_from!(Lit, Char, LitChar);

impl_extract_from!(Lit, Int, LitInt);

impl_extract_from!(Lit, Float, LitFloat);

impl_extract_from!(Lit, Bool, LitBool);

impl_extract_from!(Lit, Verbatim, Literal);
