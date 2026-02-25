use split_by_discriminant::ExtractFrom;
use syn::UnOp;
use syn::token::*;

use super::BiosynExtractor;

impl_extract_from!(UnOp, Deref, Star);
impl_extract_from!(UnOp, Not, Not);
impl_extract_from!(UnOp, Neg, Minus);
