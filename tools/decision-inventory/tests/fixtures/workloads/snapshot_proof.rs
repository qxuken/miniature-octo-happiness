// The offline follower transcripts only need the advertised host port.
#[cfg(all(test, target_os = "macos"))]
pub(crate) struct Reservation;
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn reserve() -> std::io::Result<Reservation> {
    Ok(Reservation)
}
#[cfg(all(test, target_os = "macos"))]
impl Reservation {
    pub(crate) fn local_addr(&self) -> std::io::Result<std::net::SocketAddr> {
        Ok(([127, 0, 0, 1], 41111).into())
    }
}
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
        let outcome = finish_with_key_cleanup(
            &mut report,
            root,
            Err(anyhow::anyhow!("shipment failed")),
            &[&server, &client],
        );
        assert!(outcome.is_err());
        let text = outcome.unwrap_err().to_string();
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
        assert!(finish_with_key_cleanup(&mut report, root, Ok(()), &[&server, &client]).is_ok());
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
    fn failed_shipment_scrubs_credentials_without_publishing_artifacts() {
        let temp = Scratch::new(&std::env::temp_dir(), "shipment-cleanup").unwrap();
        let root = temp.path();
        let key = root.join("key.der");
        fs::write(&key, b"discard").unwrap();
        let mut report = json!({});
        let outcome = finish_with_key_cleanup(
            &mut report,
            root,
            Err(anyhow::anyhow!("shipment rejected")),
            &[root],
        );
        assert_eq!(
            outcome.err().map(|e| e.to_string()).as_deref(),
            Some("shipment rejected")
        );
        assert!(!key.exists());
        assert_eq!(report["verified"], false);
        assert_eq!(report["private_credentials_retained"], false);
        assert!(report.get("artifacts").is_none());
    }
    #[test]
    fn selection_names_exactly_one_of_the_two_replica_slots() {
        for slot in ["0", "1"] {
            let status = format!("ready selected_slot=Some({slot})");
            assert_eq!(selected_slot(&status).ok(), Some(slot));
            assert_eq!(
                selected_slot(&format!("{status} {status}"))
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("duplicate selected follower slot")
            );
        }
        for status in ["ready", "selected_slot=None", "selected_slot=Some(2)"] {
            assert_eq!(
                selected_slot(status)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("selected follower slot missing")
            );
        }
    }

    #[test]
    fn enrollment_requires_one_canonical_file_identity() {
        let identity = "0a".repeat(16);
        let row = format!("database current=3 file_identity={identity} retained=1");
        assert_eq!(description_identity(&row).ok(), Some(identity.clone()));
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
