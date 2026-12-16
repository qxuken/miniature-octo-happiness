#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    #[test]
    fn equal_stream_ids_stop_the_reseed_before_init_and_clean_up_both_roles() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "backup-ids").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
test "$1" = build
while test "$1" != --target-dir; do shift; done
mkdir -p "$2/debug/examples"
cp "$FIXTURES/driver" "$2/debug/weekend-replicate"
cp "$FIXTURES/driver" "$2/debug/weekend-admin"
cp "$FIXTURES/driver" "$2/debug/examples/backup_oracle"
"#,
        );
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
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("tools/compatibility-driver.rs"), "fn main() {}").unwrap();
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
}
