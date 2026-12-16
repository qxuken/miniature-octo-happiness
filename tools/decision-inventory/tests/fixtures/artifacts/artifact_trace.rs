#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn frozen_consumers_require_all_three_unchanged_inputs() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "consumers")?;
        let root = temp.path();
        fs::create_dir_all(root.join("rust/src"))?;
        fs::create_dir(root.join("odin"))?;
        for path in ["consumer.c", "odin/main.odin", "rust/src/main.rs"] {
            fs::write(root.join(path), path)?;
        }
        let frozen = source_files(root)?;
        assert_eq!(frozen.len(), 3);
        verify_frozen(root, &frozen)?;
        assert!(dep_files(root)?.is_empty());
        fs::write(root.join("rust/src/one.d"), "")?;
        fs::write(root.join("two.d"), "")?;
        let mut deps = dep_files(root)?;
        deps.sort();
        assert_eq!(deps, [root.join("rust/src/one.d"), root.join("two.d")]);
        fs::write(root.join("odin/main.odin"), "different")?;
        assert!(verify_frozen(root, &frozen).is_err());
        fs::remove_file(root.join("consumer.c"))?;
        assert!(source_files(root).is_err());
        assert!(verify_frozen(root, &BTreeMap::from([("../input".into(), "bad".into())])).is_err());
        Ok(())
    }

    #[test]
    fn trace_environment_retains_only_expected_toolchain_inputs() {
        let mut input = BTreeMap::new();
        for key in [
            "RUSTUP_HOME",
            "RUSTUP_TOOLCHAIN",
            "RUSTC",
            "RUSTFLAGS",
            "CARGO_BUILD_RUSTFLAGS",
            "CARGO_PROFILE_DEV_DEBUG",
            "CARGO_TARGET_DIR",
            "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_INCREMENTAL",
            "LLVM_PROFILE_FILE",
            "PATH",
        ] {
            input.insert(OsString::from(key), OsString::from("original"));
        }
        let expected = BTreeMap::from([
            ("RUSTUP_HOME".into(), "original".into()),
            ("RUSTUP_TOOLCHAIN".into(), "original".into()),
            ("PATH".into(), "original".into()),
            ("CARGO_NET_OFFLINE".into(), "true".into()),
            ("CARGO_INCREMENTAL".into(), "0".into()),
            ("WEEKEND_DB_SOURCE_ID".into(), "fixture".into()),
        ]);
        assert_eq!(clean_env(&input, "fixture"), expected);
    }

    // Check the controller against local scripted consumers. No native
    // loader, compiler or real database artifact is involved in this test.
    fn trace_package(root: &Path) -> Result<(Run, PathBuf)> {
        use crate::coverage::tests_artifacts::{fixture, script};
        let mut driver = fixture(root)?;
        let pkg = root.join("package");
        let demo = pkg.join("rust-source/examples/rust_package");
        let inputs = root.join("tools/artifact-trace");
        for dir in [
            demo.join("src"),
            pkg.join("bindings/odin"),
            inputs.join("odin"),
            inputs.join("rust/src"),
        ] {
            fs::create_dir_all(dir)?;
        }
        for name in ["consumer.c", "odin/main.odin", "rust/src/main.rs"] {
            fs::write(inputs.join(name), name)?;
        }
        fs::write(demo.join("src/main.rs"), "displaced source")?;
        fs::write(demo.join("Cargo.lock"), "locked")?;
        fs::write(
            demo.join("Cargo.toml"),
            "[package]\nname='consumer'\npublish=false\n",
        )?;
        fs::write(pkg.join("bindings/odin/weekend_db.odin"), "bindings")?;
        let library = crate::support::Platform::host()?.library();
        fs::write(pkg.join(library), "inert payload")?;
        let id = "a".repeat(40);
        write_json(
            &pkg.join("manifest.json"),
            &json!({"source":id,"source_id":id,"verified":true,"sha256":inventory(&pkg,&[])?}),
        )?;
        let bin = root.join("bin");
        fs::write(
            root.join("transcript"),
            crate::trace_model::fixed(2)?.expected()?,
        )?;
        driver.env.insert(path("LIBRARY"), path(library));
        script(&bin.join("rustc"), r#"test "$1" = -Vv; printf compiler"#)?;
        script(
            &bin.join("cargo"),
            r#"case "$1" in
-V) printf cargo ;;
metadata) printf '{"packages":[{"manifest_path":"%s/examples/rust_package/Cargo.toml","publish":[]}]}' "$PWD" ;;
build)
    test "$2 $3 $4" = '--release --locked --offline'
    test "$7" = --target-dir
    /bin/mkdir -p "$8/release"
    printf 'target: %s/examples/rust_package/src/main.rs\n' "$PWD" > "$8/consumer.d"
    /bin/cp "$FIXTURE/bin/client" "$8/release/private-rust-consumer" ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &bin.join("cc"),
            r#"if [ "$1" = --version ]; then printf cc; exit; fi
test "$1 $2 $3" = '-std=c11 -O2 -UNDEBUG'
while [ "$#" -gt 2 ]; do shift; done
test "$1" = -o
exec /bin/cp "$FIXTURE/bin/client" "$2""#,
        )?;
        script(
            &bin.join("odin"),
            r#"if [ "$1" = version ]; then printf odin; exit; fi
case "$1 $2" in
'build -help') printf '%s' '-o:speed' ;;
build*) test "$3" = '-o:speed'; exec /bin/cp "$FIXTURE/bin/client" "${4#-out:}" ;;
*) exit 5 ;;
esac"#,
        )?;
        for name in ["otool", "readelf"] {
            script(&bin.join(name), r#"test -f "$2"; printf dependencies"#)?;
        }
        script(
            &bin.join("client"),
            r#"test -f "$1"; test "$3" = "$WEEKEND_DB_SOURCE_ID"
printf 'calling init: %s/relocated-package/%s\n' "$PWD" "$LIBRARY" >&2
exec /bin/cat "$FIXTURE/transcript""#,
        )?;
        Ok((driver, pkg))
    }

    #[test]
    fn offline_relocation_binds_overlaid_sources_all_consumers_and_library() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-offline")?;
        let root = tmp.path();
        let (driver, pkg) = trace_package(root)?;
        let output = root.join("report");
        let opts = Options {
            package: Some(pkg.clone()),
            source_package: None,
            output: output.clone(),
            odin: Some(root.join("bin/odin")),
            docker_image: None,
            worker: false,
        };
        run(&driver, opts)?;
        let receipt = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["passed"], true);
        assert_eq!(receipt["trace_cells"], 134);
        assert_eq!(receipt["native"]["languages"], json!(["rust", "c", "odin"]));
        for language in ["rust", "c", "odin"] {
            assert_eq!(
                receipt["native"]["transcript_sha256"][language],
                crate::trace_model::EXPECTED_SHA256
            );
            assert_eq!(
                receipt["native"]["consumer_sha256"][language],
                sha(&root.join("bin/client"))?
            );
        }
        let library = crate::support::Platform::host()?.library();
        assert_eq!(
            receipt["native"]["library_sha256"],
            sha(&pkg.join(library))?
        );
        assert_eq!(
            receipt["native"]["local_dependencies"],
            json!(["examples/rust_package/Cargo.toml"])
        );
        assert_eq!(
            receipt["native"]["overlay"]["driver_sha256"],
            sha(&root.join("tools/artifact-trace/rust/src/main.rs"))?
        );
        assert_ne!(
            receipt["native"]["overlay"]["driver_sha256"],
            receipt["native"]["overlay"]["original_sha256"]
        );
        assert_eq!(
            receipt["package_manifest_sha256"],
            sha(&pkg.join("manifest.json"))?
        );
        assert!(
            receipt["artifact_sha256"]
                .as_object()
                .unwrap()
                .keys()
                .all(|p| !p.starts_with("cargo-target/"))
        );
        Ok(())
    }

    #[test]
    fn offline_relocation_rejects_mismatched_package_and_publishable_manifest() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-mismatch")?;
        let root = tmp.path();
        let (driver, pkg) = trace_package(root)?;
        let source = root.join("alternate");
        copy_tree(&pkg, &source)?;
        fs::write(
            source.join("rust-source/Cargo.toml"),
            "[package]\npublish=true",
        )?;
        let seal = |id: &str| -> Result<()> {
            write_json(
                &source.join("manifest.json"),
                &json!({"source":id,"source_id":id,"verified":true,"sha256":inventory(&source,&["manifest.json"])?}),
            )
        };
        let output = root.join("proof");
        let attempt = || {
            run(
                &driver,
                Options {
                    package: Some(pkg.clone()),
                    source_package: Some(source.clone()),
                    output: output.clone(),
                    odin: None,
                    docker_image: None,
                    worker: false,
                },
            )
        };
        seal(&"b".repeat(40))?;
        assert!(
            attempt()
                .unwrap_err()
                .to_string()
                .contains("identities differ")
        );
        assert!(!output.exists());
        seal(&"a".repeat(40))?;
        assert!(attempt().unwrap_err().to_string().contains("publish=false"));
        let receipt = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(receipt["verified"], false);
        assert_eq!(receipt["passed"], false);
        assert!(receipt.get("native").is_none());
        Ok(())
    }
}
