#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn dry_plan_and_cleanup_agree_on_cache_files_nested_builds_and_proofs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "cleanup-layout")?;
        let root = tmp.path();
        let executable = root.join("target/xtask/driver");
        let tracked = "Cargo.toml\0app/Cargo.toml\0sub/Cargo.toml\0";
        let outputs = [
            "app/target",
            "target/.rustc_info.json",
            "target/debug",
            "target/release",
            "target/CACHEDIR.TAG",
        ];
        for file in [
            "target/.rustc_info.json",
            "target/CACHEDIR.TAG",
            "target/xtask/driver",
            "target/proof/receipt",
            "target/debug/obj",
            "target/release/obj",
            "app/target/obj",
            "app/Cargo.toml",
            "sub/Cargo.toml",
        ] {
            let p = root.join(file);
            fs::create_dir_all(p.parent().unwrap())?;
            fs::write(p, file)?;
        }
        let mut expected = outputs.map(|name| root.join(name));
        expected.sort();
        assert_eq!(plan(root, tracked, false, &executable)?, expected);
        run(root, tracked, false, true, &executable)?;
        assert!(expected.iter().all(|p| p.exists()));
        let cleanup = run(root, tracked, false, false, &executable);
        assert_eq!(cleanup.err().map(|e| e.to_string()), None);
        assert!(expected.iter().all(|p| !p.exists()));
        assert!(plan(root, tracked, false, &executable)?.is_empty());
        assert_eq!(
            plan(root, tracked, true, &executable)?,
            [root.join("target/proof")]
        );
        run(root, tracked, true, false, &executable)?;
        assert!(!root.join("target/proof").exists());
        assert_eq!(fs::read_to_string(executable)?, "target/xtask/driver");
        assert_eq!(
            fs::read_to_string(root.join("app/Cargo.toml"))?,
            "app/Cargo.toml"
        );
        Ok(())
    }
    #[test]
    fn cleanup_requires_owned_directory_ancestors_even_for_an_empty_plan() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "cleanup-empty")?;
        let root = tmp.path();
        let task = root.join("bin/xtask");
        assert!(no_symlinks(root, root)?);
        assert!(no_symlinks(root, root.parent().unwrap()).is_err());
        assert!(plan(root, "", true, &task)?.is_empty());
        run(root, "", false, false, &task)?;
        fs::write(root.join("target"), "ordinary file")?;
        assert!(plan(root, "", false, &task).is_err());
        assert!(no_symlinks(root, &root.join("target/debug")).is_err());
        assert_eq!(fs::read_to_string(root.join("target"))?, "ordinary file");
        Ok(())
    }

    #[test]
    fn all_candidates_must_be_disjoint_from_the_running_executable_and_tracked_files() -> Result<()>
    {
        let tmp = Scratch::new(&std::env::temp_dir(), "cleanup-overlap")?;
        let root = tmp.path();
        let debug = root.join("target/debug");
        let release = root.join("target/release");
        fs::create_dir_all(&debug)?;
        fs::create_dir(&release)?;
        let safe = root.join("target/xtask/driver");
        assert_eq!(plan(root, "", false, &safe)?, [debug, release.clone()]);
        for (tracked, task, reason) in [
            (
                "target/release/keep.rs",
                safe,
                "tracked source in cleanup path",
            ),
            (
                "",
                release.join("driver"),
                "cleanup would remove the running task or repository",
            ),
        ] {
            let result = plan(root, tracked, false, &task);
            assert_eq!(
                result.err().map(|e| e.to_string()),
                Some(format!("{reason}: {}", release.display()))
            );
        }
        Ok(())
    }
}
