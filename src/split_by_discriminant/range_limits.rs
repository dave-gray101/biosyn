use split_by_discriminant::ExtractFrom;
use syn::{RangeLimits, token};

use super::BiosynExtractor;

impl_extract_from!(RangeLimits, HalfOpen, token::DotDot);
impl_extract_from!(RangeLimits, Closed, token::DotDotEq);
