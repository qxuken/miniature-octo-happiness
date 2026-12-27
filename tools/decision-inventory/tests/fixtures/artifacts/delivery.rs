#[cfg(unix)]
use crate::support::win_host;

#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn separator_normalization_must_not_collapse_distinct_declared_entries() {
        use crate::support::with_host;
        let scratch =
            crate::support::Scratch::new(&std::env::temp_dir(), "separator-contract").unwrap();
        let root = scratch.path();
        fs::create_dir(root.join("bin")).unwrap();
        fs::write(root.join("bin/tool"), b"").unwrap();
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let mut doc = serde_json::json!({"verified":true,"source":"a".repeat(40),"source_id":"a".repeat(40),"sha256":{"bin\\tool":hash}});
        fs::write(root.join("manifest.json"), doc.to_string()).unwrap();
        assert_eq!(
            with_host("windows", || verified(root)).ok(),
            Some(doc.clone())
        );
        assert!(with_host("linux", || verified(root)).is_err());
        doc["sha256"]["bin/tool"] = Value::String(hash.to_owned());
        fs::write(root.join("manifest.json"), doc.to_string()).unwrap();
        assert_eq!(
            with_host("windows", || verified(root))
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("duplicate payload alias")
        );
    }
    #[test]
    fn nested_json_keeps_every_member_and_rejects_duplicate_escaped_keys() {
        let raw = br#"{"one":[1,-2,0.5,null],"two":[{},{"x":true}]}"#;
        assert_eq!(
            json(raw).ok(),
            Some(serde_json::json!({"one":[1,-2,0.5,null],"two":[{},{"x":true}]}))
        );
        let bad = br#"{"one":[{},{"x":1,"\u0078":2}]}"#;
        assert!(json(bad).is_err_and(|e| e.to_string().starts_with("duplicate JSON key: x")));
        for broken in [r#"[1,]"#, r#"{"a":true,}"#, r#"{"a":[42,}"#] {
            assert!(json(broken.as_bytes()).is_err());
        }
        for (broken, diagnostic) in [
            ("[1,", "EOF"),
            (r#"{"k":2,"#, "EOF"),
            (r#"{"k":]"#, "expected value"),
        ] {
            assert!(json(broken.as_bytes()).is_err_and(|e| e.to_string().contains(diagnostic)));
        }
    }

    #[test]
    fn inventory_and_verified_package_include_every_payload_at_every_depth() {
        let scratch =
            crate::support::Scratch::new(&std::env::temp_dir(), "verified-package").unwrap();
        let root = scratch.path();
        fs::create_dir(root.join("lib")).unwrap();
        fs::write(root.join("notice"), b"").unwrap();
        fs::write(root.join("lib/a"), b"a").unwrap();
        fs::write(root.join("lib/b"), b"b").unwrap();
        let expected = BTreeMap::from([
            (
                "notice".to_owned(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned(),
            ),
            (
                "lib/a".to_owned(),
                "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb".to_owned(),
            ),
            (
                "lib/b".to_owned(),
                "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d".to_owned(),
            ),
        ]);
        assert_eq!(inventory(root).ok(), Some(expected.clone()));
        let info = serde_json::json!({"verified":true,"source":"a".repeat(40),"source_id":"a".repeat(40),"sha256":expected});
        fs::write(root.join("manifest.json"), info.to_string()).unwrap();
        assert_eq!(verified(root).ok(), Some(info));
        fs::write(root.join("lib/b"), b"a").unwrap();
        assert_eq!(
            verified(root).err().map(|e| e.to_string()).as_deref(),
            Some("package inventory or payload mismatch")
        );
    }
}
