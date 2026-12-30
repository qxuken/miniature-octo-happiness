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
    #[test]
    fn handoff_replays_both_journals_and_preserves_the_stale_precondition() {
        let tmp =
            crate::support::Scratch::new(&std::env::temp_dir(), "handoff-transcript").unwrap();
        let root = tmp.path();
        let context = Run::new(root.into());
        let mut c =
            Campaign::detached(&context, &root.join("output"), "handoff transcripts").unwrap();
        // A file identifies the simulated server. No socket is bound and the
        // ready process has its own short lifetime even on interrupted trials.
        for (verb, body) in [
            (
                "serve-sequenced",
                r#"echo "$1" > active
echo "ready 127.0.0.1:6543"
exec /bin/sleep 6"#,
            ),
            ("init-sequenced", r#"echo '3 0' > "$1""#),
            ("backup", r#"/bin/cp "$1" "$2""#),
            ("restore", r#"test ! -e "$2"; /bin/cp "$1" "$2""#),
            ("check", r#"test -s "$1""#),
            (
                "journals",
                r#"read revision value < "$2"
read slot0 ack0 < "$3"
read slot1 ack1 < "$4"
if test "$ack1" != "$revision" || test "$ack0" != "$((revision-1))";then
    echo 'journal revision mismatch' >&2;exit 101
fi
echo "coordinator $revision $value journals 2 slots $slot0 $slot1""#,
            ),
            (
                "journal",
                r#"case "$1" in
init) echo "$4 0" > "$2";exit 0;;
status) /bin/cat "$2";exit 0;;
resume) read slot ack < "$2"; echo "committed $ack";exit 0;;
esac
read server < active
read revision value < "$server"
read slot ack < "$2"
case "$1" in
set)
    if test "$revision" != "$4";then echo "conflict $revision $value"; exit 0;fi
    next=$((revision+1))
    echo "$next $5" > "$server"
    echo "$slot $next" > "$2"
    echo "committed $next";;
check)
    case "$server:$5" in
        *restored.wdb:*handoff-old.secret) echo Unauthorized >&2; exit 1;;
    esac
    if test "$revision" -lt "$ack";then echo "behind $revision $value" >&2;exit 1;fi
    if test "$ack" = 0;then echo "receipt-mismatch $revision $value" >&2;exit 1;fi
    echo "aligned $revision $value";;
*) exit 2;;
esac"#,
            ),
        ] {
            fs::write(root.join(verb), format!("set -eu\n{body}\n")).unwrap();
        }
        let binaries = Binaries {
            admin: "/bin/sh".into(),
            coordinator: "/bin/sh".into(),
            consumer: "/bin/sh".into(),
        };
        let result = Drill {
            c: &mut c,
            binaries: &binaries,
        }
        .handoff();
        assert!(result.is_ok(), "{result:?}");
        let actual = &c.evidence["coordinator_handoff"];
        assert_eq!(
            actual["checkpoint"]["journal_statuses"],
            json!(["0 4", "1023 5"])
        );
        assert_eq!(
            actual["continued"]["receipts"],
            json!([[2, 5, 99, 6], [2, 6, 111, 7]])
        );
        assert_eq!(actual["offline_local_acknowledgments"], json!([6, 7]));
        assert_eq!(
            actual["checkpoint"],
            crate::delivery::read_json(&c.output.join("handoff-checkpoint.json")).unwrap()
        );
        for (name, expected) in [
            ("original.wdb", "5 77"),
            ("backup-server.wdb", "5 77"),
            ("stale-restored.wdb", "3 0"),
            ("restored.wdb", "7 111"),
            ("journal-0.wdb", "0 4"),
            ("journal-1023.wdb", "1023 5"),
            ("restored-0.wdb", "0 6"),
            ("restored-1023.wdb", "1023 7"),
            ("stale-precondition.stdout.log", "conflict 6 99"),
            ("mixed-set.stderr.log", "receipt-mismatch 5 77"),
        ] {
            assert_eq!(
                fs::read_to_string(c.output.join(format!("handoff-{name}")))
                    .unwrap()
                    .trim(),
                expected,
                "{name}"
            );
        }
    }
}

// A stateful file transcript for the combined run. Prior subprocess tests
// still use their real supervision, reporting and bounded readiness paths.
#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use std::{ffi::OsString, net::SocketAddr};

    fn pair(path: &str) -> Result<(u64, u64)> {
        let bytes = fs::read_to_string(path)?;
        let (a, b) = bytes
            .split_once(' ')
            .ok_or_else(|| anyhow::anyhow!("invalid simulated journal"))?;
        Ok((a.parse()?, b.parse()?))
    }

    impl Campaign<'_> {
        fn scripted(&self) -> bool {
            self.run.root.join("offline-drill.fixture").is_file()
        }
        pub(super) fn recovery<T>(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            limits: (Duration, f64),
            wait: bool,
            body: impl FnOnce(&mut Self, SocketAddr) -> Result<T>,
        ) -> Result<T> {
            if !self.scripted() {
                return self.loopback(args, label, limits, wait, body);
            }
            ensure!(
                args[1] == "serve-sequenced"
                    && Path::new(&args[2]).is_file()
                    && Path::new(&args[5]).is_file()
            );
            self.evidence["offline_service"] =
                json!({"database":args[2].to_str(),"secret":args[5].to_str()});
            let result = body(self, SocketAddr::from(([127, 0, 0, 1], 6543)));
            self.evidence["offline_service"] = serde_json::Value::Null;
            result
        }
        pub(super) fn consult(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String> {
            if !self.scripted() {
                return self.command(args, label, expected, timeout);
            }
            self.rehearse(args, label, 0)
        }
        pub(super) fn rejected(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            code: i32,
            timeout: f64,
        ) -> Result<String> {
            if !self.scripted() {
                return self.command_exit(args, label, code, timeout);
            }
            self.rehearse(args, label, code)
        }
        fn rehearse(&self, args: Vec<OsString>, label: &str, expected: i32) -> Result<String> {
            let call = args
                .iter()
                .skip(1)
                .map(|v| v.to_str().unwrap())
                .collect::<Vec<_>>();
            let active = &self.evidence["offline_service"];
            let database = || active["database"].as_str().unwrap();
            let mut reply = String::new();
            let mut error = String::new();
            let mut code = 1;
            match call.as_slice() {
                ["import", src, dst] => {
                    if fs::read(src)? == FIXTURE {
                        fs::write(dst, "current 4 21 retained 1 2 11")?;
                    } else {
                        error = "Corrupt".into();
                    }
                }
                ["check" | "restore", src, ..] if src.ends_with("/damaged.wdb") => {
                    error = "UnsupportedFormat".into()
                }
                ["check", src] => {
                    ensure!(fs::metadata(src)?.len() > 0);
                    reply =
                        "format 2 revision 4 data 4 witnessed true\nretained 1 revision 2 data 2"
                            .into();
                }
                ["backup" | "restore", src, dst] => {
                    if Path::new(dst).exists() {
                        error = "AlreadyExists".into();
                    } else {
                        fs::copy(src, dst)?;
                    }
                }
                ["export", _, dst] => fs::write(dst, FIXTURE)?,
                [file] => reply = fs::read_to_string(file)?,
                ["init-sequenced", file] => fs::write(file, "3 0")?,
                ["journal", "init", file, _, slot, ..] => fs::write(file, format!("{slot} 0"))?,
                ["journal", "status", file] => {
                    let (slot, rev) = pair(file)?;
                    reply = if file.contains("/handoff-") {
                        format!("{slot} {rev}")
                    } else {
                        format!("receipt 1 3 42 {rev}")
                    };
                }
                ["journal", "resume", file, ..] => reply = format!("committed {}", pair(file)?.1),
                ["journal", "set", file, _, expected, next, ..] => {
                    let db = database();
                    let (rev, value) = pair(db)?;
                    if rev != expected.parse::<u64>()? {
                        reply = format!("conflict {rev} {value}");
                    } else {
                        let (slot, _) = pair(file)?;
                        fs::write(db, format!("{} {next}", rev + 1))?;
                        fs::write(file, format!("{slot} {}", rev + 1))?;
                        reply = format!("committed {}", rev + 1);
                    }
                }
                ["journal", "check", file, _, "--secret-file", credential] => {
                    let (rev, value) = pair(database())?;
                    let (_, ack) = pair(file)?;
                    if active["secret"] != *credential {
                        error = "Unauthorized".into();
                    } else if ack > rev {
                        error = format!("behind {rev} {value}");
                    } else if ack == 0 {
                        error = format!("receipt-mismatch {rev} {value}");
                    } else {
                        reply = format!("aligned {rev} {value}");
                    }
                }
                ["journals", _, db, left, right] => {
                    let (rev, value) = pair(db)?;
                    let (a, x) = pair(left)?;
                    let (b, y) = pair(right)?;
                    if x + 1 != rev || y != rev {
                        code = 101;
                        error = "journal revision mismatch".into();
                    } else {
                        reply = format!("coordinator {rev} {value} journals 2 slots {a} {b}");
                    }
                }
                _ => anyhow::bail!("unexpected transcript command {label}"),
            }
            let observed = if error.is_empty() { 0 } else { code };
            ensure!(
                observed == expected,
                "{label}: expected {expected}, observed {observed}"
            );
            // Inject drift after the final read-only operation for the member
            // in question, using only the disposable transcript's files.
            if matches!(label, "handoff-local-ack-1" | "handoff-offline-ack-1") {
                let marker = fs::read_to_string(self.run.root.join("offline-drill.fixture"))?;
                let file = match (label, marker.as_str()) {
                    ("handoff-local-ack-1", "restored") => Some("handoff-restored-0.wdb"),
                    ("handoff-offline-ack-1", "stale") => Some("handoff-stale-backup.wdb"),
                    ("handoff-offline-ack-1", "binary") => Some("binaries/admin"),
                    ("handoff-local-ack-1", "second-restored") => Some("handoff-restored-1023.wdb"),
                    ("handoff-offline-ack-1", "second-binary") => Some("binaries/coordinator"),
                    ("handoff-offline-ack-1", "second-stale") => {
                        Some("handoff-stale-journal-backup.wdb")
                    }
                    ("handoff-offline-ack-1", "original-journal") => Some("handoff-journal-0.wdb"),
                    _ => None,
                };
                if let Some(file) = file {
                    fs::write(self.output.join(file), "changed")?;
                }
            }
            fs::write(self.output.join(stderr_name(label)), &error)?;
            fs::write(self.output.join(format!("{label}.stdout.log")), &reply)?;
            Ok(reply)
        }
    }

    #[test]
    fn offline_combined_drill_keeps_receipts_and_retires_temporary_files() -> Result<()> {
        drill("transcript")
    }
    #[test]
    fn offline_handoff_rechecks_the_other_slot_and_selected_executable() -> Result<()> {
        drill("transcript")?;
        for marker in [
            "second-binary",
            "second-restored",
            "second-stale",
            "original-journal",
        ] {
            drill(marker)?;
        }
        Ok(())
    }

    #[test]
    fn offline_drill_rejects_modified_backup_journal_and_executable() -> Result<()> {
        for marker in ["stale", "restored", "binary"] {
            drill(marker)?;
        }
        Ok(())
    }

    fn drill(marker: &str) -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "incident-check")?;
        let root = tmp.path();
        let context = crate::serialization_scale::offline_tools::setup(
            root,
            r#"
if test "$1" = -V; then echo fixture;exit 0;fi
test "$1" = build
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/debug"
echo inert > "$2/debug/incident-recovery-consumer"
"#,
        );
        fs::write(root.join("offline-drill.fixture"), marker)?;
        fs::create_dir_all(root.join("tests/fixtures"))?;
        fs::write(root.join("tests/fixtures/logical-v1.bin"), FIXTURE)?;
        fs::create_dir_all(root.join("tools/incident-recovery"))?;
        fs::write(root.join("tools/incident-recovery/Cargo.lock"), "fixture")?;
        let output = root.join("recovery");
        let admin = root.join("admin");
        let coordinator = root.join("coordinator");
        fs::write(&admin, "admin")?;
        fs::write(&coordinator, "coordinator")?;
        let result = run(
            &context,
            Options {
                output: output.clone(),
                admin,
                coordinator,
                artifact_source: "1".repeat(40),
            },
        );
        if marker != "transcript" {
            let reason = match marker {
                "stale" => format!(
                    "preserved bytes changed: {}",
                    output.join("handoff-stale-backup.wdb").display()
                ),
                "restored" => format!(
                    "preserved bytes changed: {}",
                    output.join("handoff-restored-0.wdb").display()
                ),
                "binary" | "second-binary" => {
                    "incident executable changed during qualification".to_owned()
                }
                "second-restored" | "second-stale" | "original-journal" => {
                    let expected = match marker {
                        "second-restored" => "handoff-restored-1023.wdb",
                        "second-stale" => "handoff-stale-journal-backup.wdb",
                        _ => "handoff-journal-0.wdb",
                    };
                    format!(
                        "preserved bytes changed: {}",
                        output.join(expected).display()
                    )
                }
                _ => unreachable!(),
            };
            assert_eq!(result.err().map(|e| e.to_string()), Some(reason.clone()));
            let evidence = crate::delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(evidence["passed"], false);
            assert_eq!(evidence["error"], reason);
            return Ok(());
        }
        assert_eq!(result.as_ref().err().map(ToString::to_string), None);
        let evidence = crate::delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(evidence["passed"], true);
        assert_eq!(evidence["selected_binaries_unchanged"], true);
        assert_eq!(evidence["physical"]["retained"]["revision"], 2);
        assert_eq!(
            evidence["coordinator_reconciliation"]["checkpoint_status"],
            "receipt 1 3 42 4"
        );
        assert_eq!(
            evidence["coordinator_handoff"]["offline_local_acknowledgments"],
            json!([6, 7])
        );
        for (i, slot) in [0, 1023].into_iter().enumerate() {
            for (label, expected) in [
                ("write", format!("committed {}", 4 + i)),
                ("status", format!("{slot} {}", 4 + i)),
                ("checkpoint", "aligned 5 77".to_owned()),
                ("restored-status", format!("{slot} {}", 4 + i)),
                ("restored-check", "aligned 5 77".to_owned()),
                ("local-ack", format!("committed {}", 4 + i)),
                ("final-check", "aligned 7 111".to_owned()),
                ("offline-ack", format!("committed {}", 6 + i)),
            ] {
                let log = output.join(format!("handoff-{label}-{i}.stdout.log"));
                assert_eq!(fs::read_to_string(&log).ok(), Some(expected), "{log:?}");
            }
            for (label, expected) in [
                ("stale-check", "behind 3 0"),
                ("old-credential", "Unauthorized"),
            ] {
                let log = output.join(format!("handoff-{label}-{i}.stderr.log"));
                assert_eq!(
                    fs::read_to_string(&log).ok().as_deref(),
                    Some(expected),
                    "{log:?}"
                );
            }
        }
        assert_eq!(fs::read(output.join("handoff-restored.wdb"))?, b"7 111");
        assert_eq!(fs::read(output.join("coordinator-restored.wdb"))?, b"5 99");
        for name in [
            "synthetic.secret",
            "handoff-old.secret",
            "handoff-new.secret",
        ] {
            assert!(!output.join(name).try_exists()?);
        }
        for name in ["admin", "coordinator", "consumer"] {
            let copy = output.join("binaries").join(name);
            assert!(copy.is_file());
            assert_eq!(evidence[name]["sha256"], sha(&copy)?);
        }
        Ok(())
    }

    #[test]
    fn windows_controller_requires_the_scratch_source_to_be_read_only() -> Result<()> {
        let dir = crate::support::Scratch::new(&std::env::temp_dir(), "source-attribute")?;
        let file = dir.path().join("original");
        crate::support::windows_controller(|| -> Result<()> {
            let missing = protect_source(&file)
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind());
            assert_eq!(missing, Some(std::io::ErrorKind::NotFound));
            fs::write(&file, b"original")?;
            assert!(!fs::metadata(&file)?.permissions().readonly());
            assert!(protect_source(&file).is_ok());
            assert!(fs::metadata(&file)?.permissions().readonly());
            assert_eq!(fs::read(&file)?, b"original");
            Ok(())
        })
    }
}

#[cfg(all(test, unix))]
use crate::support::win;

// Do not depend on the test user's permission overrides. The Windows open
// transcript denies writes only after the real scratch file is read-only.
#[cfg(all(test, unix))]
fn open_for_write(file: &Path) -> std::io::Result<()> {
    if fs::metadata(file)?.permissions().readonly() {
        Err(std::io::ErrorKind::PermissionDenied.into())
    } else {
        Ok(())
    }
}
