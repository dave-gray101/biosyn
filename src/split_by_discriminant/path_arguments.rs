use split_by_discriminant::ExtractFrom;
use syn::{AngleBracketedGenericArguments, ParenthesizedGenericArguments, PathArguments};

use super::BiosynExtractor;

// only the variants that carry payloads get extractor implementations; the
// `None` variant has no data to return.
impl_extract_from!(
    PathArguments,
    AngleBracketed,
    AngleBracketedGenericArguments
);
impl_extract_from!(PathArguments, Parenthesized, ParenthesizedGenericArguments);
