#[cfg(all(test, unix))]
mod tests_planning {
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
}
