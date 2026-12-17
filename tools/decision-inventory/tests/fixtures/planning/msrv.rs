#[cfg(all(test, unix))]
mod tests_planning {
    use super::*;
    #[test]
    fn staged_locks_must_match_worktree_bytes_and_include_private_consumer() {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-locks").unwrap();
        let root = tmp.path().join("tree");
        fs::create_dir(&root).unwrap();
        let mut run = Run::new(root.clone());
        run.status(&cmd(["git", "init", "-q"])).unwrap();
        let names = [
            "Cargo.lock",
            "crates/weekend-db-typed/tests/renamed/Cargo.lock",
        ];
        for name in names {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        run.status(&cmd(["git", "add", "-f", names[0]])).unwrap();
        let mut record =
            Campaign::detached(&run, &tmp.path().join("report"), "fixture locks").unwrap();
        assert!(committed_locks(&mut record, &root, "missing").is_err());
        let mut staging = Run::new(root.clone());
        staging
            .status(&cmd(["git", "add", "-f", names[1]]))
            .unwrap();
        let accepted = committed_locks(&mut record, &root, "pair").unwrap();
        assert_eq!(accepted.len(), 2);
        for name in names {
            assert_eq!(accepted[name], sha(&root.join(name)).unwrap());
        }
        fs::write(root.join(names[1]), "changed").unwrap();
        assert!(
            committed_locks(&mut record, &root, "drift")
                .unwrap_err()
                .to_string()
                .contains("differs from Git blob")
        );
    }
}
