#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    fn build_fixture(root: &Path) -> Run {
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("tools/compatibility-driver.rs"), "fn main() {}").unwrap();
        setup(
            root,
            r#"
test "$1" = build
while test "$1" != --target-dir; do shift; done
mkdir -p "$2/debug/examples"
cp "$FIXTURES/driver" "$2/debug/weekend-replicate"
cp "$FIXTURES/driver" "$2/debug/weekend-admin"
cp "$FIXTURES/driver" "$2/debug/examples/backup_oracle"
"#,
        )
    }

    #[test]
    fn equal_stream_ids_stop_the_reseed_before_init_and_clean_up_both_roles() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "backup-ids").unwrap();
        let root = tmp.path();
        let context = build_fixture(root);
        let bin = root.join("transcripts");
        script(
            &bin.join("driver"),
            r#"
case "$1" in
keygen) mkdir "$2"; echo fixture > "$2/key.der";;
write) echo original > "$2";;
*) exit 1;;
esac
"#,
        );
        script(
            &bin.join("openssl"),
            "echo 11111111111111111111111111111111",
        );
        let output = root.join("result");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                source: "HEAD".into(),
            },
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            "invalid fresh stream identities"
        );
        let receipt = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(receipt["verified"], false);
        assert_eq!(receipt["private_credentials_retained"], false);
        for path in [
            "primary-credentials/key.der",
            "follower-credentials/key.der",
            "old-follower",
        ] {
            assert!(!output.join(path).exists());
        }
        assert_eq!(
            fs::read_to_string(output.join("original-primary.wdb")).unwrap(),
            "original\n"
        );
    }

    fn replies(root: &Path) -> String {
        let bin = root.join("transcripts");
        let old = "1".repeat(32);
        let new = "2".repeat(32);
        let identity = "3".repeat(32);
        script(
            &bin.join("openssl"),
            &format!(
                r#"
if test -e "$FIXTURES/allocated";then echo {new}; else echo first > "$FIXTURES/allocated";echo {old};fi
"#
            ),
        );
        let original = bin.join("source");
        fs::write(&original, b"image").unwrap();
        let digest = sha(&original).unwrap();
        // The listener is a finite readiness transcript. Client and server
        // exchange their synthetic state via a file and never bind a socket.
        for (phase, command) in [
            ("keygen", r#"mkdir "$1";printf fixture > "$1/key.der""#),
            ("write", r#"printf image > "$1""#),
            ("read", r#"/usr/bin/cmp "$1" "$FIXTURES/source""#),
            ("check", r#"test -s "$1""#),
            ("backup", r#"/bin/cp "$1" "$2""#),
            (
                "restore",
                r#"if test -e "$2";then echo AlreadyExists >&2;exit 1;fi
/bin/cp "$1" "$2""#,
            ),
            ("follower-init", r#"echo "$2" > "$1/enrolled""#),
            (
                "serve",
                r#"echo "$1" > "$FIXTURES/receiver"
echo "ready 127.0.0.1:6543"
exec /bin/sleep 0.5"#,
            ),
            (
                "ship",
                r#"echo "local captured_revision=4 stream=$2"
read dir < "$FIXTURES/receiver"
read enrolled < "$dir/enrolled"
if test "$2" != "$enrolled"; then echo ForeignStore >&2; exit 1;fi
/bin/cp "$1" "$3"
/bin/cp "$3" "$dir/replica-0.wdb"
echo "follower durable_revision=4 stream=$2 digest=$DIGEST""#,
            ),
            (
                "status",
                r#"read enrolled < "$1/enrolled"
if test "$2" != "$enrolled";then echo ForeignStore >&2;exit 1;fi
echo 'requires_recovery=false selected_slot=Some(0)'
echo "follower durable_revision=4 stream=$2 digest=$DIGEST""#,
            ),
        ] {
            fs::write(root.join(phase), format!("set -eu\n{command}\n")).unwrap();
        }
        fs::write(
            root.join("describe"),
            format!("echo file_identity={identity}"),
        )
        .unwrap();
        digest
    }

    #[test]
    fn reseed_requires_an_independent_stream_and_keeps_the_old_receipt_and_bytes() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "reseed-protocol").unwrap();
        let root = temp.path();
        let context = setup(root, "exit 1");
        let mut c = Campaign::detached(&context, &root.join("proof"), "reseed transcript").unwrap();
        let old = "1".repeat(32);
        let new = "2".repeat(32);
        let identity = "3".repeat(32);
        let digest = replies(root);
        c.env.insert("DIGEST".into(), digest.clone().into());
        let programs = Programs {
            cli: "/bin/sh".into(),
            admin: "/bin/sh".into(),
            oracle: "/bin/sh".into(),
        };
        let result = qualify(
            &mut c,
            &programs,
            &root.join("client"),
            &root.join("server"),
        );
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            c.evidence["old_receipt"],
            json!({"revision":4,"stream":old,"digest":digest})
        );
        assert_eq!(
            c.evidence["new_receipt"],
            json!({"revision":4,"stream":new,"digest":digest})
        );
        assert_eq!(c.evidence["file_identity"], identity);
        assert_eq!(c.evidence["wrong_enrollment_rejected_unchanged"], true);
        assert_eq!(c.evidence["backup_sha256"], digest);
        assert_eq!(c.evidence["restored_sha256"], digest);
        for dir in ["old-follower", "new-follower"] {
            assert_eq!(
                fs::read(c.output.join(dir).join("replica-0.wdb")).unwrap(),
                b"image"
            );
        }
        let refused = fs::read_to_string(c.output.join("reject-upload-ship.stdout.log")).unwrap();
        assert!(refused.starts_with("local captured_revision=4 "));
        assert!(!refused.contains(RECEIPT));
        assert!(!c.output.join("rejected-export.wdb").exists());
        let commands = c.evidence["commands"].as_array().unwrap();
        for label in [
            "check-backup",
            "oracle-backup",
            "check-restored",
            "oracle-restored",
        ] {
            assert_eq!(
                commands.iter().filter(|row| row["name"] == label).count(),
                1
            );
        }
    }

    #[test]
    fn verified_reseed_rechecks_copied_programs_and_retires_credentials() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "reseed-worker").unwrap();
        let root = temp.path();
        let mut context = build_fixture(root);
        let digest = replies(root);
        context.env.insert("DIGEST".into(), digest.clone().into());
        let driver = root.join("transcripts/driver");
        script(
            &driver,
            r#"
case "$1" in
keygen|describe|write|read|check|backup|restore|follower-init|serve|ship|status)
    phase=$1
    shift
    exec /bin/sh "$FIXTURES/../$phase" "$@" ;;
*) exit 2 ;;
esac
"#,
        );
        let expected = sha(&driver).unwrap();
        let output = root.join("result");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                source: "HEAD".into(),
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let evidence = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(evidence["verified"], true);
        assert_eq!(evidence["private_credentials_retained"], false);
        assert_eq!(evidence["new_receipt"]["digest"], digest);
        for executable in ["cli", "admin", "oracle"] {
            assert_eq!(evidence["binary_sha256"][executable], expected);
            assert_eq!(sha(&output.join(executable)).unwrap(), expected);
        }
        for dir in ["primary-credentials", "follower-credentials"] {
            assert!(output.join(dir).is_dir());
            assert!(!output.join(dir).join("key.der").exists());
        }
    }
}
