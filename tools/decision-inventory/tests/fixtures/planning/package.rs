#[cfg(all(test, unix))]
mod tests_planning {
    use super::*;

    #[test]
    fn failed_private_build_records_input_identity_and_refuses_overwrite() {
        let tmp = Scratch::new(&std::env::temp_dir(), "private-input").unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let mut runner = Run::new(root.to_owned());
        runner.env.insert(path("CARGO_NET_OFFLINE"), path("true"));
        runner
            .env
            .insert(path("CARGO_HOME"), path(root.join("cache")));

        runner
            .env
            .insert(path("CARGO_TARGET_DIR"), path(root.join("target")));
        fs::create_dir(root.join("src")).unwrap();
        fs::create_dir(root.join("include")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            r#"[package]
name="weekend-db"
version="1.0.0"
edition="2024"
license="MIT OR Apache-2.0"
publish=false
[features]
replication=[]
[lib]
crate-type=["cdylib"]
[workspace]
"#,
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname = \"weekend-db\"\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "#[unsafe(no_mangle)] pub static wdb_fixture:u8=1;",
        )
        .unwrap();
        fs::write(root.join("include/weekend_db.h"), "void wdb_absent(void);").unwrap();
        for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
            fs::write(root.join(name), name).unwrap();
        }

        runner.status(&cmd(["git", "init", "-q"])).unwrap();
        runner.status(&cmd(["git", "add", "-f", "."])).unwrap();
        runner
            .status(&cmd([
                "git",
                "-c",
                "user.email=fixture@localhost",
                "-c",
                "user.name=Fixture",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "fixture",
            ]))
            .unwrap();
        let revision = runner.capture(&cmd(["git", "rev-parse", "HEAD"])).unwrap();
        fs::write(root.join("untracked"), "local input").unwrap();
        let output = root.join("package");
        let args = |dirty| Options {
            output: output.clone(),
            features: "replication".into(),
            odin: false,
            dirty,
            source: false,
            isolated: false,
            image: String::new(),
        };
        assert!(run(&mut runner, args(false)).is_err());
        assert!(!output.exists());
        // A dependency-free cdylib deliberately disagrees with its header.
        assert!(run(&mut runner, args(true)).is_err());
        let manifest = fs::read(output.join("manifest.json")).unwrap();
        let info: Value = serde_json::from_slice(&manifest).unwrap();
        assert_eq!(info["source"], revision);
        assert_eq!(info["source_id"], format!("{revision}-dirty"));
        assert_eq!(info["verified"], false);
        assert_eq!(info["candidate_eligible"], false);
        assert_eq!(
            info["source_files_sha256"]["untracked"],
            sha(&root.join("untracked")).unwrap()
        );
        assert!(info["source_files_sha256"]["package/checks.log"].is_null());
        assert_eq!(
            info["sha256"]["checks.log"],
            sha(&output.join("checks.log")).unwrap()
        );

        assert!(
            info["failure"]
                .as_str()
                .unwrap()
                .contains("header/export mismatch"),
            "{}",
            info["failure"]
        );
        assert_eq!(info["cargo_feature_mask"], 1);
        assert_eq!(info["panic_strategy"], "unwind");
        assert!(
            fs::read_to_string(output.join("symbols.txt"))
                .unwrap()
                .contains("wdb_fixture")
        );

        let mut retry = Run::new(root.to_owned());
        assert!(run(&mut retry, args(true)).is_err());
        assert_eq!(fs::read(output.join("manifest.json")).unwrap(), manifest);
    }

    #[test]
    fn package_review_items_accumulate_without_reopening_a_failed_gate() {
        let mut summary = json!({});
        for ok in [true, false, true] {
            add_attribution(
                &mut summary,
                &json!({"attribution_inputs_complete":ok,"review_items":[ok]}),
            )
            .unwrap();
        }
        assert_eq!(summary["attribution_inputs_complete"], false);
        assert_eq!(
            summary["attribution_review_items"],
            json!([true, false, true])
        );
        for missing in [
            json!({"review_items":[]}),
            json!({"attribution_inputs_complete":true}),
        ] {
            assert!(add_attribution(&mut summary, &missing).is_err());
        }
        assert_eq!(
            strings(&json!(["one", "two words"])).unwrap(),
            cmd(["one", "two words"])
        );
        assert!(strings(&json!(["one", 42])).is_err());
        assert!(strings(&json!({})).is_err());
    }
}
