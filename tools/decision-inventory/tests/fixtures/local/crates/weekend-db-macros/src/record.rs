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
}
