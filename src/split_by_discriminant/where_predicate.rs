use split_by_discriminant::ExtractFrom;
use syn::{PredicateLifetime, PredicateType, WherePredicate};

use super::BiosynExtractor;

impl_extract_from!(WherePredicate, Type, PredicateType);
impl_extract_from!(WherePredicate, Lifetime, PredicateLifetime);
