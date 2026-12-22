#[cfg(all(test, unix))]
pub(crate) mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn checkout_copies_exact_files_and_never_follows_a_source_link() {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-checkout").unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let output = root.join("output");
        let src = root.join("src");
        fs::create_dir(&src).unwrap();
        fs::create_dir(&output).unwrap();
        for file in ["a.rs", "b.rs"] {
            fs::write(src.join(file), file).unwrap();
        }
        let names = "src/a.rs\0src\0missing\0output/old\0src/b.rs\0";
        let hashes = copy_source(&root, &output, names).unwrap();
        assert_eq!(hashes.as_object().unwrap().len(), 2);
        for name in ["src/a.rs", "src/b.rs"] {
            assert_eq!(hashes[name], sha(&root.join(name)).unwrap());
            assert_eq!(
                hashes[name],
                sha(&output.join("source").join(name)).unwrap()
            );
        }
        fs::write(output.join("receipt"), "retained").unwrap();
        fs::create_dir(output.join("build")).unwrap();
        let failed = || Err(anyhow::anyhow!("worker failed"));
        assert!(finish_output(Mode::Qualification, &output, failed()).is_err());
        finish_output(Mode::Worker, &output, Ok(())).unwrap();
        assert!(output.join("source/src/a.rs").exists() && output.join("build").exists());
        finish_output(Mode::Qualification, &output, Ok(())).unwrap();
        assert!(!output.join("source").exists() && !output.join("build").exists());
        std::os::unix::fs::symlink("a.rs", src.join("alias")).unwrap();
        for bad in ["src/alias", "../alias", "/alias"] {
            assert!(copy_source(&root, &output, bad).is_err());
            assert!(finish_output(Mode::Preview { cold: true }, &output, failed()).is_err());
            assert!(!output.join("source").exists());
        }
        assert_eq!(fs::read(output.join("receipt")).unwrap(), b"retained");
    }

    #[test]
    fn list_only_requires_eligible_cases_and_a_nonempty_shard() {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-list").unwrap();
        let root = tmp.path();
        let runner = Run::new(root.to_owned());
        let file = root.join("selection");
        let options = |index, count| Options {
            prefixes: vec!["memory-depth-".into()],
            list: true,
            cases_file: Some(file.clone()),
            output: None,
            toolchain: None,
            release: false,
            shard_index: index,
            shard_count: count,
        };
        fs::write(&file, "memory-depth-zero\nmemory-depth-upper\n").unwrap();
        run(&runner, options(0, 2)).unwrap();
        run(&runner, options(1, 2)).unwrap();
        assert!(run(&runner, options(2, 2)).is_err());
        assert!(run(&runner, options(0, 3)).is_err());
        for raw in [
            "",
            "missing",
            "memory-depth-zero\nmemory-depth-zero",
            "memory-entries",
        ] {
            fs::write(&file, raw).unwrap();
            assert!(run(&runner, options(0, 1)).is_err());
        }
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }
    // A disposable, dependency-free project accepts exactly one registry case.
    // Its deliberately tiny test allows the whole compiler/receipt path to run
    // offline. Neither the input nor Cargo outputs reference the real workspace.
    pub(crate) fn tiny_project(dir: &Path, registry: bool) -> Run {
        let parent = dunce::canonicalize(dir).unwrap();
        let root = parent.join("toy");
        let mut run = Run::new(root.clone());
        for (name, value) in [
            ("CARGO_HOME", parent.join("offline")),
            ("CARGO_TARGET_DIR", parent.join("target")),
        ] {
            run.env.insert(path(name), path(value));
        }
        run.env.insert(path("CARGO_NET_OFFLINE"), path("true"));
        for (name, text) in [
            (
                "Cargo.toml",
                r#"[package]
name="weekend-db"
version="0.0.1"
edition="2024"
publish=false
[workspace]
"#,
            ),
            (
                "Cargo.lock",
                "version = 4\n[[package]]\nname = \"weekend-db\"\nversion = \"0.0.1\"\n",
            ),
            ("src/lib.rs", "mod memory; pub use memory::Depth;"),
            (
                "src/memory.rs",
                "pub struct Depth { pub max_depth:usize } impl Depth { pub fn invalid(&self)->bool { self.max_depth == 0 } }",
            ),
            (
                "tests/allocation.rs",
                "#[test] fn allocation_limits_reject_each_independent_invalid_configuration(){ assert!(weekend_db::Depth{max_depth:0}.invalid());assert!(!weekend_db::Depth{max_depth:1}.invalid()); }",
            ),
            (".gitignore", "/target\n"),
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        if registry {
            fs::create_dir_all(root.join("xtask/tests")).unwrap();
            fs::write(root.join("xtask/tests/mutations.json"), FIXTURE).unwrap();
        }
        run.status(&cmd(["git", "init", "-q"])).unwrap();
        run.status(&cmd(["git", "add", "-f", "."])).unwrap();
        run.status(&cmd([
            "git",
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@localhost",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "tiny project",
        ]))
        .unwrap();
        run
    }

    #[test]
    fn source_lookup_and_cleanup_preserve_non_missing_errors() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-blocked")?;
        let root = tmp.path();
        let output = root.join("output");
        fs::create_dir(&output)?;
        fs::write(root.join("file"), b"not a directory")?;
        let result = copy_source(root, &output, "file/more.rs");
        assert!(
            matches!(result,Err(ref e) if e.downcast_ref::<std::io::Error>().is_some_and(|e|e.kind()==std::io::ErrorKind::NotADirectory))
        );
        let build = output.join("build");
        fs::write(&build, b"foreign")?;
        let result = finish_output(Mode::Qualification, &output, Ok(()));
        assert!(matches!(result,Err(ref e) if e.to_string()==format!("remove {}",build.display())));
        assert_eq!(fs::read(build)?, b"foreign");
        assert!(output.join("source").is_dir());
        Ok(())
    }
}
