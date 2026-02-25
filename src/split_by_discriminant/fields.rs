use split_by_discriminant::ExtractFrom;
use syn::{Fields, FieldsNamed, FieldsUnnamed};

use super::BiosynExtractor;

impl_extract_from!(Fields, Named, FieldsNamed);
impl_extract_from!(Fields, Unnamed, FieldsUnnamed);

// note: `Fields::Unit` has no payload, extraction isn't particularly useful so
// we omit an `ExtractFrom` impl for it.  callers can still discriminate by
// value if needed.
