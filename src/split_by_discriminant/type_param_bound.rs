use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{Lifetime, PreciseCapture, TraitBound, TypeParamBound};

use super::BiosynExtractor;

impl_extract_from!(TypeParamBound, Trait, TraitBound);
impl_extract_from!(TypeParamBound, Lifetime, Lifetime);
impl_extract_from!(TypeParamBound, PreciseCapture, PreciseCapture);
impl_extract_from!(TypeParamBound, Verbatim, TokenStream);
