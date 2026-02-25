use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{
    Item, ItemConst, ItemEnum, ItemExternCrate, ItemFn, ItemForeignMod, ItemImpl, ItemMacro,
    ItemMod, ItemStatic, ItemStruct, ItemTrait, ItemTraitAlias, ItemType, ItemUnion, ItemUse,
};

use super::BiosynExtractor;

impl_extract_from!(Item, Const, ItemConst);
impl_extract_from!(Item, Enum, ItemEnum);
impl_extract_from!(Item, ExternCrate, ItemExternCrate);
impl_extract_from!(Item, Fn, ItemFn);
impl_extract_from!(Item, ForeignMod, ItemForeignMod);
impl_extract_from!(Item, Impl, ItemImpl);
impl_extract_from!(Item, Macro, ItemMacro);
impl_extract_from!(Item, Mod, ItemMod);
impl_extract_from!(Item, Static, ItemStatic);
impl_extract_from!(Item, Struct, ItemStruct);
impl_extract_from!(Item, Trait, ItemTrait);
impl_extract_from!(Item, TraitAlias, ItemTraitAlias);
impl_extract_from!(Item, Type, ItemType);
impl_extract_from!(Item, Union, ItemUnion);
impl_extract_from!(Item, Use, ItemUse);
impl_extract_from!(Item, Verbatim, TokenStream);
