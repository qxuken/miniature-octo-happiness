#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::symlink;

    #[test]
    fn local_packages_only_inherit_notices_inside_the_workspace() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "license-roots")?;
        let root = dunce::canonicalize(tmp.path())?;
        let work = root.join("work");
        let outside = root.join("external");
        let child = work.join("child");
        let destination = root.join("out");
        for dir in [&work, &outside, &child] {
            fs::create_dir(dir)?;
            fs::write(dir.join("LICENSE"), "terms")?;
        }
        symlink(&outside, child.join("NOTICE-dir"))?;
        symlink("LICENSE", child.join("COPYING"))?;
        symlink(outside.join("LICENSE"), child.join("NOTICE-file"))?;

        let inspect = |dir: &Path| {
            candidates(
                &json!({"manifest_path":dir.join("Cargo.toml")}),
                &work,
                &destination,
            )
        };
        for dir in [&outside, &work] {
            let (paths, problems) = inspect(dir)?;
            assert_eq!(paths, [(dir.join("LICENSE"), dir.clone())]);
            assert!(problems.is_empty());
        }
        let (paths, problems) = inspect(&child)?;
        assert_eq!(
            paths,
            [
                (work.join("LICENSE"), work.clone()),
                (child.join("COPYING"), child.clone()),
                (child.join("LICENSE"), child.clone())
            ]
        );
        assert_eq!(
            problems,
            ["notice path escapes its allowed root: NOTICE-file"]
        );
        Ok(())
    }

    #[test]
    fn attribution_uses_the_matching_version_and_rejects_a_foreign_stdlib_notice() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "versioned-license")?;
        let root = dunce::canonicalize(tmp.path())?;
        let local = root.join("pkg");
        let sys = root.join("sys");
        let copyright = sys.join("share/doc/rust/COPYRIGHT-library.html");
        fs::create_dir(&local)?;
        fs::create_dir_all(copyright.parent().unwrap())?;
        fs::write(local.join("Cargo.toml"), "manifest")?;
        fs::write(local.join("COPYING"), "package terms")?;
        symlink(local.join("COPYING"), &copyright)?;
        let lock = root.join("Cargo.lock");
        fs::write(
            &lock,
            "[[package]]\nname='demo'\nversion='1'\nchecksum='old'\n[[package]]\nname='demo'\nversion='2'\nchecksum='current'\n",
        )?;
        let metadata = json!({"workspace_root":root,"packages":[{"id":"two","name":"demo","version":"2","license":"MIT","manifest_path":local.join("Cargo.toml")}]});
        let ids = BTreeSet::from(["two".to_owned()]);
        let out = root.join("out");
        let report = collect(&metadata, &ids, &lock, &out, &sys, &Value::Null);
        assert!(report.is_ok(), "{report:?}");
        let report = report?;
        assert_eq!(report["packages"][0]["checksum"], "current");
        assert_eq!(
            report["packages"][0]["notice_files"][0]["source_relative_path"],
            "COPYING"
        );
        assert_eq!(report["review_items"].as_array().unwrap().len(), 1);
        assert_eq!(report["review_items"][0]["package"], "rust-stdlib");
        assert_eq!(report["standard_library"]["notice_files"], json!([]));
        assert_eq!(report["attribution_inputs_complete"], false);
        assert!(!out.join("rust-stdlib").exists());
        Ok(())
    }

    #[test]
    fn unresolved_suffix_stays_below_the_canonical_ancestor() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "notice-ancestor")?;
        let root = dunce::canonicalize(tmp.path())?;
        let dir = root.join("package");
        let alias = root.join("alias");
        fs::create_dir(&dir)?;
        symlink(&dir, &alias)?;
        assert_eq!(resolve(&alias)?, dir);
        assert_eq!(
            resolve(&alias.join("LICENSES/vendor/legal.md"))?,
            dir.join("LICENSES/vendor/legal.md")
        );
        assert!(resolve(&alias.join("missing/../notice")).is_err());
        Ok(())
    }
}
