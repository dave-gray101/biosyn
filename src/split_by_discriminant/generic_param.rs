use split_by_discriminant::ExtractFrom;
use syn::{ConstParam, GenericParam, LifetimeParam, TypeParam};

use super::BiosynExtractor;

impl_extract_from!(GenericParam, Lifetime, LifetimeParam);
impl_extract_from!(GenericParam, Type, TypeParam);
impl_extract_from!(GenericParam, Const, ConstParam);
