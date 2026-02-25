use split_by_discriminant::ExtractFrom;
use syn::MacroDelimiter;
use syn::token::{Brace, Bracket, Paren};

use super::BiosynExtractor;

impl_extract_from!(MacroDelimiter, Paren, Paren);
impl_extract_from!(MacroDelimiter, Brace, Brace);
impl_extract_from!(MacroDelimiter, Bracket, Bracket);
