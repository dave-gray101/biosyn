use split_by_discriminant::ExtractFrom;
use syn::{CapturedParam, Ident, Lifetime};

use super::BiosynExtractor;

impl_extract_from!(CapturedParam, Lifetime, Lifetime);
impl_extract_from!(CapturedParam, Ident, Ident);
