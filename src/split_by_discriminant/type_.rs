use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{
    Type, TypeArray, TypeBareFn, TypeGroup, TypeImplTrait, TypeInfer, TypeMacro, TypeNever,
    TypeParen, TypePath, TypePtr, TypeReference, TypeSlice, TypeTraitObject, TypeTuple,
};

use super::BiosynExtractor;

impl_extract_from!(Type, Array, TypeArray);

impl_extract_from!(Type, BareFn, TypeBareFn);

impl_extract_from!(Type, Group, TypeGroup);

impl_extract_from!(Type, ImplTrait, TypeImplTrait);

impl_extract_from!(Type, Infer, TypeInfer);

impl_extract_from!(Type, Macro, TypeMacro);

impl_extract_from!(Type, Never, TypeNever);

impl_extract_from!(Type, Paren, TypeParen);

impl_extract_from!(Type, Path, TypePath);

impl_extract_from!(Type, Ptr, TypePtr);

impl_extract_from!(Type, Reference, TypeReference);

impl_extract_from!(Type, Slice, TypeSlice);

impl_extract_from!(Type, TraitObject, TypeTraitObject);

impl_extract_from!(Type, Tuple, TypeTuple);

impl_extract_from!(Type, Verbatim, TokenStream);
