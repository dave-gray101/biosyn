use split_by_discriminant::ExtractFrom;
use syn::{AttrStyle, token};

use super::BiosynExtractor;

// only the variant that carries a payload needs an extractor; `Outer` is a
// unit variant and therefore provides no useful data to return.
impl_extract_from!(AttrStyle, Inner, token::Not);
