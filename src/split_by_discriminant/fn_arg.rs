use split_by_discriminant::ExtractFrom;
use syn::{FnArg, PatType, Receiver};

use super::BiosynExtractor;

impl_extract_from!(FnArg, Receiver, Receiver);
impl_extract_from!(FnArg, Typed, PatType);
