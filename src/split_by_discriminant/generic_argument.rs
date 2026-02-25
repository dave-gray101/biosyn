use split_by_discriminant::ExtractFrom;
use syn::{AssocConst, AssocType, Constraint, Expr, GenericArgument, Lifetime, Type};

use super::BiosynExtractor;

impl_extract_from!(GenericArgument, Lifetime, Lifetime);
impl_extract_from!(GenericArgument, Type, Type);
impl_extract_from!(GenericArgument, Const, Expr);
impl_extract_from!(GenericArgument, AssocType, AssocType);
impl_extract_from!(GenericArgument, AssocConst, AssocConst);
impl_extract_from!(GenericArgument, Constraint, Constraint);
