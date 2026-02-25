//! Integration with the [`split_by_discriminant`](https://crates.io/crates/split_by_discriminant)
//! crate for `syn` AST enum types.
//!
//! # Overview
//!
//! The central type is [`BiosynExtractor`], a zero-sized marker struct that
//! implements [`split_by_discriminant::ExtractFrom`] for every variant of
//! every supported `syn` enum.  Because the orphan rule prevents implementing
//! a foreign trait (`ExtractFrom`) on foreign types (`syn::*`) directly,
//! `BiosynExtractor` acts as the local "hook" that the blanket impls hang from.
//!
//! In practice you rarely need to name `BiosynExtractor` yourself — use the
//! [`make_biosyn_extractor`] convenience function instead, which wires
//! everything together for you.
//!
//! # Supported enums
//!
//! * [`syn::AttrStyle`]
//! * [`syn::BinOp`]
//! * [`syn::CapturedParam`]
//! * [`syn::Data`]
//! * [`syn::Expr`]
//! * [`syn::Fields`]
//! * [`syn::FnArg`]
//! * [`syn::ForeignItem`]
//! * [`syn::GenericArgument`]
//! * [`syn::GenericParam`]
//! * [`syn::ImplItem`]
//! * [`syn::Item`]
//! * [`syn::Lit`]
//! * [`syn::MacroDelimiter`]
//! * [`syn::Member`]
//! * [`syn::Meta`]
//! * [`syn::Pat`]
//! * [`syn::PathArguments`]
//! * [`syn::PointerMutability`]
//! * [`syn::RangeLimits`]
//! * [`syn::ReturnType`]
//! * [`syn::StaticMutability`]
//! * [`syn::Stmt`]
//! * [`syn::TraitBoundModifier`]
//! * [`syn::TraitItem`]
//! * [`syn::Type`]
//! * [`syn::TypeParamBound`]
//! * [`syn::UnOp`]
//! * [`syn::UseTree`]
//! * [`syn::Visibility`]
//! * [`syn::WherePredicate`]

use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{
    AttrStyle, BinOp, CapturedParam, Data, Expr, Fields, FnArg, ForeignItem, GenericArgument,
    GenericParam, ImplItem, Item, Lit, MacroDelimiter, Member, Meta, Pat, PathArguments,
    PointerMutability, RangeLimits, ReturnType, StaticMutability, Stmt, TraitBoundModifier,
    TraitItem, Type, TypeParamBound, UnOp, UseTree, Visibility, WherePredicate,
};

/// Generates a [`split_by_discriminant::ExtractFrom`]`<$parent_enum, $tok>` impl for
/// [`BiosynExtractor`], pattern-matching on the given variant.
///
/// # Arguments
/// - `$parent_enum` — the `syn` enum being matched (e.g. `Item`)
/// - `$variant`     — the variant name to match on (e.g. `Fn`)
/// - `$tok`         — the inner type held by that variant (e.g. `ItemFn`)
macro_rules! impl_extract_from {
    ($parent_enum:ident, $variant:ident, $tok:ty) => {
        impl ExtractFrom<$parent_enum, $tok> for BiosynExtractor {
            fn extract_from<'a>(&self, t: &'a mut $parent_enum) -> Option<&'a mut $tok> {
                if let $parent_enum::$variant(v) = t {
                    Some(v)
                } else {
                    None
                }
            }
        }
    };
}

pub mod attr_style;
pub mod bin_op;
pub mod captured_param;
pub mod data;
pub mod expr;
pub mod fields;
pub mod fn_arg;
pub mod foreign_item;
pub mod generic_argument;
pub mod generic_param;
pub mod impl_item;
pub mod item;
pub mod lit;
pub mod macro_delimiter;
pub mod member;
pub mod meta;
pub mod pat;
pub mod path_arguments;
pub mod pointer_mutability;
pub mod range_limits;
pub mod return_type;
pub mod static_mutability;
pub mod stmt;
pub mod trait_bound_modifier;
pub mod trait_item;
pub mod type_;
pub mod type_param_bound;
pub mod un_op;
pub mod use_tree;
pub mod visibility;
pub mod where_predicate;

/// Marker trait for enum types that have full [`BiosynExtractor`] support.
///
/// Implemented by this crate alongside the corresponding [`split_by_discriminant::ExtractFrom`] impls.
/// This trait carries no methods — its purpose is to constrain
/// [`make_biosyn_extractor`] to only the enums whose variants are all covered.
///
/// The trait is *sealed*: external crates cannot implement it.
pub trait BiosynExtractorSupported: private::Sealed + Sized {}

mod private {
    pub trait Sealed {}
    impl Sealed for syn::AttrStyle {}
    impl Sealed for syn::BinOp {}
    impl Sealed for syn::CapturedParam {}
    impl Sealed for syn::Data {}
    impl Sealed for syn::Expr {}
    impl Sealed for syn::Fields {}
    impl Sealed for syn::FnArg {}
    impl Sealed for syn::ForeignItem {}
    impl Sealed for syn::GenericArgument {}
    impl Sealed for syn::GenericParam {}
    impl Sealed for syn::ImplItem {}
    impl Sealed for syn::Item {}
    impl Sealed for syn::Lit {}
    impl Sealed for syn::MacroDelimiter {}
    impl Sealed for syn::Member {}
    impl Sealed for syn::Meta {}
    impl Sealed for syn::Pat {}
    impl Sealed for syn::PathArguments {}
    impl Sealed for syn::PointerMutability {}
    impl Sealed for syn::RangeLimits {}
    impl Sealed for syn::ReturnType {}
    impl Sealed for syn::StaticMutability {}
    impl Sealed for syn::Stmt {}
    impl Sealed for syn::TraitBoundModifier {}
    impl Sealed for syn::TraitItem {}
    impl Sealed for syn::Type {}
    impl Sealed for syn::TypeParamBound {}
    impl Sealed for syn::UnOp {}
    impl Sealed for syn::UseTree {}
    impl Sealed for syn::Visibility {}
    impl Sealed for syn::WherePredicate {}
}

impl BiosynExtractorSupported for AttrStyle {}
impl BiosynExtractorSupported for BinOp {}
impl BiosynExtractorSupported for CapturedParam {}
impl BiosynExtractorSupported for Data {}
impl BiosynExtractorSupported for Expr {}
impl BiosynExtractorSupported for Fields {}
impl BiosynExtractorSupported for FnArg {}
impl BiosynExtractorSupported for ForeignItem {}
impl BiosynExtractorSupported for GenericArgument {}
impl BiosynExtractorSupported for GenericParam {}
impl BiosynExtractorSupported for ImplItem {}
impl BiosynExtractorSupported for Item {}
impl BiosynExtractorSupported for Lit {}
impl BiosynExtractorSupported for MacroDelimiter {}
impl BiosynExtractorSupported for Member {}
impl BiosynExtractorSupported for Meta {}
impl BiosynExtractorSupported for Pat {}
impl BiosynExtractorSupported for PathArguments {}
impl BiosynExtractorSupported for PointerMutability {}
impl BiosynExtractorSupported for RangeLimits {}
impl BiosynExtractorSupported for ReturnType {}
impl BiosynExtractorSupported for StaticMutability {}
impl BiosynExtractorSupported for Stmt {}
impl BiosynExtractorSupported for TraitBoundModifier {}
impl BiosynExtractorSupported for TraitItem {}
impl BiosynExtractorSupported for Type {}
impl BiosynExtractorSupported for TypeParamBound {}
impl BiosynExtractorSupported for UnOp {}
impl BiosynExtractorSupported for UseTree {}
impl BiosynExtractorSupported for Visibility {}
impl BiosynExtractorSupported for WherePredicate {}

/// Build a [`SplitWithExtractor`] bound to [`BiosynExtractor`] for any
/// [`BiosynExtractorSupported`] enum.
///
/// This is a thin convenience wrapper around [`split_by_discriminant()`] +
/// [`SplitWithExtractor::new`] that avoids repeating the extractor type at
/// every call site.
///
/// # Example
///
/// ```
/// use biosyn::discriminant::item_fn_discriminant;
/// use biosyn::split_by_discriminant::make_biosyn_extractor;
/// use syn::{Item, ItemFn, parse_quote};
///
/// let mut items: Vec<Item> = vec![
///     parse_quote! { fn alpha() {} },
///     parse_quote! { fn beta(x: i32) -> i32 { x } },
///     parse_quote! { struct NotAFn; },
/// ];
///
/// let disc = item_fn_discriminant();
/// let mut ext = make_biosyn_extractor(&mut items, &[disc]);
/// let fns: Vec<&mut ItemFn> = ext.extract(disc).expect("should find ItemFn group");
/// assert_eq!(fns.len(), 2);
/// ```
pub fn make_biosyn_extractor<'a, T>(
    items: &'a mut Vec<T>,
    discs: &[std::mem::Discriminant<T>],
) -> SplitWithExtractor<T, &'a mut T, &'a mut T, BiosynExtractor>
where
    T: BiosynExtractorSupported,
{
    let split = split_by_discriminant(items, discs);
    SplitWithExtractor::new(split, BiosynExtractor)
}

/// Extractor for `syn` enum types that implements [`split_by_discriminant::ExtractFrom`] for every
/// variant.
///
/// Because `ExtractFrom` is implemented on this local type rather than on the
/// `syn` types themselves, the orphan rule is never an issue regardless of
/// where the `syn` types or the target variant types are defined.
pub struct BiosynExtractor;
