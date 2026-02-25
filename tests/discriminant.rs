//! Integration tests for `biosyn::discriminant` helpers.
//!
//! Broken into submodules for easier debugging; see `tests/discriminant/*`.

#[path = "discriminant/attr_style.rs"]
mod attr_style;
#[path = "discriminant/bin_op.rs"]
mod bin_op;
#[path = "discriminant/captured_param.rs"]
mod captured_param;
#[path = "discriminant/data.rs"]
mod data;
#[path = "discriminant/expr.rs"]
mod expr;
#[path = "discriminant/fields.rs"]
mod fields;
#[path = "discriminant/fn_arg.rs"]
mod fn_arg;
#[path = "discriminant/foreign_item.rs"]
mod foreign_item;
#[path = "discriminant/generic_argument.rs"]
mod generic_argument;
#[path = "discriminant/generic_param.rs"]
mod generic_param;
#[path = "discriminant/impl_item.rs"]
mod impl_item;
#[path = "discriminant/item.rs"]
mod item;
#[path = "discriminant/lit.rs"]
mod lit;
#[path = "discriminant/macro_delimiter.rs"]
mod macro_delimiter;
#[path = "discriminant/member.rs"]
mod member;
#[path = "discriminant/meta.rs"]
mod meta;
#[path = "discriminant/pat.rs"]
mod pat;
#[path = "discriminant/path_arguments.rs"]
mod path_arguments;
#[path = "discriminant/pointer_mutability.rs"]
mod pointer_mutability;
#[path = "discriminant/range_limits.rs"]
mod range_limits;
#[path = "discriminant/return_type.rs"]
mod return_type;
#[path = "discriminant/static_mutability.rs"]
mod static_mutability;
#[path = "discriminant/stmt.rs"]
mod stmt;
#[path = "discriminant/trait_bound_modifier.rs"]
mod trait_bound_modifier;
#[path = "discriminant/trait_item.rs"]
mod trait_item;
#[path = "discriminant/type_.rs"]
mod type_;
#[path = "discriminant/type_param_bound.rs"]
mod type_param_bound;
#[path = "discriminant/un_op.rs"]
mod un_op;
#[path = "discriminant/use_tree.rs"]
mod use_tree;
#[path = "discriminant/visibility.rs"]
mod visibility;
#[path = "discriminant/where_predicate.rs"]
mod where_predicate;
