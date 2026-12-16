#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    #[test]
    fn copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation() {
        let dir = Scratch::new(&env::temp_dir(), "source-copy").unwrap();
        let root = dir.path().join("tree");
        let dest = dir.path().join("copy");
        fs::create_dir_all(root.join("nested")).unwrap();
        for file in ["manifest.json", "nested/one", "nested/two"] {
            fs::write(root.join(file), file).unwrap();
        }
        copy_qualification_tree(&root, &dest).unwrap();
        assert_eq!(fs::read(dest.join("nested/one")).unwrap(), b"nested/one");
        assert_eq!(fs::read(dest.join("nested/two")).unwrap(), b"nested/two");
        assert_eq!(
            fs::read(dest.join("manifest.json")).unwrap(),
            b"manifest.json"
        );
        let hashed = hash_tree(&dest).unwrap();
        assert_eq!(hashed.len(), 2);
        assert!(!hashed.contains_key("manifest.json"));
        assert!(copy_qualification_tree(&root, &dest).is_err());
        let refused = dir.path().join("refused");
        std::os::unix::fs::symlink("two", root.join("nested/link")).unwrap();
        assert!(hash_tree(&root).is_err());
        assert!(copy_qualification_tree(&root, &refused).is_err());
        assert!(!refused.exists());
        assert_eq!(
            qualification_inventory(&root, &["nested"]).unwrap().len(),
            1
        );
    }
    #[test]
    fn private_output_stays_out_of_the_public_command_log() {
        let temp = Scratch::new(&env::temp_dir(), "capture-contract").unwrap();
        let root = temp.path();
        let mut run = Run::new(root.to_owned());
        run.env.clear();
        run.log_dir = Some(root.to_owned());
        let echo = |text: &str| cmd(["/bin/sh", "-c", text]);
        assert!(run.capture(&[]).is_err());
        assert_eq!(run.capture(&echo("printf 'public\\n'")).unwrap(), "public");
        assert_eq!(
            run.capture_private(&echo("printf internal")).unwrap(),
            b"internal"
        );
        assert!(run.capture_private(&echo("exit 2")).is_err());
        // A change bypassing the log can send the child output to the
        // harness. Keep the test verdict on a separate line in that case.
        run.status_in(&echo("printf 'item\\n'"), root).unwrap();
        assert!(run.status(&echo("exit 3")).is_err());
        assert_eq!(
            run.bounded_capture(&echo("printf bound"), 5.).unwrap(),
            "bound"
        );
        assert!(run.bounded_capture(&echo("exit 4"), 5.).is_err());
        assert_eq!(
            fs::read(root.join("checks.log")).unwrap(),
            b"public\nitem\nbound"
        );
        assert_eq!(run.commands.len(), 7);
    }
    #[test]
    fn platform_names_and_build_paths_are_independent_of_host_defaults() {
        for (p, name) in [
            (Platform::Mac, "libweekend_db.dylib"),
            (Platform::Linux, "libweekend_db.so"),
            (Platform::Windows, "weekend_db.dll"),
            (Platform::Other, "libweekend_db.so"),
        ] {
            assert_eq!(p.library(), name);
        }
        let mut run = Run::new(PathBuf::from("/project"));
        run.env.clear();
        assert_eq!(run.target(), Path::new("/project/target"));
        run.env.insert(path("CARGO_TARGET_DIR"), path("build"));
        assert_eq!(run.target(), Path::new("/project/build"));
        run.env.insert(path("CARGO_TARGET_DIR"), path("/build"));
        assert_eq!(run.target(), Path::new("/build"));
        let remove = [
            "RUSTFLAGS",
            "CARGO_BUILD_JOBS",
            "CARGO_PROFILE_TEST_DEBUG",
            "LLVM_PROFILE_FILE",
        ];
        for name in remove
            .into_iter()
            .chain(["PATH", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"])
        {
            run.env.insert(path(name), path("sample"));
        }
        let clean = cargo_build_env(&run.env);
        assert_eq!(clean.len(), 4);
        for key in ["RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "PATH"] {
            assert_eq!(clean[OsStr::new(key)], "sample");
        }
        assert_eq!(clean[OsStr::new("CARGO_INCREMENTAL")], "0");
    }
}
