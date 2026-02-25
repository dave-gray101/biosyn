use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{
    Pat, PatConst, PatIdent, PatLit, PatMacro, PatOr, PatParen, PatPath, PatRange, PatReference,
    PatRest, PatSlice, PatStruct, PatTuple, PatTupleStruct, PatType, PatWild,
};

use super::BiosynExtractor;

impl_extract_from!(Pat, Const, PatConst);
impl_extract_from!(Pat, Ident, PatIdent);
impl_extract_from!(Pat, Lit, PatLit);
impl_extract_from!(Pat, Macro, PatMacro);
impl_extract_from!(Pat, Or, PatOr);
impl_extract_from!(Pat, Paren, PatParen);
impl_extract_from!(Pat, Path, PatPath);
impl_extract_from!(Pat, Range, PatRange);
impl_extract_from!(Pat, Reference, PatReference);
impl_extract_from!(Pat, Rest, PatRest);
impl_extract_from!(Pat, Slice, PatSlice);
impl_extract_from!(Pat, Struct, PatStruct);
impl_extract_from!(Pat, Tuple, PatTuple);
impl_extract_from!(Pat, TupleStruct, PatTupleStruct);
impl_extract_from!(Pat, Type, PatType);
impl_extract_from!(Pat, Verbatim, TokenStream);
impl_extract_from!(Pat, Wild, PatWild);
