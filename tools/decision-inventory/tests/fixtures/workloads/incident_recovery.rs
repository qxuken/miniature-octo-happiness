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
}
