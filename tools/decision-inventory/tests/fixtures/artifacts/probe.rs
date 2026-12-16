// The full packaging transcript runs once per observation profile. Use the
// first failed archive below for bounded, individual control replays.
#[cfg(all(test, target_os = "macos"))]
mod tests_matrix {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    // Exercise the tool result policy using deterministic local transcripts.
    // The programs below perform no real compilation or sanitizer checks.
    #[test]
    fn offline_probe_binds_both_profiles_and_requires_each_expected_failure() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "probe-matrix")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let bin = root.join("bin");
        fs::create_dir_all(root.join("probe/c"))?;
        fs::create_dir_all(root.join("probe/include"))?;
        fs::write(root.join("probe/include/weekend_probe.h"), "declaration")?;
        fs::write(
            root.join("probe/c/weekend_probe.c"),
            "#include \"weekend_probe.h\"\nimplementation",
        )?;
        for name in ["cc", "rustc", "ar", "uname", "cargo"] {
            script(
                &bin.join(name),
                r#"case "$1" in
--version|-vV|-a) printf '%s\n' "${0##*/}";exit ;;
rcs) test -f "$3"; printf 'static' > "$2";exit ;;
build)
    test "$2 $3 $4" = '--offline --locked --manifest-path'
    profile=debug
    if test "${6:-}" = --release; then profile=release;fi
    dest="$CARGO_TARGET_DIR/$profile"
    /bin/mkdir -p "$dest"
    printf static > "$dest/libweekend_probe.a"
    printf shared > "$dest/libweekend_probe.dylib";exit ;;
esac
case "$*" in *'--cfg lifetime_mistake'*) printf 'does not live long enough\n' >&2;exit 1;; esac
while [ "$1" != -o ];do shift;done
case "$2" in
*/probe.o) printf object > "$2" ;;
*/libweekend_probe.dylib) printf shared > "$2" ;;
*/c-lifetime-mistake) /bin/cp "$FIXTURE/bin/reject" "$2" ;;
*) /bin/cp "$FIXTURE/bin/ok" "$2" ;;
esac"#,
            )?;
        }
        script(&bin.join("ok"), "exit 0")?;
        script(&bin.join("reject"), "echo heap-use-after-free >&2;exit 1")?;
        let out = root.join("probe-results");
        run(
            &driver,
            Options {
                skip_odin: true,
                skip_wgpu: true,
                output: out.clone(),
            },
        )?;
        let receipt: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(receipt["passed"], true);
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("results.json"))?)?;
        assert_eq!(report["environment"]["skipped"], json!(["odin", "wgpu"]));
        let rows = report["results"].as_array().unwrap();
        assert_eq!(rows.len(), 13);
        for (index, profile) in ["debug", "release"].into_iter().enumerate() {
            for (k, kind) in ["c-static", "c-shared", "rust-static", "rust-shared"]
                .into_iter()
                .enumerate()
            {
                let row = &rows[index * 4 + k];
                assert_eq!(row["case"], format!("{kind}-{profile}"));
                assert_eq!(row["rust"], "pass");
                assert_eq!(row["c"], "pass");
                let lib = if kind.ends_with("static") {
                    "libweekend_probe.a"
                } else {
                    "libweekend_probe.dylib"
                };
                assert_eq!(
                    row["library_sha256"],
                    sha(&out.join(format!("c-{profile}")).join(lib))?
                );
            }
        }
        let commands = receipt["commands"].as_array().unwrap();
        let diagnostics = commands
            .iter()
            .filter_map(|r| r["expected_assertion"].as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            diagnostics,
            ["heap-use-after-free", "does not live long enough"]
        );
        assert_eq!(rows[11]["case"], "c-lifetime-mistake");
        assert_eq!(rows[12]["case"], "rust-lifetime-mistake");
        Ok(())
    }
}
#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    #[test]
    #[cfg(target_os = "macos")]
    fn offline_tool_selection_preserves_the_archive_before_a_failed_build() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "probe-selection")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let bin = root.join("bin");
        for name in ["uname", "rustc", "cargo", "ar", "cc", "odin"] {
            script(
                &bin.join(name),
                r#"case "$1" in
-a|-vV|--version|version) printf '%s\n' "${0##*/}" ;;
root) printf '%s' "$FIXTURE" ;;
-std=c11)
    while [ "$1" != -o ]; do shift; done
    printf compiled > "$2" ;;
rcs) test -f "$3"; echo fixture-stop >&2; exit 7 ;;
*) exit 8 ;;
esac"#,
            )?;
        }
        let arch = std::env::consts::ARCH;
        let archive = root.join(format!(
            "vendor/wgpu/lib/wgpu-macos-{arch}-release/lib/libwgpu_native.a"
        ));
        fs::create_dir_all(archive.parent().unwrap())?;
        fs::write(&archive, "fixture library")?;
        fs::create_dir_all(root.join("probe/c"))?;
        fs::create_dir_all(root.join("probe/include"))?;
        fs::write(root.join("probe/include/weekend_probe.h"), "header")?;
        fs::write(
            root.join("probe/c/weekend_probe.c"),
            "#include \"weekend_probe.h\"\nbody",
        )?;
        let output = root.join("build-stop");
        let result = run(
            &driver,
            Options {
                output: output.clone(),
                skip_odin: false,
                skip_wgpu: false,
            },
        );
        assert!(result.is_err());
        let receipt: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(receipt["passed"], false);
        assert_eq!(receipt["environment"]["skipped"], json!([]));
        assert_eq!(receipt["environment"]["wgpu_sha256"], sha(&archive)?);
        let last = receipt["commands"].as_array().unwrap().last().unwrap();
        assert_eq!(last["name"], "c-debug-archive");
        assert_eq!(last["exit_code"], 7);
        assert!(receipt["results"].as_array().unwrap().is_empty());
        assert!(!output.join("results.json").exists());
        let header = fs::read_to_string(output.join("amalgamated/weekend_probe.h"))?;
        assert!(header.starts_with("header\n"));
        assert!(header.contains("\nbody\n"));
        assert!(!header.contains("#include"));
        Ok(())
    }

    #[test]
    fn odin_consumer_accepts_duplicate_symbol_only_for_the_static_integration() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "probe-odin")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let bin = root.join("bin");
        script(
            &bin.join("odin"),
            r#"test "$1" = build
test "$4" = "-define:PROBE_LIB=../library"
case "$2" in
*-wgpu-source) printf 'duplicate symbol\n' >&2;exit 1;;
*) exec /bin/cp "$FIXTURE/bin/ok" "${3#-out:}" ;;
esac"#,
        )?;
        script(&bin.join("ok"), "exit 0")?;
        for name in ["odin/main", "integration/plain", "integration/wgpu"] {
            let file = root.join(format!("consumers/{name}.odin"));
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, name)?;
        }
        let mut c = Campaign::detached(&driver, &root.join("local"), "probe commands")?;
        let library = c.output.join("library");
        fs::write(&library, "fixture")?;
        c.evidence["results"] = json!([]);
        odin(&mut c, root, "rust-shared", &library, false)?;
        odin(&mut c, root, "rust-static", &library, true)?;
        assert_eq!(
            c.evidence["results"],
            json!([
                {"case":"rust-shared-plain","odin":"pass"},
                {"case":"rust-static-wgpu","odin":"duplicate-symbol failure"}
            ])
        );
        assert_eq!(
            c.evidence["commands"][2]["expected_assertion"],
            "duplicate symbol"
        );
        assert_eq!(
            c.evidence["commands"][2]["expected_assertion_stream"],
            "combined"
        );
        assert!(odin(&mut c, root, "rust-shared", &library, true).is_err());
        assert_eq!(c.evidence["results"].as_array().unwrap().len(), 2);
        Ok(())
    }
}
