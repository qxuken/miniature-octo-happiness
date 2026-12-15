#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn frozen_consumers_require_all_three_unchanged_inputs() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "consumers")?;
        let root = temp.path();
        fs::create_dir_all(root.join("rust/src"))?;
        fs::create_dir(root.join("odin"))?;
        for path in ["consumer.c", "odin/main.odin", "rust/src/main.rs"] {
            fs::write(root.join(path), path)?;
        }
        let frozen = source_files(root)?;
        assert_eq!(frozen.len(), 3);
        verify_frozen(root, &frozen)?;
        assert!(dep_files(root)?.is_empty());
        fs::write(root.join("rust/src/one.d"), "")?;
        fs::write(root.join("two.d"), "")?;
        let mut deps = dep_files(root)?;
        deps.sort();
        assert_eq!(deps, [root.join("rust/src/one.d"), root.join("two.d")]);
        fs::write(root.join("odin/main.odin"), "different")?;
        assert!(verify_frozen(root, &frozen).is_err());
        fs::remove_file(root.join("consumer.c"))?;
        assert!(source_files(root).is_err());
        assert!(verify_frozen(root, &BTreeMap::from([("../input".into(), "bad".into())])).is_err());
        Ok(())
    }

    #[test]
    fn trace_environment_retains_only_expected_toolchain_inputs() {
        let mut input = BTreeMap::new();
        for key in [
            "RUSTUP_HOME",
            "RUSTUP_TOOLCHAIN",
            "RUSTC",
            "RUSTFLAGS",
            "CARGO_BUILD_RUSTFLAGS",
            "CARGO_PROFILE_DEV_DEBUG",
            "CARGO_TARGET_DIR",
            "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_INCREMENTAL",
            "LLVM_PROFILE_FILE",
            "PATH",
        ] {
            input.insert(OsString::from(key), OsString::from("original"));
        }
        let expected = BTreeMap::from([
            ("RUSTUP_HOME".into(), "original".into()),
            ("RUSTUP_TOOLCHAIN".into(), "original".into()),
            ("PATH".into(), "original".into()),
            ("CARGO_NET_OFFLINE".into(), "true".into()),
            ("CARGO_INCREMENTAL".into(), "0".into()),
            ("WEEKEND_DB_SOURCE_ID".into(), "fixture".into()),
        ]);
        assert_eq!(clean_env(&input, "fixture"), expected);
    }
}
