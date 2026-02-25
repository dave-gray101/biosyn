use split_by_discriminant::ExtractFrom;
use syn::{Token, TraitBoundModifier};

use super::BiosynExtractor;

// only the `Maybe` variant has a payload that we might want to extract
impl_extract_from!(TraitBoundModifier, Maybe, Token![?]);
