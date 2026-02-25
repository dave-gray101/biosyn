use std::mem::{Discriminant, discriminant};
use syn::MacroDelimiter;

// === syn::MacroDelimiter variants ===

/// `m!(...)` style macros
pub fn macro_delimiter_paren_discriminant() -> Discriminant<MacroDelimiter> {
    discriminant(&MacroDelimiter::Paren(Default::default()))
}

/// `m!{...}` style macros
pub fn macro_delimiter_brace_discriminant() -> Discriminant<MacroDelimiter> {
    discriminant(&MacroDelimiter::Brace(Default::default()))
}

/// `m![...]` style macros
pub fn macro_delimiter_bracket_discriminant() -> Discriminant<MacroDelimiter> {
    discriminant(&MacroDelimiter::Bracket(Default::default()))
}

// === end syn::MacroDelimiter variants ===
