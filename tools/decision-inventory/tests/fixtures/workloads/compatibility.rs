#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::support::Scratch;
    // Only the controller is under test. The interpreter reads phase files
    // in the owned directory, so no writable fixture is an executable.
    fn phase_files(root: &Path) {
        for (phase, action) in [
            ("seed", "printf initial > \"$1\""),
            ("backup", "printf saved > \"$2\""),
            ("register-v2", "printf register >> \"$1\""),
            ("interrupt-migration", "printf migration-staged; exit 70"),
            ("verify-interruption", ":"),
            ("migrate-first", "printf migrated >> \"$1\""),
            ("legacy-edit", "printf legacy >> \"$1\""),
            ("finish-migration", "printf final >> \"$1\""),
            ("verify-v2", ":"),
            ("restore", "printf saved > \"$2\""),
            ("verify-v1", ":"),
            ("write-restored-v1", "printf resumed >> \"$1\""),
        ] {
            fs::write(
                root.join(phase),
                format!("set -e\n{action}\nprintf {phase}\n"),
            )
            .unwrap();
        }
    }

    #[test]
    fn staged_migration_requires_preserved_bytes_then_new_writes() {
        let temp = Scratch::new(&std::env::temp_dir(), "typed-phases").unwrap();
        let root = temp.path();
        let run = Run::new(root.into());
        let make = |dir: &str| Campaign::detached(&run, &root.join(dir), "typed protocol").unwrap();
        let sh = Path::new("/bin/sh");
        phase_files(root);
        let mut c = make("good");
        let result = typed_cases(&mut c, [sh, sh]);
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            fs::read(c.output.join("typed.wdb")).unwrap(),
            b"initialregistermigratedlegacyfinal"
        );
        assert_eq!(
            fs::read(c.output.join("pre-upgrade.wdb")).unwrap(),
            b"saved"
        );
        assert_eq!(
            fs::read(c.output.join("restored.wdb")).unwrap(),
            b"savedresumed"
        );
        let hashes = &c.evidence["typed_phase_sha256"];
        assert_eq!(hashes["register-v2"], hashes["interrupt-migration"]);
        assert_eq!(hashes["register-v2"], hashes["verify-interruption"]);
        assert_ne!(hashes["register-v2"], hashes["migrate-first"]);
        assert_eq!(c.evidence["commands"].as_array().unwrap().len(), 12);
        fs::write(
            root.join("interrupt-migration"),
            "printf premature >> \"$1\"; printf migration-staged; exit 70",
        )
        .unwrap();
        let mut bad = make("premature");
        let error = typed_cases(&mut bad, [sh, sh]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("unexpected source-byte change disposition at interrupt-migration"),
            "{error}"
        );
        assert!(bad.evidence["results"]["typed"].is_null());
    }

    #[test]
    fn both_snapshot_directions_must_bind_the_receipts_to_the_export() {
        let temp = Scratch::new(&std::env::temp_dir(), "receipt-pair").unwrap();
        let root = temp.path();
        let run = Run::new(root.into());
        let make =
            |dir: &str| Campaign::detached(&run, &root.join(dir), "snapshot protocol").unwrap();
        let sh = Path::new("/bin/sh");
        let seed = root.join("seed");
        fs::write(&seed, "snapshot").unwrap();
        let digest = sha(&seed).unwrap();
        let receipt = json!({"revision":4,"retained_revision":2,"digest":digest});
        fs::write(root.join("primary"),format!("set -e\nprintf snapshot > \"$1/export.wdb\"\nprintf '%s' '{receipt}' > \"$1/primary.json\"")).unwrap();
        let follower = |value: &Value| {
            fs::write(
                root.join("follower"),
                format!("printf '%s' '{value}' > \"$1/follower.json\""),
            )
            .unwrap()
        };
        follower(&receipt);
        let mut c = make("good");
        let result = snapshot_cases(&mut c, [sh, sh]);
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(c.evidence["commands"].as_array().unwrap().len(), 4);
        for name in ["historical-to-current", "current-to-historical"] {
            assert_eq!(
                c.evidence["results"][name]["independent_export_sha256"],
                digest
            );
            assert_eq!(c.evidence["results"][name]["revision"], 4);
        }
        let mut stale = receipt;
        stale["revision"] = json!(5);
        follower(&stale);
        let mut bad = make("stale");
        assert!(
            snapshot_cases(&mut bad, [sh, sh])
                .unwrap_err()
                .to_string()
                .contains("sender/receiver receipts differ")
        );
        assert!(bad.evidence["results"].is_null());
    }
    #[test]
    fn overlay_keeps_the_original_lock_and_reports_the_exact_snapshot_identity() {
        let temp = Scratch::new(&std::env::temp_dir(), "compatibility-build").unwrap();
        let root = temp.path();
        let (run, head) = crate::source_archive::tests_workloads::frozen(root);
        let mut campaign =
            Campaign::detached(&run, &root.join("proof"), "frozen identity").unwrap();
        let fixture = br#"fn main(){println!("{}",weekend_db::version::SOURCE_ID);}"#;
        let endpoint =
            build_endpoint(&mut campaign, "current", "HEAD", Profile::Snapshot, fixture).unwrap();
        let build = &campaign.evidence["builds"]["current"];
        assert_eq!(campaign.evidence["sources"]["current"], head);
        assert_eq!(build["runtime_identity"]["source_id"], head);
        assert_eq!(build["runtime_identity"]["features"], 1);
        assert_eq!(
            build["original_lock_sha256"],
            sha(&campaign.output.join("current-Cargo.lock")).unwrap()
        );
        assert_ne!(
            build["original_manifest_sha256"],
            build["overlaid_manifest_sha256"]
        );
        assert_eq!(
            build["overlaid_manifest_sha256"],
            sha(&endpoint.source.join("Cargo.toml")).unwrap()
        );
        assert_eq!(endpoint.binary_sha256, sha(&endpoint.binary).unwrap());
        assert_eq!(
            endpoint.identity_sha256,
            sha(&endpoint.identity_binary).unwrap()
        );
        assert_eq!(
            fs::read(endpoint.source.join("tools/qualification-fixture.rs")).unwrap(),
            fixture
        );
        let output = campaign
            .command(vec![path(&endpoint.binary)], "linked-consumer", None, 10.)
            .unwrap();
        assert_eq!(output, head);
    }
}
