#[test]
fn model_shape_errors_precede_field_checks() {
    for (item, message) in [
        ("enum Input { A }", "Model supports structs only"),
        ("struct Input(u64);", "Model requires named fields"),
    ] {
        let source = format!("#[weekend(type_id=1,version=1)] {item}");
        let result = expand(syn::parse_str(&source).unwrap());
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some(message)
        );
    }
}
