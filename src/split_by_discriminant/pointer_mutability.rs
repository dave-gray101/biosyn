use split_by_discriminant::ExtractFrom;
use syn::{PointerMutability, token};

use super::BiosynExtractor;

impl_extract_from!(PointerMutability, Const, token::Const);
impl_extract_from!(PointerMutability, Mut, token::Mut);
