use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{TraitItem, TraitItemConst, TraitItemFn, TraitItemMacro, TraitItemType};

use super::BiosynExtractor;

impl_extract_from!(TraitItem, Const, TraitItemConst);
impl_extract_from!(TraitItem, Fn, TraitItemFn);
impl_extract_from!(TraitItem, Type, TraitItemType);
impl_extract_from!(TraitItem, Macro, TraitItemMacro);
impl_extract_from!(TraitItem, Verbatim, TokenStream);
