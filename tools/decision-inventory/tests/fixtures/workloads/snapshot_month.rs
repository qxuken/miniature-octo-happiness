#[cfg(all(test, target_os = "macos"))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    fn month_csv(digest: &str) -> String {
        let mut csv = HEADER.to_owned();
        for day in 1..=31 {
            let rev = if day == 31 { 93 } else { day * 3 + 2 };
            let lost = matches!(day, 7 | 14 | 21 | 28);
            let shipped = if lost { String::new() } else { rev.to_string() };
            let gap = i32::from(day != 31);
            csv.push_str(&format!(
                "\n{day},{},{rev},{shipped},{rev},{gap},4096,0,0,1,0,1,1,1,{digest}",
                rev + gap
            ));
        }
        csv
    }

    #[test]
    fn only_the_final_export_must_be_read_only() {
        let csv = month_csv(&"a".repeat(64)).replacen(",4096,0,0,1,0,", ",4096,7,0,1,0,", 1);
        assert!(observations(&csv).is_ok());
        let written = csv.replace("31,93,93,93,93,0,4096,0,", "31,93,93,93,93,0,4096,7,");
        assert_eq!(
            observations(&written).unwrap_err().to_string(),
            "final shipment unexpectedly wrote the primary"
        );
    }

    #[test]
    fn changed_copy_blocks_the_month_after_seed_and_retires_local_state() {
        changed_copy(false);
    }
    #[test]
    fn changed_copy_and_failed_retirement_preserve_both_diagnostics() {
        changed_copy(true);
    }
    fn changed_copy(still_present: bool) {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "month-copy").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/release/examples"
cp "$FIXTURES/app" "$2/release/weekend-replicate"
cp "$FIXTURES/app" "$2/release/examples/live_month"
"#,
        );
        let bin = root.join("transcripts");
        script(
            &bin.join("app"),
            r#"
case "$1" in
keygen) mkdir "$2";echo placeholder > "$2/key.der" ;;
seed) printf source > "$2"; echo 11111111111111111111111111111111 ;;
*) exit 1 ;;
esac
"#,
        );
        script(
            &bin.join("docker"),
            r#"
case "$1" in
image) echo "$4" ;;
run|volume) exit 0 ;;
rm) echo "$3" > "$FIXTURES/removed" ;;
ps) if test -e "$FIXTURES/still-present";then cat "$FIXTURES/removed";fi ;;
cp) printf changed > "$3" ;;
exec)
  case "$3" in
    findmnt) echo 'ext4 fixture /data' ;;
    sha256sum) printf '%064d  %s\n' 1 "$4" ;;
    *) echo fixture ;;
  esac ;;
*) exit 1 ;;
esac
"#,
        );
        if still_present {
            fs::write(bin.join("still-present"), "").unwrap();
        }
        let output = root.join("out");
        let err = run(
            &context,
            Options {
                output: output.clone(),
                image: format!("sha256:{}", "a".repeat(64)),
                source: "HEAD".into(),
            },
        )
        .err()
        .map(|e| e.to_string());
        let message = if still_present {
            "Linux retained executable mismatch; private Docker resource still exists"
        } else {
            "Linux retained executable mismatch"
        };
        assert_eq!(err.as_deref(), Some(message));
        let report = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], false);
        assert_eq!(report["docker"]["cleanup_verified"], !still_present);
        assert_eq!(report["file_identity"], "1".repeat(32));
        assert!(!output.join("client-credentials/key.der").exists());
        assert_eq!(fs::read(output.join("primary.wdb")).unwrap(), b"source");
    }
    impl Campaign<'_> {
        pub(super) fn replay_ready<T, R>(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            _limits: (Duration, f64),
            wait: bool,
            parse: impl FnOnce(&str) -> Result<R>,
            action: impl FnOnce(&mut Self, R) -> Result<T>,
        ) -> Result<T> {
            ensure!(
                label == "linux-follower"
                    && wait
                    && args[4] == "serve"
                    && args.last().unwrap() == "63",
                "invalid month command"
            );
            self.evidence["offline_fixture"] = json!(true);
            let ready = parse("ready 0.0.0.0:43183")?;
            action(self, ready)
        }
    }
    #[test]
    fn offline_month_checks_reopened_receipt_and_exact_selected_image() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "month-receipt")?;
        let root = tmp.path();
        let context = setup(
            root,
            r#"
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/release/examples"
cp "$FIXTURES/app" "$2/release/weekend-replicate"
cp "$FIXTURES/app" "$2/release/examples/live_month"
"#,
        );
        let bin = root.join("transcripts");
        fs::write(bin.join("snapshot"), [b'x'; 4096])?;
        let digest = sha(&bin.join("snapshot"))?;
        fs::write(bin.join("hash"), &digest)?;
        let csv = month_csv(&digest);
        fs::write(bin.join("month"), &csv)?;
        script(
            &bin.join("app"),
            r#"
case "$1" in
keygen) mkdir "$2";echo placeholder > "$2/key.der";echo public > "$2/cert.der" ;;
seed) printf source > "$2"; echo 11111111111111111111111111111111 ;;
send) mkdir "$3"; cp "$FIXTURES/snapshot" "$3/snapshot-31.wdb";cat "$FIXTURES/month" ;;
*) exit 1 ;;
esac
"#,
        );
        script(
            &bin.join("docker"),
            r#"
hash=$(cat "$FIXTURES/hash")
case "$1" in
image) echo "$4" ;;
run|volume|rm|ps) exit 0 ;;
cp)
    case "$2" in
    *:/data/follower/replica-1.wdb|*:/data/build/*) cp "$FIXTURES/snapshot" "$3" ;;
    *:/data/server-credentials/cert.der) echo public > "$3" ;;
    */cert.der) test -s "$2" ;;
    *) exit 2 ;;
    esac ;;
exec)
    case "$3" in
    findmnt) echo 'ext4 fixture /data' ;;
    sha256sum) printf '%s  %s\n' "$hash" "$4" ;;
    /data/build/*)
       case "$4" in
       verify-follower) echo "reopened revision=93 retained=31 digest=$hash" ;;
       status) echo 'selected_slot=Some(1)';echo "follower durable_revision=93 stream=11111111111111111111111111111111 digest=$hash" ;;
       keygen|follower-init) exit 0 ;;
       *) exit 3 ;;
       esac ;;
    *) echo fixture ;;
    esac ;;
*) exit 1 ;;
esac
"#,
        );
        let output = root.join("out");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                image: format!("sha256:{}", "a".repeat(64)),
                source: "HEAD".into(),
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let evidence = crate::delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(evidence["offline_fixture"], true);
        for label in ["linux-cli-after", "linux-driver-after"] {
            let commands = evidence["commands"].as_array().unwrap();
            assert_eq!(
                commands.iter().filter(|row| row["name"] == label).count(),
                1
            );
        }
        assert_eq!(evidence["month"]["lost_reply_days"], json!([7, 14, 21, 28]));
        assert_eq!(evidence["reopened_receipt"]["revision"], 93);
        assert_eq!(evidence["reopened_receipt"]["digest"], digest);
        assert_eq!(evidence["selected_image_equals_export"], true);
        assert_eq!(evidence["docker"]["cleanup_verified"], true);
        assert!(!output.join("client-credentials/key.der").try_exists()?);
        assert_eq!(sha(&output.join("selected-follower.wdb"))?, digest);
        assert!(observations(&csv).is_ok());
        let writing = csv.replace("31,93,93,93,93,0,4096,0,", "31,93,93,93,93,0,4096,1,");
        assert_eq!(
            observations(&writing)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("final shipment unexpectedly wrote the primary")
        );
        Ok(())
    }
}
