use split_by_discriminant::ExtractFrom;
use syn::{Data, DataEnum, DataStruct, DataUnion};

use super::BiosynExtractor;

impl_extract_from!(Data, Struct, DataStruct);
impl_extract_from!(Data, Enum, DataEnum);
impl_extract_from!(Data, Union, DataUnion);
