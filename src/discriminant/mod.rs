//! Discriminant helpers for various `syn` AST variants.
//!
//! Each helper lives in its own submodule named after the targeted `syn`
//! type.  This module re-exports all of them so callers can import
//! `biosyn::discriminant::*` and get a flat, convenient API.
//!
//! # Motivation
//!
//! [`std::mem::discriminant`] requires a *fully-constructed value* to produce
//! a [`std::mem::Discriminant`].  When you only want to compare or filter by
//! variant — without caring about the payload — constructing a throwaway value
//! yourself is tedious and noisy.  The helpers in this module do that
//! construction once (via [`syn::parse_quote!`]) and return the discriminant
//! directly, so your call sites stay clean.
//!
//! # Example
//!
//! ```
//! use biosyn::discriminant::{item_fn_discriminant, item_struct_discriminant};
//! use std::mem::discriminant;
//! use syn::{Item, parse_quote};
//!
//! let item: Item = parse_quote! { fn foo() {} };
//!
//! assert_eq!(discriminant(&item), item_fn_discriminant());
//! assert_ne!(discriminant(&item), item_struct_discriminant());
//! ```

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

// Re-export all helpers at the crate root.
pub use attr_style::*;
pub use bin_op::*;
pub use captured_param::*;
pub use data::*;
pub use expr::*;
pub use fields::*;
pub use fn_arg::*;
pub use foreign_item::*;
pub use generic_argument::*;
pub use generic_param::*;
pub use impl_item::*;
pub use item::*;
pub use lit::*;
pub use macro_delimiter::*;
pub use member::*;
pub use meta::*;
pub use pat::*;
pub use path_arguments::*;
pub use pointer_mutability::*;
pub use range_limits::*;
pub use return_type::*;
pub use static_mutability::*;
pub use stmt::*;
pub use trait_bound_modifier::*;
pub use trait_item::*;
pub use type_::*;
pub use type_param_bound::*;
pub use un_op::*;
pub use use_tree::*;
pub use visibility::*;
pub use where_predicate::*;
