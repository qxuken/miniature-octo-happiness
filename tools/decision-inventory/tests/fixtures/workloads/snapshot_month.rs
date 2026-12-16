#[cfg(all(test, target_os = "macos"))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn changed_copy_blocks_the_month_after_seed_and_retires_local_state() {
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
run|volume|rm|ps) exit 0 ;;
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
        let output = root.join("out");
        let err = run(
            &context,
            Options {
                output: output.clone(),
                image: format!("sha256:{}", "a".repeat(64)),
                source: "HEAD".into(),
            },
        )
        .unwrap_err();
        assert_eq!(err.to_string(), "Linux retained executable mismatch");
        let report = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], false);
        assert_eq!(report["docker"]["cleanup_verified"], true);
        assert_eq!(report["file_identity"], "1".repeat(32));
        assert!(!output.join("client-credentials/key.der").exists());
        assert_eq!(fs::read(output.join("primary.wdb")).unwrap(), b"source");
    }
}
