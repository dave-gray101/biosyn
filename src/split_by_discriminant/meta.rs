use split_by_discriminant::ExtractFrom;
use syn::{Meta, MetaList, MetaNameValue, Path};

use super::BiosynExtractor;

impl_extract_from!(Meta, Path, Path);
impl_extract_from!(Meta, List, MetaList);
impl_extract_from!(Meta, NameValue, MetaNameValue);
