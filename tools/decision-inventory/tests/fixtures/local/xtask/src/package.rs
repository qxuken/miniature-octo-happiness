#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn ascii_words_preserve_their_end_offsets_across_separators() {
        // The limit makes a missing cursor advance a finite failed assertion.
        let tokens = |text: &'static str| identifiers(text).take(6).collect::<Vec<_>>();
        assert_eq!(tokens("!_id.9y,_"), [("_id", 4), ("9y", 7), ("_", 9)]);
        assert_eq!(tokens("a-b"), [("a", 1), ("b", 3)]);
        assert!(tokens(" +:").is_empty());
        assert!(tokens("").is_empty());
    }

    #[test]
    fn only_prefixed_function_declarations_are_exported() {
        let header = "wdb_first (int); int wdb_data; external(); wdb_last();";
        assert!(verify_exports(header, "_wdb_last wdb_first").is_ok());
        assert!(verify_exports(header, "_wdb_last wdb_first wdb_data").is_err());
        assert!(verify_exports(header, "_wdb_last").is_err());
    }

    #[cfg(unix)]
    fn script(file: &Path, body: &str) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        fs::write(file, format!("#!/bin/sh\nset -eu\n{body}\n"))?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn consumer_uses_and_retires_its_own_file_allocator_directory() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "consumer-dir")?;
        let root = tmp.path();
        let mut driver = Run::new(root.into());
        driver.env = [(path("HERE"), path(root)), (path("PATH"), path(root))].into();
        let executable = root.join("client");
        script(
            &executable,
            r#"test "$#" = 1
test "$1" = --file-allocator
pwd > "$HERE/working-directory""#,
        )?;
        let result = run_c_consumer(&mut driver, &executable);
        assert!(result.is_ok(), "{result:?}");
        let cwd = fs::read_to_string(root.join("working-directory"))?;
        let dir = Path::new(cwd.trim());
        assert!(dir.is_absolute());
        assert!(!dir.exists());
        assert_eq!(driver.commands, [json!([executable, "--file-allocator"])]);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn source_scan_ignores_directories_missing_paths_and_output_aliases() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-filter")?;
        let root = tmp.path();
        let output = root.join("out");
        fs::create_dir(&output)?;
        fs::write(output.join("log"), "output")?;
        fs::write(root.join("outside"), "actual")?;
        std::os::unix::fs::symlink(output.join("log"), root.join("alias"))?;
        script(
            &root.join("git"),
            r#"test "$1" = ls-files
printf 'out\000absent\000out/log\000alias\000outside\000'"#,
        )?;
        let mut driver = Run::new(root.into());
        driver.env = [(path("PATH"), path(root))].into();
        let output = dunce::canonicalize(output)?;
        let hashes = source_hashes(&mut driver, &output);
        assert!(hashes.is_ok(), "{hashes:?}");
        assert_eq!(
            hashes?,
            BTreeMap::from([("outside".into(), sha(&root.join("outside"))?)])
        );
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn compiler_messages_require_one_cdylib_at_the_exact_engine_manifest() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "consumer-messages")?;
        let root = dunce::canonicalize(tmp.path())?;
        let mut driver = Run::new(root.clone());
        driver.env = [(path("HOME"), path(&root)), (path("PATH"), path(&root))].into();
        let engine = root.join("Cargo.toml");
        let dependency = root.join("other.toml");
        fs::write(&engine, "")?;
        fs::write(&dependency, "")?;
        script(
            &root.join("cargo"),
            r#"case "$1" in
fetch) test "$2" = --locked ;;
rustc)
    case "$*" in
        *--print=cfg) echo 'panic="unwind"' ;;
        *) /bin/cat transcript ;;
    esac ;;
metadata) exit 7 ;;
*) exit 8 ;;
esac"#,
        )?;
        let artifact = |manifest: &Path| {
            json!({"reason":"compiler-artifact","package_id":"local",
            "manifest_path":manifest,"target":{"crate_types":["cdylib"]},"features":["replication"]})
        };
        let local = artifact(&engine);
        let other = artifact(&dependency);
        let noise = json!({"reason":"build-finished","success":true});
        let options = Options {
            output: root.join("unused"),
            features: String::new(),
            odin: false,
            dirty: false,
            source: false,
            isolated: false,
            image: String::new(),
        };
        for (messages, error) in [
            (
                vec![other.clone(), local.clone(), noise.clone()],
                "failed: exit status: 7",
            ),
            (
                vec![local.clone(), local.clone()],
                "multiple weekend-db library artifacts",
            ),
            (vec![other], "missing weekend-db library artifact"),
            (vec![noise], "missing weekend-db library artifact"),
            (vec![], "missing weekend-db library artifact"),
        ] {
            let raw = messages
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(root.join("transcript"), raw)?;
            let mut receipt = json!({"source":"demo","source_id":"demo"});
            let result = qualify(
                &mut driver,
                &options,
                Platform::host()?,
                &options.output,
                &BTreeMap::new(),
                &mut receipt,
            );
            let actual = result
                .err()
                .context("qualified incomplete build")?
                .to_string();
            assert!(actual.contains(error), "{actual}");
            if messages.len() == 3 {
                assert_eq!(receipt["cargo_feature_mask"], 1);
                let last = driver.commands.last().unwrap();
                assert_eq!(
                    *last,
                    json!([
                        "cargo",
                        "metadata",
                        "--offline",
                        "--locked",
                        "--format-version=1"
                    ])
                );
            } else {
                assert!(receipt.get("cargo_feature_mask").is_none());
            }
        }
        Ok(())
    }
}
