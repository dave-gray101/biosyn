use std::mem::{Discriminant, discriminant};
use syn::parse_quote;

// === syn::Meta variants ===

/// Returns the discriminant for [`syn::Meta::Path`] (e.g. `#[foo]`).
pub fn meta_path_discriminant() -> Discriminant<syn::Meta> {
    discriminant(&parse_quote! { foo })
}

/// Returns the discriminant for [`syn::Meta::List`] (e.g. `#[foo(bar, baz)]`).
pub fn meta_list_discriminant() -> Discriminant<syn::Meta> {
    discriminant(&parse_quote! { foo(bar, baz) })
}

/// Returns the discriminant for [`syn::Meta::NameValue`] (e.g. `#[foo = "bar"]`).
pub fn meta_name_value_discriminant() -> Discriminant<syn::Meta> {
    discriminant(&parse_quote! { foo = "bar" })
}
