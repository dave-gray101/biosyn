use split_by_discriminant::ExtractFrom;
use syn::{UseGlob, UseGroup, UseName, UsePath, UseRename, UseTree};

use super::BiosynExtractor;

impl_extract_from!(UseTree, Path, UsePath);
impl_extract_from!(UseTree, Name, UseName);
impl_extract_from!(UseTree, Rename, UseRename);
impl_extract_from!(UseTree, Glob, UseGlob);
impl_extract_from!(UseTree, Group, UseGroup);
