use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{ImplItem, ImplItemConst, ImplItemFn, ImplItemMacro, ImplItemType};

use super::BiosynExtractor;

impl_extract_from!(ImplItem, Const, ImplItemConst);
impl_extract_from!(ImplItem, Fn, ImplItemFn);
impl_extract_from!(ImplItem, Type, ImplItemType);
impl_extract_from!(ImplItem, Macro, ImplItemMacro);
impl_extract_from!(ImplItem, Verbatim, TokenStream);
