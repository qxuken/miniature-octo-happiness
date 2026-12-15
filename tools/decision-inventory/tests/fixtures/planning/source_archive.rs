#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    use sha2::{Digest, Sha256};
    #[test]
    fn archive_commands_pin_the_revision_inputs_and_unfiltered_lock_bytes() {
        for label in [None, Some("client-1")] {
            let tmp = Scratch::new(&std::env::temp_dir(), "archive").unwrap();
            let root = tmp.path();
            let commit = "a".repeat(40);
            let prefix = label.unwrap_or("engine");
            let expected = if let Some(name) = label {
                root.join("source").join(name)
            } else {
                root.join("source")
            };
            let tar = root.join(format!("{}.tar", label.unwrap_or("source")));
            let mut sequence = Vec::new();
            let (id, source, hash) = revision(root, "v1", label, |args, name, limit| {
                assert_eq!(limit, 30.);
                sequence.push(name.to_owned());
                match sequence.len() {
                    1 => {
                        assert_eq!(
                            args,
                            cmd([
                                "git",
                                "rev-parse",
                                "--verify",
                                "--end-of-options",
                                "v1^{commit}"
                            ])
                        );
                        Ok(commit.clone())
                    }
                    2 => {
                        assert_eq!(args, cmd(["git", "ls-tree", "-r", &commit]));
                        Ok("100644 blob archive\n100755 blob script".into())
                    }
                    3 => {
                        assert_eq!(args.last().unwrap(), commit.as_str());
                        assert_eq!(args[args.len() - 2], tar.as_os_str());
                        fs::write(&tar, "archived")?;
                        Ok(String::new())
                    }
                    4 => {
                        assert_eq!(
                            args,
                            vec![
                                OsString::from("tar"),
                                "-xf".into(),
                                path(&tar),
                                "-C".into(),
                                path(&expected)
                            ]
                        );
                        Ok(String::new())
                    }
                    _ => panic!("unexpected extra command"),
                }
            })
            .unwrap();
            assert_eq!(sequence.len(), 4);
            assert_eq!(sequence[0], format!("{prefix}-revision"));
            assert_eq!(id, commit);
            assert_eq!(source, expected);
            assert_eq!(hash, format!("{:x}", Sha256::digest(b"archived")));
            let lock = source.join("Cargo.lock");
            for identical in [true, false] {
                let result = lock_object(&id, &lock, prefix, |args, _, _| {
                    if args[1] == "rev-parse" {
                        assert_eq!(args.last().unwrap(), format!("{id}:Cargo.lock").as_str());
                        return Ok("old".into());
                    }
                    assert_eq!(args[2], "--no-filters");
                    assert_eq!(args[3], lock.as_os_str());
                    Ok(if identical { "old" } else { "new" }.into())
                });
                assert_eq!(result.is_ok(), identical);
            }
        }
    }

    #[test]
    fn archive_rejects_nonregular_or_empty_tree_before_extracting() {
        let tmp = Scratch::new(&std::env::temp_dir(), "archive-invalid").unwrap();
        for tree in [
            "",
            "100644 blob ok\n120000 blob link",
            "160000 commit nested",
        ] {
            let mut calls = 0;
            assert!(
                revision(tmp.path(), "v1", None, |_, _, _| {
                    calls += 1;
                    Ok(if calls == 1 {
                        "a".repeat(40)
                    } else {
                        tree.to_owned()
                    })
                })
                .is_err()
            );
            assert_eq!(calls, 2);
            assert!(!tmp.path().join("source").exists());
        }
        for label in ["", "../client", "client/1"] {
            assert!(
                revision(tmp.path(), "v1", Some(label), |_, _, _| panic!(
                    "bad label reached command"
                ))
                .is_err()
            );
        }
    }
}
