use split_by_discriminant::ExtractFrom;
use syn::{StaticMutability, token};

use super::BiosynExtractor;

// only the `Mut` variant carries useful data; `None` is a unit variant and
// doesn't expose anything we could return.
impl_extract_from!(StaticMutability, Mut, token::Mut);
