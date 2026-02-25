use biosyn::discriminant::*;
use biosyn::split_by_discriminant::{BiosynExtractor, make_biosyn_extractor};
use proc_macro2::Literal;
use split_by_discriminant::{SplitWithExtractor, split_by_discriminant};
use syn::{Lit, parse_quote};

#[test]
fn extract_lit_basic_variants() {
    let mut lits: Vec<Lit> = vec![
        parse_quote! { "foo" },
        parse_quote! { b"foo" },
        parse_quote! { c"foo" },
        parse_quote! { b'a' },
        parse_quote! { 'a' },
        parse_quote! { 1 },
        parse_quote! { 1.0 },
        parse_quote! { true },
    ];

    // choose two discriminants so that we can exercise the extractor on both
    let disc1 = lit_str_discriminant();
    let disc2 = lit_int_discriminant();
    let mut ext = make_biosyn_extractor(&mut lits, &[disc1, disc2]);

    let strs: Vec<&mut syn::LitStr> = ext.extract(disc1).expect("should find str");
    assert_eq!(strs.len(), 1);

    let ints: Vec<&mut syn::LitInt> = ext.extract(disc2).expect("should find int");
    assert_eq!(ints.len(), 1);
}

#[test]
fn extract_lit_verbatim() {
    // use a legitimate literal rather than parsing an invalid token
    let ts = Literal::string("unparseable");
    let mut lits: Vec<Lit> = vec![Lit::Verbatim(ts.clone()), parse_quote! { false }];

    let disc = std::mem::discriminant(&Lit::Verbatim(ts));
    let split = split_by_discriminant(&mut lits, &[disc]);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);
    let verb: Vec<&mut Literal> = ext.extract(disc).expect("should find verbatim");
    assert_eq!(verb.len(), 1);
}

#[test]
fn all_lit_variants_in_one_split() {
    let verb_ts = Literal::string("unparseable");

    let mut lits: Vec<Lit> = vec![
        parse_quote! { "foo" },
        parse_quote! { b"foo" },
        parse_quote! { c"foo" },
        parse_quote! { b'a' },
        parse_quote! { 'a' },
        parse_quote! { 1 },
        parse_quote! { 1.0 },
        parse_quote! { true },
        Lit::Verbatim(verb_ts.clone()),
    ];

    let discs: Vec<std::mem::Discriminant<Lit>> =
        lits.iter().map(|l| std::mem::discriminant(l)).collect();

    let split = split_by_discriminant(&mut lits, &discs);
    let mut ext = SplitWithExtractor::new(split, BiosynExtractor);

    assert!(ext.extract::<syn::LitStr>(lit_str_discriminant()).is_some());
    assert!(
        ext.extract::<syn::LitByteStr>(lit_bytestr_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::LitCStr>(lit_cstr_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::LitByte>(lit_byte_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::LitChar>(lit_char_discriminant())
            .is_some()
    );
    assert!(ext.extract::<syn::LitInt>(lit_int_discriminant()).is_some());
    assert!(
        ext.extract::<syn::LitFloat>(lit_float_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<syn::LitBool>(lit_bool_discriminant())
            .is_some()
    );
    assert!(
        ext.extract::<proc_macro2::Literal>(lit_verbatim_discriminant())
            .is_some()
    );
}
