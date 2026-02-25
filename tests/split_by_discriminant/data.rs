use biosyn::discriminant::*;
use biosyn::split_by_discriminant::make_biosyn_extractor;
use syn::parse_quote;

#[test]
fn extract_data_variants() {
    let mut datas: Vec<syn::Data> = vec![
        {
            let di: syn::DeriveInput = parse_quote! { struct S; };
            di.data
        },
        {
            let di: syn::DeriveInput = parse_quote! { enum E {} };
            di.data
        },
        {
            let di: syn::DeriveInput = parse_quote! { union U { f: u8 } };
            di.data
        },
    ];

    let struct_disc = data_struct_discriminant();
    let enum_disc = data_enum_discriminant();
    let union_disc = data_union_discriminant();

    let mut ext = make_biosyn_extractor(&mut datas, &[struct_disc, enum_disc, union_disc]);

    let structs: Vec<&mut syn::DataStruct> = ext
        .extract(struct_disc)
        .expect("should find DataStruct group");
    assert_eq!(structs.len(), 1);
    let enums: Vec<&mut syn::DataEnum> =
        ext.extract(enum_disc).expect("should find DataEnum group");
    assert_eq!(enums.len(), 1);
    let unions: Vec<&mut syn::DataUnion> = ext
        .extract(union_disc)
        .expect("should find DataUnion group");
    assert_eq!(unions.len(), 1);
}
