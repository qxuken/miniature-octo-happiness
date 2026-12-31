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

    // Only the package controller runs. Synthetic tools create an inert file
    // and argument-checking clients. This exercises no compiler, linker or ABI.
    #[cfg(unix)]
    fn package_receipt(root: &Path, mode: &str, odin: bool, source: bool) -> Result<Value> {
        let mut driver = crate::coverage::tests_artifacts::fixture(root)?;
        let bin = root.join("bin");
        let output = root.join("out");
        let library = Platform::host()?.library();
        driver.env.insert(path("HOME"), path(root));
        driver.env.insert(path("LIBRARY"), path(library));
        driver.env.insert(path("MODE"), path(mode));
        if mode == "isolated" {
            crate::rust_source::tests_artifacts::container_transcript(&mut driver)?;
        }

        let header = "uint32_t wdb_demo(void);";
        for name in [
            "include",
            "share/doc/rust",
            "bindings/odin",
            "examples/odin_package",
            "examples/rust_package/src",
            "odin",
        ] {
            fs::create_dir_all(root.join(name))?;
        }
        fs::write(root.join("include/weekend_db.h"), header)?;
        fs::write(
            root.join("bindings/odin/weekend_db.odin"),
            crate::odin::generate(header)?,
        )?;
        fs::write(root.join("examples/odin_package/main.odin"), "consumer")?;
        if mode == "external-license" {
            fs::write(root.join("other-license"), "unrelated")?;
            std::os::unix::fs::symlink(root.join("other-license"), root.join("odin/LICENSE"))?;
        } else if mode != "missing-license" {
            fs::write(root.join("odin/LICENSE"), "runtime")?;
        }
        fs::write(root.join("share/doc/rust/COPYRIGHT-library.html"), "std")?;
        for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
            fs::write(root.join(file), file)?;
        }
        let names = [
            "Cargo.toml",
            "Cargo.lock",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "examples/rust_package/Cargo.toml",
            "examples/rust_package/Cargo.lock",
            "examples/rust_package/src/main.rs",
        ];
        fs::write(root.join("tracked"), names.join("\0"))?;
        fs::write(root.join(names[6]), "example")?;
        for dir in [root.to_owned(), root.join("examples/rust_package")] {
            fs::write(
                dir.join("Cargo.toml"),
                "[package]\nname='sample'\npublish=false",
            )?;
            fs::write(
                dir.join("Cargo.lock"),
                "[[package]]\nname='sample'\nversion='1'",
            )?;
        }
        for (file, dir) in [
            ("metadata", root.to_owned()),
            ("source-meta", output.join("rust-source")),
        ] {
            let data = json!({"workspace_root":dir,"packages":[{"name":"sample","version":"1",
                "id":"local","manifest_path":dir.join("Cargo.toml"),"license":"MIT","publish":[]}]});
            fs::write(root.join(file), data.to_string())?;
        }
        let artifact = json!({"reason":"compiler-artifact","package_id":"local",
            "target":{"crate_types":["cdylib"]},"manifest_path":root.join("Cargo.toml"),
            "features":["replication","crdt"]});
        fs::write(root.join("artifact"), artifact.to_string())?;
        script(
            &bin.join("git"),
            r#"case "$1" in
status) : ;;
rev-parse) if [ "$MODE" = revision ] && [ -f after ]; then printf changed; else printf demo; fi ;;
ls-files) /bin/cat tracked ;;
*) exit 4 ;;
esac"#,
        )?;
        script(
            &bin.join("rustc"),
            r#"case "$1" in
-Vv) printf fixture ;;
--print) printf '%s' "$FIXTURE" ;;
*) exit 5 ;;
esac"#,
        )?;
        script(
            &bin.join("cargo"),
            r#"case "$1" in
-V) printf fixture ;;
fetch) test "$2" = --locked ;;
metadata)
    case "$*" in
    *--manifest-path*) /bin/cat "$FIXTURE/source-meta" ;;
    *) /bin/cat "$FIXTURE/metadata" ;;
    esac ;;
rustc)
    test "$7" = --target-dir
    case "$*" in
    *--print=cfg) printf 'panic="unwind"\n' ;;
    *) /bin/mkdir -p "$8/release"
       printf inert > "$8/release/$LIBRARY"
       /bin/cat artifact ;;
    esac ;;
build)
    test "$8" = --target-dir
    /bin/cp "$FIXTURE/bin/client" "$9/source-client"
    printf '{"reason":"compiler-artifact","package_id":"local","target":{"name":"private-rust-consumer"},"executable":"%s/source-client"}' "$9" ;;
*) exit 7 ;;
esac"#,
        )?;
        script(&bin.join("nm"), "printf 'T wdb_demo\\n'")?;
        script(
            &bin.join("client"),
            r#"case "$0" in
*/consumer-odin) test "$2" = demo ;;
*/source-client) test "$1" = demo ;;
*/consumer-c|*/consumer-cpp) test "$1" = --file-allocator ;;
*) exit 9 ;;
esac
printf '%s\n' "${0##*/}" >> "$FIXTURE/runs""#,
        )?;
        for compiler in ["cc", "c++"] {
            script(
                &bin.join(compiler),
                r#"if [ "$1" = --version ]; then printf '%s' "${0##*/}"; exit 0; fi
while [ "$#" -gt 2 ]; do shift; done
test "$1" = -o
/bin/cp "$FIXTURE/bin/client" "$2""#,
            )?;
        }
        script(
            &bin.join("odin"),
            r#"case "$1" in
version) printf odin ;;
root) printf '%s/odin' "$FIXTURE" ;;
build) /bin/cp "$FIXTURE/bin/client" "${3#-out:}" ;;
*) exit 8 ;;
esac"#,
        )?;
        for tool in ["otool", "readelf"] {
            script(
                &bin.join(tool),
                r#"test -f "$2"
printf '%s' "${2##*/}"
: > after
case "$MODE" in
bytes) printf changed > Cargo.lock ;;
source-drift) printf '\n# changed' >> Cargo.toml ;;
config) /bin/mkdir -p .cargo; printf config > .cargo/config.toml ;;
esac"#,
            )?;
        }
        let result = run(
            &mut driver,
            Options {
                output: output.clone(),
                features: "replication,crdt".into(),
                odin,
                source,
                dirty: false,
                isolated: mode == "isolated",
                image: "fixture-image".into(),
            },
        );
        let record: Value = serde_json::from_slice(&fs::read(output.join("manifest.json"))?)?;
        if mode == "source-drift" {
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some("delivered source differs from initial input: Cargo.toml")
            );
        } else if matches!(mode, "bytes" | "revision" | "config") {
            assert_eq!(
                result.unwrap_err().to_string(),
                "source or build configuration changed during packaging"
            );
        } else {
            assert_eq!(result.err().map(|e| format!("{e:#}")), None);
        }
        Ok(record)
    }

    #[cfg(unix)]
    #[test]
    fn isolated_source_request_requires_the_recorded_image_and_retired_container() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-source-isolated")?;
        let root = dunce::canonicalize(tmp.path())?;
        let receipt = package_receipt(&root, "isolated", true, true)?;
        assert_eq!(receipt["requested_profiles"]["rust_source_isolated"], true);
        assert_eq!(receipt["rust_source"]["linux_isolation_verified"], true);
        assert_eq!(receipt["rust_source"]["owned_container_absent"], true);
        assert_eq!(
            fs::read(root.join("created"))?,
            fs::read(root.join("retired"))?
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn package_checks_each_relocated_consumer_and_source_identity() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-consumers")?;
        let root = dunce::canonicalize(tmp.path())?;
        let e = package_receipt(&root, "valid", true, true)?;
        assert_eq!(e["candidate_eligible"], true);
        assert_eq!(e["verified"], true);
        assert_eq!(e["relocation_verified"], true);
        assert_eq!(e["runtime_feature_mask"], 3);
        assert_eq!(e["consumer-c_compiler"], "cc");
        assert_eq!(e["consumer-cpp_compiler"], "c++");
        assert_eq!(e["odin"]["verified"], true);
        assert_eq!(
            e["odin"]["license_sha256"],
            sha(&root.join("odin/LICENSE"))?
        );
        assert_eq!(e["rust_source"]["native_compile_verified"], true);
        assert_eq!(
            e["rust_source"]["source_files_sha256"],
            e["source_files_sha256"]
        );
        let lib = Platform::host()?.library();
        for artifact in [lib, "consumer-c", "consumer-cpp", "consumer-odin"] {
            assert_eq!(
                fs::read_to_string(root.join(format!("out/{artifact}-dependencies.txt")))?,
                artifact
            );
        }
        assert_eq!(
            fs::read_to_string(root.join("runs"))?,
            "consumer-c\nconsumer-cpp\nconsumer-odin\nconsumer-c\nconsumer-cpp\nconsumer-odin\nsource-client\n"
        );
        let checks = e["commands"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row[0] == "abi-smoke")
            .collect::<Vec<_>>();
        assert_eq!(checks.len(), 3);
        assert_eq!(checks[0], checks[2]);
        assert_eq!(checks[0][1], json!(root.join("out").join(lib)));
        assert_ne!(checks[1][1], checks[0][1]);
        assert!(!Path::new(text(&checks[1][1])?).exists());

        let changed = Scratch::new(&std::env::temp_dir(), "pkg-source-drift")?;
        let rejected = package_receipt(
            &dunce::canonicalize(changed.path())?,
            "source-drift",
            true,
            true,
        )?;
        assert_eq!(rejected["verified"], false);
        assert_eq!(rejected["candidate_eligible"], false);
        assert_eq!(
            rejected["failure"],
            "delivered source differs from initial input: Cargo.toml"
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn notice_outside_the_compiler_root_is_not_copied() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-outside")?;
        let root = dunce::canonicalize(tmp.path())?;
        let receipt = package_receipt(&root, "external-license", true, false)?;
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["candidate_eligible"], false);
        assert_eq!(receipt["attribution_inputs_complete"], false);
        assert!(!root.join("out/notices/odin/LICENSE").try_exists()?);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn missing_odin_notice_keeps_qualification_ineligible() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-missing")?;
        let e = package_receipt(
            &dunce::canonicalize(tmp.path())?,
            "missing-license",
            true,
            false,
        )?;
        assert_eq!(e["verified"], true);
        assert_eq!(e["candidate_eligible"], false);
        assert_eq!(e["attribution_inputs_complete"], false);
        assert!(e["odin"].get("license_sha256").is_none());
        assert_eq!(e["attribution_review_items"].as_array().unwrap().len(), 1);
        assert!(text(&e["attribution_review_items"][0])?.contains("consumer-odin"));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn package_rechecks_bytes_revision_and_build_configuration() -> Result<()> {
        for mode in ["bytes", "revision", "config"] {
            let tmp = Scratch::new(&std::env::temp_dir(), "pkg-drift")?;
            let e = package_receipt(&dunce::canonicalize(tmp.path())?, mode, false, false)?;
            assert_eq!(
                e["failure"],
                "source or build configuration changed during packaging"
            );
            assert_eq!(e["relocation_verified"], true);
            assert_eq!(e["verified"], false);
            assert_eq!(e["candidate_eligible"], false);
            assert!(e.get("runtime_feature_mask").is_none());
        }
        Ok(())
    }
}

// Only injected into the private test copy. The controller still constructs
// all six ABI arguments, but this fixture must never load the inert library.
trait FixtureTask {
    fn mock(&mut self, args: [OsString; 6]) -> Result<()>;
}

impl FixtureTask for Run {
    fn mock(&mut self, args: [OsString; 6]) -> Result<()> {
        ensure!(
            args[0] == "abi-smoke"
                && args[2] == "--expected-source"
                && args[3] == "demo"
                && args[4] == "--expected-features"
                && args[5] == "3",
            "unexpected smoke arguments"
        );
        let lib = Path::new(&args[1]);
        let library = if self
            .env
            .get(std::ffi::OsStr::new("MODE"))
            .is_some_and(|m| m == "windows-dependencies")
        {
            "weekend_db.dll"
        } else {
            Platform::host()?.library()
        };
        ensure!(
            lib.file_name() == Some(std::ffi::OsStr::new(library))
                && lib.parent() == self.log_dir.as_deref()
                && fs::read(lib)? == b"inert",
            "unexpected smoke input"
        );
        self.commands
            .push(json!(args.map(|v| v.into_string().unwrap())));
        Ok(())
    }
}
