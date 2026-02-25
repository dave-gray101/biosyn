use biosyn::discriminant::*;
use biosyn::split_by_discriminant::make_biosyn_extractor;
use syn::{Fields, FieldsNamed, FieldsUnnamed, parse_quote};

#[test]
fn extract_fields_named_and_unnamed() {
    let named_item: syn::ItemStruct = parse_quote! { struct S { x: i32 } };
    let unnamed_item: syn::ItemStruct = parse_quote! { struct S(u8, u8); };
    let unit_item: syn::ItemStruct = parse_quote! { struct S; };

    let mut vec: Vec<Fields> = vec![named_item.fields, unnamed_item.fields, unit_item.fields];
    let named_disc = fields_named_discriminant();
    let unnamed_disc = fields_unnamed_discriminant();

    let mut ext = make_biosyn_extractor(&mut vec, &[named_disc, unnamed_disc]);
    {
        let named: Vec<&mut FieldsNamed> = ext.extract(named_disc).expect("should find named");
        assert_eq!(named.len(), 1);
    }
    {
        let unnamed: Vec<&mut FieldsUnnamed> =
            ext.extract(unnamed_disc).expect("should find unnamed");
        assert_eq!(unnamed.len(), 1);
    }
}
