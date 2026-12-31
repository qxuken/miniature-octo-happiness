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

    #[test]
    fn archived_storage_runs_publish_each_writer_after_both_readers_preserve_bytes() {
        use crate::serialization_scale::offline_tools::{script, setup};
        let tmp = Scratch::new(&std::env::temp_dir(), "storage-agreement").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
if test "$1" = -V; then echo fixture;exit 0;fi
test "$1" = build
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/debug/examples"
cp "$FIXTURES/consumer" "$2/debug/examples/qualification_fixture"
cp "$FIXTURES/identity" "$2/debug/examples/qualification_identity"
"#,
        );
        let bin = root.join("transcripts");
        script(
            &bin.join("identity"),
            r#"printf '{"identity_kind":"engine_version_api","source_id":"%s","features":0,"abi_version":1,"format_version":2}\n' "$WEEKEND_DB_SOURCE_ID""#,
        );
        script(
            &bin.join("consumer"),
            r#"
case "$1" in
write) printf '12345678GOOD' > "$2" ;;
read) test "$(cat "$2")" = 12345678GOOD ;;
reject) test "$(cat "$2")" != 12345678GOOD ;;
*) exit 2 ;;
esac
"#,
        );
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("tools/compatibility-driver.rs"), "fixture").unwrap();
        let output = root.join("proof");
        let result = run(
            &context,
            Options {
                profile: Profile::Storage,
                historical: Some("HEAD".into()),
                current: "HEAD".into(),
                output: output.clone(),
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let report = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(report["qualification_profile"], "storage");
        for writer in ["historical-writer", "current-writer"] {
            let case = &report["results"][writer];
            assert_eq!(case["readers"], json!(["historical", "current"]));
            assert_eq!(
                case["image_sha256"],
                sha(&output.join(writer).join("current.wdb")).unwrap()
            );
            let bytes = fs::read(output.join(writer).join("unsupported.wdb")).unwrap();
            assert_eq!(bytes, b"12345678\xff\xff\xff\xff");
            assert_ne!(case["unsupported_image_sha256"], case["image_sha256"]);
        }
    }

    // Use an owned archive with a typed manifest. Only compilation is scripted.
    // Check each consumer's original input, mode, and example feature contract.
    fn archived_pair(profile: Profile) {
        use crate::serialization_scale::offline_tools::{script, setup};
        let tmp = Scratch::new(&std::env::temp_dir(), "compat-pair").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
if test "$1" = -V; then echo fixture; exit 0; fi
test "$1" = build
while test "$1" != --target-dir; do shift; done
case "$3" in
    --features)
        test "$4" = replication
        grep -Fq 'required-features=["replication"]' Cargo.toml
        profile=debug ;;
    -p)
        test "$4 $5" = 'weekend-db-typed --release'
        grep -Fq '../../tools/qualification-fixture.rs' crates/weekend-db-typed/Cargo.toml
        profile=release ;;
    *) exit 2 ;;
esac
mkdir -p "$2/$profile/examples"
cp "$FIXTURES/consumer" "$2/$profile/examples/qualification_fixture"
cp "$FIXTURES/identity" "$2/$profile/examples/qualification_identity"
"#,
        );
        let typed = "crates/weekend-db-typed/Cargo.toml";
        fs::create_dir_all(root.join(typed).parent().unwrap()).unwrap();
        fs::write(root.join(typed), "[package]\npublish=false\n").unwrap();
        for args in [
            &["read-tree", "HEAD"][..],
            &["add", typed],
            &[
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "typed manifest",
            ],
        ] {
            assert!(
                std::process::Command::new("/usr/bin/git")
                    .current_dir(root)
                    .env_clear()
                    .envs(&context.env)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let bin = root.join("transcripts");
        let snapshot = profile == Profile::Snapshot;
        script(
            &bin.join("identity"),
            &format!(
                r#"printf '{{"identity_kind":"engine_version_api","source_id":"%s","features":{},"abi_version":1,"format_version":2}}\n' "$WEEKEND_DB_SOURCE_ID""#,
                u8::from(snapshot)
            ),
        );
        if snapshot {
            fs::write(bin.join("image"), "seed").unwrap();
            let digest = sha(&bin.join("image")).unwrap();
            fs::write(
                bin.join("receipt"),
                json!({"revision":4,"retained_revision":2,"digest":digest}).to_string(),
            )
            .unwrap();
            script(
                &bin.join("consumer"),
                r#"
case "$1" in
primary) cp "$FIXTURES/image" "$2/export.wdb" ;;
follower) : ;;
*) exit 2 ;;
esac
cp "$FIXTURES/receipt" "$2/$1.json"
if test "$1" = follower && test -f "$FIXTURES/drift"; then
    printf drift >> "$2/../current-identity"
fi
"#,
            );
        } else {
            phase_files(&bin);
            script(&bin.join("consumer"), r#"exec /bin/sh "$FIXTURES/$@""#);
        }
        fs::create_dir_all(root.join("tools")).unwrap();
        let [old, new] = profile.fixtures().map(|p| root.join(p));
        fs::write(&old, "legacy").unwrap();
        fs::write(&new, "current").unwrap();
        let output = root.join("evidence");
        let result = run(
            &context,
            Options {
                profile,
                historical: Some("HEAD".into()),
                current: "HEAD".into(),
                output: output.clone(),
            },
        );
        assert_eq!(result.as_ref().err().map(|e| format!("{e:#}")), None);
        let report = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(report["fixture_sha256"], sha(&old).unwrap());
        if snapshot {
            assert!(report["successor_fixture_sha256"].is_null());
            for name in ["historical-to-current", "current-to-historical"] {
                assert_eq!(report["results"][name]["reopened"], true);
                assert_eq!(
                    report["results"][name]["independent_export_sha256"],
                    sha(&bin.join("image")).unwrap()
                );
            }
            // Both receipts still agree, but the later endpoint's identity
            // executable changed after the build and must invalidate the run.
            fs::write(bin.join("drift"), "").unwrap();
            let changed = root.join("changed");
            let rejected = run(
                &context,
                Options {
                    profile,
                    historical: Some("HEAD".into()),
                    current: "HEAD".into(),
                    output: changed.clone(),
                },
            );
            assert_eq!(
                rejected.err().map(|e| e.to_string()).as_deref(),
                Some("frozen endpoint source or executable changed during qualification")
            );
            let evidence = delivery::read_json(&changed.join("evidence.json")).unwrap();
            assert_eq!(evidence["verified"], false);
        } else {
            assert_eq!(report["successor_fixture_sha256"], sha(&new).unwrap());
            assert_eq!(
                fs::read(output.join("typed.wdb")).unwrap(),
                b"initialregistermigratedlegacyfinal"
            );
            assert_eq!(
                fs::read(output.join("restored.wdb")).unwrap(),
                b"savedresumed"
            );
        }
    }
    #[test]
    fn archived_typed_pair_uses_release_examples_and_distinct_drivers() {
        archived_pair(Profile::Typed);
    }
    #[test]
    fn archived_snapshot_pair_requires_replication_and_both_receipts() {
        archived_pair(Profile::Snapshot);
    }
}
