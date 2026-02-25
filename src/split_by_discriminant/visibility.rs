use split_by_discriminant::ExtractFrom;
use syn::{Visibility, token::Pub};

use super::BiosynExtractor;

// only the variants that carry payloads get extractor implementations; the
// `Inherited` variant holds no data.
impl_extract_from!(Visibility, Public, Pub);
impl_extract_from!(Visibility, Restricted, syn::VisRestricted);
