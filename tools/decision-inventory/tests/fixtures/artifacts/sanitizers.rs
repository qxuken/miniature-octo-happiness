#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    #[test]
    fn workspace_profile_uses_the_requested_mode_and_ignores_ambient_flags() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "workspace-profile")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        driver.env.insert(path("RUSTFLAGS"), path("unrelated"));
        driver.env.insert(path("TSAN_OPTIONS"), path("inherited"));
        script(
            &root.join("bin/cargo"),
            r#"test "$1 $2 $3 $4" = '+fixture test --locked -Zbuild-std'
test "$5 $6 $7" = '--workspace --all-features --target'
test -z "${RUSTFLAGS-}${TSAN_OPTIONS-}"
case "$CARGO_ENCODED_RUSTFLAGS" in
-Zsanitizer=thread) test "$8 $9" = 'fixture --config' ;;
-Zsanitizer=address) test "$8" = explicit; test "$#" = 8 ;;
*) exit 6 ;;
esac"#,
        )?;
        for (kind, host, profile) in [
            (Kind::Address, Some("explicit".into()), "address"),
            (Kind::Thread, None, "thread"),
        ] {
            let options = Options {
                kind,
                toolchain: "fixture".into(),
                target: host,
                output: None,
                runtime: None,
                runtime_sha256: None,
            };
            let result = run(&driver, options);
            assert!(result.is_ok(), "{result:?}");
            let report: serde_json::Value = serde_json::from_slice(&fs::read(
                root.join(format!("target/sanitizer-{profile}-evidence/evidence.json")),
            )?)?;
            assert_eq!(report["passed"], true);
            assert_eq!(report["commands"][3]["name"], "workspace");
            assert_eq!(
                report["commands"][3]["supervision"]["cleanup_verified"],
                true
            );
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn recorded_runtime_and_both_calibration_diagnostics_precede_workspace_tests() -> Result<()> {
        thread_transcript(false)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn successful_workspace_cannot_mask_a_changed_runtime_input() -> Result<()> {
        thread_transcript(true)
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn reported_darwin_host_cannot_enable_a_darwin_runtime_on_another_os() -> Result<()> {
        thread_transcript(false)
    }

    fn thread_transcript(change: bool) -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "thread-calibration")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        // The shell transcript stands in for a Darwin loader and compiler.
        // The runtime is an inert input used only for path and hash checks.
        let runtime = root.join("libclang_rt.tsan_osx_dynamic.dylib");
        fs::write(&runtime, "fixture runtime")?;
        let digest = sha(&runtime)?;
        if change {
            fs::write(root.join("change-runtime"), "fixture")?;
        }
        let mut flags = vec![];
        assert!(runtime_flags(&runtime, "bad", &mut flags).is_err());
        assert!(flags.is_empty());
        script(&root.join("bin/rustc"), "echo 'host: aarch64-apple-darwin'")?;
        script(
            &root.join("bin/cargo"),
            r#"case "$2" in
build)
    test "$6" = aarch64-apple-darwin
    out="$CARGO_TARGET_DIR/$6/debug"
    /bin/mkdir -p "$out"
    /bin/cp "$FIXTURE/bin/receipt" "$out/macos-tsan-calibration";;
test)
    test -z "${TSAN_OPTIONS-}"; test "$8" = aarch64-apple-darwin
    if test -f "$FIXTURE/change-runtime"; then
        printf changed > "$FIXTURE/libclang_rt.tsan_osx_dynamic.dylib"
    fi ;;
*) exit 4;;
esac"#,
        )?;
        script(
            &root.join("bin/receipt"),
            r#"echo "dyld[12]: <uuid> $FIXTURE/libclang_rt.tsan_osx_dynamic.dylib" >&2
if [ "$1" = errno-reuse ];then test -z "${TSAN_OPTIONS-}";exit 0;fi
test "$TSAN_OPTIONS" = 'abort_on_error=0:exitcode=66'
echo 'WARNING: ThreadSanitizer: data race' >&2
echo 'write_volatile' >&2
exit 66"#,
        )?;
        let output = root.join("out");
        let result = run(
            &driver,
            Options {
                kind: Kind::Thread,
                toolchain: "fixture".into(),
                target: None,
                output: Some(output.clone()),
                runtime: Some(runtime.clone()),
                runtime_sha256: Some(digest.clone()),
            },
        );
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        if !cfg!(target_os = "macos") {
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some("external ThreadSanitizer runtime requires native macOS arm64")
            );
            assert_eq!(report["passed"], false);
            assert!(report.get("runtime").is_none());
            let commands = report["commands"].as_array().unwrap();
            assert_eq!(commands.len(), 3);
            assert_eq!(commands[2]["name"], "rustc-version");
            return Ok(());
        }
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            change.then_some("external ThreadSanitizer runtime changed during tests")
        );
        assert_eq!(report["passed"], !change);
        assert_eq!(report["runtime"], json!({"path":runtime,"sha256":digest}));
        assert_eq!(
            report["runtime_calibration_sha256"],
            sha(&root.join("bin/receipt"))?
        );
        let rows = report["commands"].as_array().unwrap();
        assert_eq!(rows.len(), 8);
        for (r, (name, exit)) in rows[4..].iter().zip([
            ("runtime-errno-reuse", 0),
            ("runtime-race", 66),
            ("runtime-errno-race", 66),
            ("workspace", 0),
        ]) {
            assert_eq!(r["name"], name);
            assert_eq!(r["exit_code"], exit);
            assert_eq!(r["passed"], true);
        }
        Ok(())
    }
}
