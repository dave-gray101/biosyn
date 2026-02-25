use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::MacroDelimiter;
use syn::token::{Brace, Bracket, Paren};

#[test]
fn extract_macro_delimiter_variants() {
    let mut items: Vec<MacroDelimiter> = vec![
        MacroDelimiter::Paren(Default::default()),
        MacroDelimiter::Brace(Default::default()),
        MacroDelimiter::Bracket(Default::default()),
        MacroDelimiter::Paren(Default::default()),
    ];

    let paren_disc = macro_delimiter_paren_discriminant();
    let brace_disc = macro_delimiter_brace_discriminant();
    let bracket_disc = macro_delimiter_bracket_discriminant();

    let mut ext = make_biosyn_extractor(&mut items, &[paren_disc, brace_disc, bracket_disc]);

    let parens: Vec<&mut Paren> = ext.extract(paren_disc).expect("should find Paren group");
    assert_eq!(parens.len(), 2);

    let braces: Vec<&mut Brace> = ext.extract(brace_disc).expect("should find Brace group");
    assert_eq!(braces.len(), 1);

    let brackets: Vec<&mut Bracket> = ext
        .extract(bracket_disc)
        .expect("should find Bracket group");
    assert_eq!(brackets.len(), 1);
}

#[test]
fn all_macro_delimiter_variants_in_one_split() {
    let mut items: Vec<MacroDelimiter> = vec![
        MacroDelimiter::Paren(Default::default()),
        MacroDelimiter::Brace(Default::default()),
        MacroDelimiter::Bracket(Default::default()),
    ];

    let discs = [
        macro_delimiter_paren_discriminant(),
        macro_delimiter_brace_discriminant(),
        macro_delimiter_bracket_discriminant(),
    ];

    let split = split_by_discriminant(&mut items, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert_eq!(ext.extract::<Paren>(discs[0]).unwrap().len(), 1);
    assert_eq!(ext.extract::<Brace>(discs[1]).unwrap().len(), 1);
    assert_eq!(ext.extract::<Bracket>(discs[2]).unwrap().len(), 1);
}
