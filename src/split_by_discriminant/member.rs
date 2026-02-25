use split_by_discriminant::ExtractFrom;
use syn::{Ident, Index, Member};

use super::BiosynExtractor;

impl ExtractFrom<Member, Ident> for BiosynExtractor {
    fn extract_from<'a>(&self, t: &'a mut Member) -> Option<&'a mut Ident> {
        if let Member::Named(v) = t {
            Some(v)
        } else {
            None
        }
    }
}

impl ExtractFrom<Member, Index> for BiosynExtractor {
    fn extract_from<'a>(&self, t: &'a mut Member) -> Option<&'a mut Index> {
        if let Member::Unnamed(v) = t {
            Some(v)
        } else {
            None
        }
    }
}
