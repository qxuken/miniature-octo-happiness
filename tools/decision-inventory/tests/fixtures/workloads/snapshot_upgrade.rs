#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn independent_endpoint_drift_and_distinct_local_and_durable_revisions() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-upgrade").unwrap();
        let source = temp.path().join("src");
        fs::create_dir(&source).unwrap();
        let paths = [
            temp.path().join("cli"),
            temp.path().join("fixture"),
            source.join("entry.rs"),
        ];
        for file in &paths {
            fs::write(file, "original").unwrap();
        }
        let endpoint = Endpoint {
            source: source.clone(),
            inventory: inventory(&source, &[]).unwrap(),
            cli: paths[0].clone(),
            fixture: paths[1].clone(),
            cli_hash: sha(&paths[0]).unwrap(),
            fixture_hash: sha(&paths[1]).unwrap(),
        };
        assert!(endpoint.unchanged().unwrap());
        for path in &paths {
            fs::write(path, "changed").unwrap();
            assert!(!endpoint.unchanged().unwrap());
            fs::write(path, "original").unwrap();
        }
        let ack = Receipt {
            revision: 7,
            stream: STREAM.into(),
            digest: "d".repeat(64),
        };
        let output = format!(
            "local verified_revision=11\nfollower durable_revision=7 stream={STREAM} digest={}",
            ack.digest
        );
        assert!(check_poll(&output, 11, &ack).is_ok());
        assert!(check_poll(&output, 7, &ack).is_err());
        assert!(
            check_poll(
                &output.replace("durable_revision=7", "durable_revision=11"),
                11,
                &ack
            )
            .is_err()
        );
        assert!(check_poll(&format!("{output}\nlocal verified_revision=11"), 11, &ack).is_err());
    }
}
