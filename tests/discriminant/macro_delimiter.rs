use biosyn::discriminant::*;
use std::mem::discriminant as mem_discriminant;
use syn::MacroDelimiter;

#[test]
fn macro_delimiter_discriminants_match_manual() {
    assert_eq!(
        macro_delimiter_paren_discriminant(),
        mem_discriminant(&MacroDelimiter::Paren(Default::default()))
    );
    assert_eq!(
        macro_delimiter_brace_discriminant(),
        mem_discriminant(&MacroDelimiter::Brace(Default::default()))
    );
    assert_eq!(
        macro_delimiter_bracket_discriminant(),
        mem_discriminant(&MacroDelimiter::Bracket(Default::default()))
    );
}

#[test]
fn macro_delimiter_discriminants_are_unique() {
    let variants = vec![
        macro_delimiter_paren_discriminant(),
        macro_delimiter_brace_discriminant(),
        macro_delimiter_bracket_discriminant(),
    ];

    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            assert_ne!(
                variants[i], variants[j],
                "discriminants {} and {} should differ",
                i, j
            );
        }
    }
}
