#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn later_field_must_not_redeclare_record_options() {
        let model = |attr: &str| {
            let input = format!(
                r#"#[record(key=b"id",format=b"12345678",fields(a,b))]
                   struct Pair {{ a:u64, {attr} b:u64 }}"#
            );
            expand(syn::parse_str(&input).unwrap())
        };
        assert!(model("").is_ok());
        assert!(
            matches!(model("#[record(key=1)]"), Err(e) if e.to_string() == "put #[record(...)] on the struct")
        );
    }

    #[test]
    fn both_struct_attributes_supply_required_options() {
        let source =
            r#"#[record(key=b"id")] #[record(format=b"12345678",fields(a))] struct Pair { a:u64 }"#;
        assert!(expand(syn::parse_str(source).unwrap()).is_ok());
    }
}

#[test]
fn record_shape_errors_precede_wire_order_checks() {
    for (item, message) in [
        ("enum Input { A }", "Record supports structs only"),
        ("struct Input(u64);", "Record requires named fields"),
    ] {
        let source = format!(r#"#[record(key=b"id",format=b"12345678",fields(a))] {item}"#);
        let result = expand(syn::parse_str(&source).unwrap());
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some(message)
        );
    }
}
