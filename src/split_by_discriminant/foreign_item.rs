use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{ForeignItem, ForeignItemFn, ForeignItemMacro, ForeignItemStatic, ForeignItemType};

use super::BiosynExtractor;

impl_extract_from!(ForeignItem, Fn, ForeignItemFn);
impl_extract_from!(ForeignItem, Static, ForeignItemStatic);
impl_extract_from!(ForeignItem, Type, ForeignItemType);
impl_extract_from!(ForeignItem, Macro, ForeignItemMacro);
impl_extract_from!(ForeignItem, Verbatim, TokenStream);
