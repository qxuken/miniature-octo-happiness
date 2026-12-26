#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[test]
    fn exports_and_command_words_preserve_exact_identity() -> Result<()> {
        let header = "enum wdb_code { A }; void wdb_open(void); int wdb_close (void);";
        verify_exports(header, "000 T _wdb_open\n004 T wdb_close\n")?;
        for symbols in [
            "wdb_open",
            "wdb_open wdb_close wdb_extra",
            "wdb_open2 wdb_close",
            "",
        ] {
            assert!(verify_exports(header, symbols).is_err(), "{symbols}");
        }
        assert!(verify_exports("struct wdb_code;", "").is_err());
        assert_eq!(strings(&json!(["a b", "", "c"]))?, cmd(["a b", "", "c"]));
        for bad in [json!(["ok", 1]), Value::Null] {
            assert!(strings(&bad).is_err())
        }
        Ok(())
    }

    #[test]
    fn package_review_keeps_prior_objections_and_requires_requested_profile() -> Result<()> {
        let mut e = json!({});
        for (complete, key) in [(true, "a"), (false, "b"), (true, "c")] {
            add_attribution(
                &mut e,
                &json!({"attribution_inputs_complete":complete,"review_items":[key]}),
            )?;
        }
        assert_eq!(
            e,
            json!({"attribution_inputs_complete":false,"attribution_review_items":["a","b","c"]})
        );
        for missing in [json!({}), json!({"attribution_inputs_complete":true})] {
            assert!(add_attribution(&mut e, &missing).is_err());
        }
        for native in [true, false] {
            for isolated in [true, false] {
                for requested in [true, false] {
                    let info = json!({"native_compile_verified":native,"linux_isolation_verified":isolated});
                    assert_eq!(
                        require_source_profile(&info, requested).is_ok(),
                        native && (!requested || isolated)
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn package_source_pins_include_untracked_inputs_and_skip_output() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "package-pins")?;
        let root = dir.path();
        let mut run = Run::new(root.to_path_buf());
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
        ] {
            run.env.remove(std::ffi::OsStr::new(key));
        }
        run.capture(&cmd(["git", "init", "-q"]))?;
        fs::write(root.join("tracked"), "first")?;
        run.capture(&cmd(["git", "add", "-f", "tracked"]))?;
        fs::write(root.join("untracked"), "second")?;
        let output = root.join("out");
        fs::create_dir(&output)?;
        fs::write(output.join("receipt"), "ignored")?;
        let pins = source_hashes(&mut run, &output)?;
        assert_eq!(
            pins,
            BTreeMap::from([
                ("tracked".into(), sha(&root.join("tracked"))?),
                ("untracked".into(), sha(&root.join("untracked"))?)
            ])
        );
        fs::write(root.join("tracked"), "changed")?;
        assert_ne!(source_hashes(&mut run, &output)?, pins);
        Ok(())
    }

    // Stop at the export check before ABI loading. The private process
    // environment contains only tool stand-ins and a synthetic workspace.
    #[cfg(unix)]
    fn offline_package(root: &Path, features: &str, mode: &str) -> Result<(String, Value)> {
        use crate::coverage::tests_artifacts::{fixture, script};
        let mut driver = fixture(root)?;
        let bin = root.join("bin");
        let output = root.join("package");
        let library = Platform::host()?.library();
        driver.env.insert(path("HOME"), path(root));
        driver.env.insert(path("LIBRARY"), path(library));
        driver.env.insert(path("MODE"), path(mode));
        fs::create_dir_all(root.join("include"))?;
        fs::write(
            root.join("include/weekend_db.h"),
            "void wdb_required(void);",
        )?;
        fs::write(
            root.join("Cargo.lock"),
            "[[package]]\nname='sample'\nversion='1'\n",
        )?;
        fs::write(root.join("LICENSE-MIT"), "notice one")?;
        fs::write(root.join("LICENSE-APACHE"), "notice two")?;
        fs::create_dir_all(root.join("share/doc/rust"))?;
        fs::write(root.join("share/doc/rust/COPYRIGHT-library.html"), "stdlib")?;
        let metadata = json!({"workspace_root":root,"packages":[{"name":"sample","version":"1","id":"local","manifest_path":root.join("Cargo.toml"),"license":"MIT"}]});
        fs::write(root.join("packages"), metadata.to_string())?;
        let primary = json!({"reason":"compiler-artifact","package_id":"local","target":{"crate_types":["rlib","cdylib"]},"manifest_path":root.join("Cargo.toml"),"features":if features.is_empty(){json!([])}else{json!(["replication","crdt"])}});
        let helper = json!({"reason":"compiler-artifact","package_id":"local","target":{"crate_types":["rlib"]}});
        fs::write(
            root.join("messages"),
            format!("ignored line\n{helper}\n{primary}\n"),
        )?;
        script(
            &bin.join("git"),
            r#"case "$1" in
status) : ;;
rev-parse) printf fixture ;;
ls-files) printf 'Cargo.lock\000Cargo.toml\000' ;;
*) exit 4 ;;
esac"#,
        )?;
        script(
            &bin.join("rustc"),
            r#"case "$1" in -Vv) printf compiler;; --print) printf '%s' "$FIXTURE";; *) exit 5;; esac"#,
        )?;
        script(
            &bin.join("cargo"),
            r#"case "$1" in
-V) printf cargo ;;
fetch) test "$2" = --locked ;;
metadata) exec /bin/cat "$FIXTURE/packages" ;;
rustc)
    test "$7" = --target-dir
    case "$*" in
    *--print=cfg) printf 'panic="unwind"\n' ;;
    *)
        /bin/mkdir -p "$8/release"
        printf inert > "$8/release/$LIBRARY"
        case "$MODE" in windows*) printf import > "$8/release/weekend_db.dll.lib";; esac
        /bin/cat "$FIXTURE/messages"
        if [ "$MODE" = duplicate ]; then /bin/cat "$FIXTURE/messages"; fi ;;
    esac ;;
*) exit 7 ;;
esac"#,
        )?;
        script(&bin.join("nm"), r#"printf 'T wdb_wrong\n'"#)?;
        let options = Options {
            output: output.clone(),
            features: features.into(),
            odin: false,
            source: false,
            dirty: false,
            isolated: false,
            image: "unused".into(),
        };
        if mode.starts_with("windows") {
            // The mock checks ABI arguments and file bytes without loading the DLL.
            driver.env.insert(path("LIBRARY"), path("weekend_db.dll"));
            driver.env.insert(path("VCToolsVersion"), path("14"));
            driver.env.insert(path("WindowsSDKVersion"), path("10"));
            script(&bin.join("cl.exe"), "exit 9")?;
            script(
                &bin.join("dumpbin.exe"),
                r#"test "$2" = /exports; printf 'T wdb_wrong\n'"#,
            )?;
            fs::create_dir(&output)?;
            let mut record = json!({"source":"fixture","source_id":"fixture","toolchain":"host: x86_64-pc-windows-msvc","verified":false,"candidate_eligible":false});
            if mode == "windows-dependencies" {
                driver.log_dir = Some(output.clone());
                record["source_id"] = json!("demo");
                script(
                    &bin.join("cl.exe"),
                    r#"
if [ "$1" = '/?' ]; then printf fixture-compiler; exit 0; fi
test "$4" = /MD
out="${10}"
test "$out" != "${out#/Fe}"
printf '%s\n' '#!/bin/sh' 'test "$1" = --file-allocator' > "${out#/Fe}"
/bin/chmod 700 "${out#/Fe}"
"#,
                )?;
                script(
                    &bin.join("dumpbin.exe"),
                    r#"
test -f "$3"
case "$2" in
    /exports) printf 'T wdb_required\n' ;;
    /dependents) printf 'dependencies of %s' "${3##*/}" ;;
    *) exit 8 ;;
esac
"#,
                )?;
            }
            let result = qualify(
                &mut driver,
                &options,
                Platform::Windows,
                &output,
                &BTreeMap::new(),
                &mut record,
            );
            assert!(driver.commands.iter().all(|c| c[1] != "abi-smoke"));
            assert!(result.is_err());
            return Ok((result.unwrap_err().to_string(), record));
        }
        let result = run(&mut driver, options);
        let error = result.unwrap_err().to_string();
        let record: Value = serde_json::from_slice(&fs::read(output.join("manifest.json"))?)?;
        assert_eq!(record["verified"], false);
        assert_eq!(record["candidate_eligible"], false);
        assert_eq!(record["panic_strategy"], "unwind");
        assert!(record.get("runtime_feature_mask").is_none());
        assert!(
            record["commands"]
                .as_array()
                .unwrap()
                .iter()
                .all(|args| args[1] != "abi-smoke")
        );
        Ok((error, record))
    }

    #[cfg(unix)]
    #[test]
    fn offline_runtime_evidence_binds_each_consumer_before_source_drift_rejects() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "windows-dependencies")?;
        let (error, record) =
            offline_package(tmp.path(), "replication,crdt", "windows-dependencies")?;
        // The initial source inventory was deliberately empty.
        assert_eq!(
            error,
            "source or build configuration changed during packaging"
        );
        assert_eq!(record["verified"], false);
        assert_eq!(record["candidate_eligible"], false);
        assert_eq!(record["relocation_verified"], true);
        let out = tmp.path().join("package");
        for (label, name) in [
            ("native", "weekend_db.dll"),
            ("consumer-c", "consumer-c.exe"),
            ("consumer-cpp", "consumer-cpp.exe"),
        ] {
            for stem in [label, name] {
                assert_eq!(
                    fs::read_to_string(out.join(format!("{stem}-dependencies.txt"))).ok(),
                    Some(format!("dependencies of {name}"))
                );
            }
        }
        assert!(
            fs::read_to_string(out.join("WINDOWS-RUNTIME.md")).is_ok_and(|s| s.contains("/MD"))
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_artifacts_include_the_import_library_even_when_exports_fail() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "windows-exports")?;
        let (error, record) = offline_package(tmp.path(), "", "windows")?;
        assert!(error.contains("header/export mismatch"), "{error}");
        assert_eq!(record["panic_strategy"], "unwind");
        let output = tmp.path().join("package");
        for (name, bytes) in [
            ("weekend_db.dll", "inert"),
            ("weekend_db.dll.lib", "import"),
            ("LICENSE-MIT", "notice one"),
            ("LICENSE-APACHE", "notice two"),
        ] {
            assert_eq!(
                fs::read_to_string(output.join(name)).ok().as_deref(),
                Some(bytes)
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_export_mismatch_preserves_inputs_and_rejects_candidate() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-exports")?;
        let root = tmp.path();
        let (error, e) = offline_package(root, "replication,crdt", "single")?;
        assert!(error.contains("header/export mismatch"), "{error}");
        assert_eq!(e["attribution_inputs_complete"], true);
        assert_eq!(e["cargo_feature_mask"], 3);
        assert_eq!(e["features"], "replication,crdt");
        assert_eq!(
            e["source_files_sha256"]["Cargo.lock"],
            sha(&root.join("Cargo.lock"))?
        );
        for name in [
            "Cargo.lock",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "weekend_db.h",
            "symbols.txt",
            Platform::host()?.library(),
        ] {
            assert!(e["sha256"][name].is_string());
            assert_eq!(e["sha256"][name], sha(&root.join("package").join(name))?);
        }
        assert_eq!(
            fs::read_to_string(root.join("package/symbols.txt"))?,
            "T wdb_wrong\n"
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_duplicate_library_blocks_attribution_and_copy() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "pkg-duplicate")?;
        let (error, e) = offline_package(tmp.path(), "", "duplicate")?;
        assert_eq!(error, "multiple weekend-db library artifacts");
        assert!(e.get("cargo_feature_mask").is_none());
        assert!(e.get("attribution_inputs_complete").is_none());
        assert!(!tmp.path().join("package/notices").exists());
        Ok(())
    }
}
