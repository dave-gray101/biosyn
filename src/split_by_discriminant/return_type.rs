use split_by_discriminant::ExtractFrom;
use syn::{ReturnType, Type};

use super::BiosynExtractor;

// only the `Type` variant carries a value we can extract; `Default` is a unit
// variant and therefore omitted.
impl ExtractFrom<ReturnType, Type> for BiosynExtractor {
    fn extract_from<'a>(&self, t: &'a mut ReturnType) -> Option<&'a mut Type> {
        if let ReturnType::Type(_, ty) = t {
            Some(ty)
        } else {
            None
        }
    }
}
