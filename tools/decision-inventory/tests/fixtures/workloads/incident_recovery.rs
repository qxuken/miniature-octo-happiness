#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    // Exercise the controller's file checks with a script per CLI verb.
    // The bytes copied to restored.wdb double as the stand-in consumer's input.
    #[test]
    fn physical_drill_preserves_original_and_requires_an_exact_logical_replay() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-drill").unwrap();
        let root = tmp.path();
        let run = Run::new(root.into());
        let shell = PathBuf::from("/bin/sh");
        let binaries = Binaries {
            admin: shell.clone(),
            coordinator: shell.clone(),
            consumer: shell,
        };
        for (name, body) in [
            (
                "import",
                r#"case "$1" in
                */damaged.logical) echo Corrupt >&2; exit 1;;
                */fixture.logical) echo 'echo current 4 21 retained 1 2 11' > "$2";;
                *) exit 2;;
            esac"#,
            ),
            (
                "check",
                r#"case "$1" in */damaged.wdb) echo UnsupportedFormat >&2; exit 1;; esac
echo 'format 2 revision 4 data 4 witnessed true'
echo 'retained 1 revision 2 data 2'"#,
            ),
            ("backup", r#"/bin/cp "$1" "$2""#),
            (
                "restore",
                r#"case "$1" in */damaged.wdb) echo UnsupportedFormat >&2; exit 1;; esac
if [ -e "$2" ]; then echo AlreadyExists >&2; exit 1; fi
/bin/cp "$1" "$2""#,
            ),
            ("export", r#"/bin/cp "${1%/*}/fixture.logical" "$2""#),
        ] {
            fs::write(root.join(name), body).unwrap();
        }
        let make = |label: &str| {
            Campaign::detached(&run, &root.join(label), "physical rehearsal").unwrap()
        };
        let mut good = make("good");
        let result = Drill {
            c: &mut good,
            binaries: &binaries,
        }
        .physical();
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(good.evidence["physical"]["retained"]["revision"], 2);
        assert_eq!(good.evidence["physical"]["current"]["revision"], 4);
        assert_eq!(
            fs::read(good.output.join("restored.logical")).unwrap(),
            FIXTURE
        );
        assert_eq!(
            fs::read(good.output.join("backup.wdb")).unwrap(),
            fs::read(good.output.join("original.wdb")).unwrap()
        );
        for name in ["rejected-logical.wdb", "rejected-physical.wdb"] {
            assert!(!good.output.join(name).exists());
        }
        fs::write(root.join("export"), r#"printf truncated > "$2""#).unwrap();
        let mut bad = make("bad");
        let error = Drill {
            c: &mut bad,
            binaries: &binaries,
        }
        .physical()
        .unwrap_err();
        assert!(
            error.to_string().contains("logical history differs"),
            "{error}"
        );
        assert!(bad.evidence["physical"].is_null());
    }

    #[test]
    fn handoff_checks_both_slots_and_detects_a_rejected_write_that_changed_the_journal() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "handoff-observer").unwrap();
        let root = tmp.path();
        let run = Run::new(root.into());
        let mut c = Campaign::detached(&run, &root.join("replay"), "handoff evidence").unwrap();
        let shell = PathBuf::from("/bin/sh");
        let binaries = Binaries {
            admin: shell.clone(),
            coordinator: shell.clone(),
            consumer: shell,
        };
        let mut drill = Drill {
            c: &mut c,
            binaries: &binaries,
        };
        let slots = [drill.path("journal-0"), drill.path("journal-1023")];
        for slot in &slots {
            fs::write(slot, b"preserved").unwrap();
        }
        let observer = root.join("journals");
        fs::write(
            &observer,
            r#"case "$3,$4" in
*/journal-0,*/journal-1023) ;;
*) exit 1 ;;
esac
case "$1" in
checkpoint) echo 'coordinator 5 77 journals 2 slots 0 1023';;
final) echo 'coordinator 7 111 journals 2 slots 0 1023';;
*) echo 'wrong revision';;
esac"#,
        )
        .unwrap();
        for phase in ["checkpoint", "final"] {
            drill
                .observe_handoff(phase, phase, "database", &slots)
                .unwrap();
        }
        let error = drill
            .observe_handoff("bad-phase", "stale", "database", &slots)
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("fresh handoff observer mismatch")
        );
        let rejected = root.join("journal");
        let check = |drill: &mut Drill<'_, '_>, label: &str| {
            drill.reject_journal(label, &slots[1], "0", "unused", "behind 3 0")
        };
        fs::write(&rejected, "echo 'behind 3 0' >&2; exit 1").unwrap();
        check(&mut drill, "stale").unwrap();
        fs::write(
            &rejected,
            r#"echo 'behind 3 0' >&2; printf changed > "$2"; exit 1"#,
        )
        .unwrap();
        let err = check(&mut drill, "mutating").unwrap_err();
        assert!(err.to_string().contains("preserved bytes changed"), "{err}");
        assert_eq!(fs::read(&slots[0]).unwrap(), b"preserved");
    }
    #[test]
    fn failed_import_keeps_bound_executables_without_claiming_a_rehearsal() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "recovery-build").unwrap();
        let root = temp.path();
        let (context, head) = crate::source_archive::tests_workloads::frozen(root);
        let tools = root.join("tools/incident-recovery");
        fs::create_dir_all(tools.join("src")).unwrap();
        fs::write(tools.join("Cargo.toml"),"[package]\nname=\"incident-recovery-consumer\"\nversion=\"0.1.0\"\npublish=false\nedition=\"2024\"\n[workspace]\n").unwrap();
        fs::write(
            tools.join("Cargo.lock"),
            "version=4\n[[package]]\nname=\"incident-recovery-consumer\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            tools.join("src/main.rs"),
            "fn main(){panic!(\"consumer ran after failed import\")}",
        )
        .unwrap();
        let fixture = root.join("tests/fixtures/logical-v1.bin");
        fs::create_dir_all(fixture.parent().unwrap()).unwrap();
        fs::write(&fixture, FIXTURE).unwrap();
        let output = root.join("rehearsal");
        fs::write(root.join("import"), "echo 'import refused' >&2; exit 1").unwrap();
        let opts = Options {
            output: output.clone(),
            artifact_source: head.clone(),
            admin: "/bin/sh".into(),
            coordinator: "/bin/sh".into(),
        };
        let error = run(&context, opts).unwrap_err();
        assert!(error.to_string().contains("fixture-import"), "{error}");
        let evidence = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(evidence["passed"], false);
        assert_eq!(evidence["declared_artifact_source"], head);
        assert_eq!(evidence["fixture_sha256"], sha(&fixture).unwrap());
        for name in ["admin", "consumer", "coordinator"] {
            assert_eq!(
                evidence[name]["sha256"],
                sha(&output.join("binaries").join(name)).unwrap()
            );
        }
        assert_eq!(
            evidence["commands"].as_array().unwrap().last().unwrap()["name"],
            "fixture-import"
        );
        assert!(evidence.get("physical").is_none());
        assert!(!output.join("original.wdb").exists());
    }
}
