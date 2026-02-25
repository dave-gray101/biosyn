use std::mem::{Discriminant, discriminant};
use syn::{UseTree, parse_quote};

// === syn::UseTree variants ===

/// Returns the discriminant for [`syn::UseTree::Path`] (e.g. `use core::foo`).
pub fn use_tree_path_discriminant() -> Discriminant<UseTree> {
    discriminant(&parse_quote! { core::foo })
}

/// Returns the discriminant for [`syn::UseTree::Name`] (e.g. `use Foo`).
pub fn use_tree_name_discriminant() -> Discriminant<UseTree> {
    discriminant(&parse_quote! { Foo })
}

/// Returns the discriminant for [`syn::UseTree::Rename`] (e.g. `use Foo as Bar`).
pub fn use_tree_rename_discriminant() -> Discriminant<UseTree> {
    discriminant(&parse_quote! { Foo as Bar })
}

/// Returns the discriminant for [`syn::UseTree::Glob`] (`use foo::*`).
pub fn use_tree_glob_discriminant() -> Discriminant<UseTree> {
    discriminant(&parse_quote! { * })
}

/// Returns the discriminant for [`syn::UseTree::Group`] (e.g. `use foo::{A, B}`).
pub fn use_tree_group_discriminant() -> Discriminant<UseTree> {
    discriminant(&parse_quote! { {A, B} })
}

// === end syn::UseTree variants ===
