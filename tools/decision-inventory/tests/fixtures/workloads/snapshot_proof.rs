#[cfg(test)]
mod tests_workloads {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn snapshot_artifacts_exclude_discarded_keys_and_combined_errors_are_preserved() {
        let temp = Scratch::new(&std::env::temp_dir(), "snapshot-cleanup").unwrap();
        let root = temp.path();
        let client = root.join("client");
        let server = root.join("server");
        fs::create_dir(&client).unwrap();
        fs::create_dir(&server).unwrap();
        let private = client.join("key.der");
        let public = client.join("cert.der");
        let blocked = server.join("key.der");
        fs::write(&private, "discard").unwrap();
        fs::write(&public, "preserve").unwrap();
        scrub_keys(&[]).unwrap();
        assert!(private.exists());
        fs::create_dir(&blocked).unwrap();
        let mut report = json!({});
        let err = finish_with_key_cleanup(
            &mut report,
            root,
            Err(anyhow::anyhow!("shipment failed")),
            &[&server, &client],
        )
        .unwrap_err();
        let text = err.to_string();
        assert!(
            text.contains("shipment failed") && text.contains("private key cleanup failed"),
            "{text}"
        );
        assert!(text.contains(blocked.to_str().unwrap()));
        assert!(!private.exists());
        assert_eq!(report["verified"], false);
        assert_eq!(report["private_credentials_retained"], true);
        assert!(report.get("artifacts").is_none());
        fs::remove_dir(&blocked).unwrap();
        fs::write(&private, "discard").unwrap();
        finish_with_key_cleanup(&mut report, root, Ok(()), &[&server, &client]).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(report["private_credentials_retained"], false);
        assert_eq!(fs::read(&public).unwrap(), b"preserve");
        assert!(!private.exists());
        assert_eq!(report["artifacts"].as_object().unwrap().len(), 1);
        assert_eq!(
            report["artifacts"]["client/cert.der"],
            crate::support::sha(&public).unwrap()
        );
    }
    #[test]
    fn enrollment_requires_one_canonical_file_identity() {
        let identity = "0a".repeat(16);
        let row = format!("database current=3 file_identity={identity} retained=1");
        assert_eq!(description_identity(&row).unwrap(), identity);
        for wrong in [
            "current=3".into(),
            format!("{row} {row}"),
            format!("file_identity={}", identity.to_uppercase()),
            format!("file_identity={identity}e"),
        ] {
            assert!(description_identity(&wrong).is_err(), "{wrong}");
        }
    }
}
