#[test]
fn resolution_shape_errors_precede_field_policy_checks() {
    for (item, message) in [
        ("enum Input { A }", "Resolution supports structs only"),
        ("struct Input(u64);", "Resolution requires named fields"),
    ] {
        let result = expand(syn::parse_str(item).unwrap());
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some(message)
        );
    }
}
