#[cfg(test)]
pub(crate) mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::PermissionsExt;

    // Exercise only the orchestration and acceptance rules. These local
    // programs describe a synthetic transcript, never a measured toolchain.
    pub(crate) fn script(file: &Path, body: &str) -> Result<()> {
        fs::write(file, format!("#!/bin/sh\nset -eu\n{body}\n"))?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
        Ok(())
    }
    pub(crate) fn fixture(root: &Path) -> Result<Run> {
        let bin = root.join("bin");
        let llvm = root.join("lib/rustlib/fixture/bin");
        for dir in [&bin, &llvm, &root.join("tools"), &root.join("src")] {
            fs::create_dir_all(dir)?;
        }
        fs::write(root.join("tools/coverage-fixture.rs"), "fixture")?;
        fs::write(root.join("src/lib.rs"), "pub fn sample() {}")?;
        fs::write(root.join("Cargo.toml"), "[package]\nname='demo'\n")?;
        script(
            &bin.join("git"),
            r#"case "$1" in rev-parse) printf fixture;; status) :;; *) exit 7;; esac"#,
        )?;
        script(
            &bin.join("rustc"),
            r#"case "$*" in
*-vV) printf 'synthetic compiler\nhost: fixture' ;;
*'--print cfg') : ;;
*'--print sysroot') printf '%s' "$FIXTURE" ;;
*'coverage-fixture.rs -o '*)
    while [ "$#" -gt 1 ]; do shift; done
    /bin/cp "$FIXTURE/bin/calibration" "$1" ;;
*) exit 8 ;;
esac"#,
        )?;
        script(
            &bin.join("calibration"),
            r#"printf '%s' "$1" > "$LLVM_PROFILE_FILE""#,
        )?;
        script(
            &bin.join("driver"),
            r#"RAW_STEM=${LLVM_PROFILE_FILE%/*}
raw="$RAW_STEM/$$-test.profraw"
printf parent > "$raw"
if [ -n "$LAUNCH" ]; then printf child > "$RAW_STEM/1-child.profraw"; printf worker > "$WDB_TEST_COVERAGE_LAUNCHES/1"; fi
printf 'test result: ok. %s passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n' "$PASSED""#,
        )?;
        script(
            &bin.join("cargo"),
            r#"case "$*" in
*metadata*) exec /bin/cat "$FIXTURE/packages" ;;
*--no-run*) exec /bin/cat "$FIXTURE/build" ;;
*test*) printf raw > "$LLVM_PROFILE_FILE" ;;
*) exit 9 ;;
esac"#,
        )?;
        script(
            &llvm.join("llvm-profdata"),
            r#"test "$1" = merge
while [ "$#" -gt 2 ]; do shift; done
test "$1" = -o
printf merged > "$2""#,
        )?;
        script(
            &llvm.join("llvm-cov"),
            r#"case "$1" in
--version) printf synthetic ;;
report) printf '%s' "$*" ;;
show) printf '%s' "$*" ;;
export)
  case "$*" in
    */calibration/partial.profdata*) b=2; m=0 ;;
    */calibration/branch-complete.profdata*) b=6; m=2 ;;
    */calibration/complete.profdata*) b=6; m=3 ;;
    *) exec /bin/cat "$FIXTURE/export" ;;
  esac
  printf '{"data":[{"totals":{"branches":{"count":6,"covered":%s},"mcdc":{"count":3,"covered":%s}}}]}' "$b" "$m" ;;
*) exit 10 ;;
esac"#,
        )?;
        let package =
            json!({"id":"example","name":"sample","manifest_path":root.join("Cargo.toml")});
        fs::write(
            root.join("packages"),
            json!({"packages":[package]}).to_string(),
        )?;
        let object = |file: &str, test: bool| json!({"reason":"compiler-artifact","executable":bin.join(file),"profile":{"test":test},"target":{"name":file,"kind":["bin"]},"package_id":"example"});
        let driver = object("driver", true);
        let other = object("calibration", false);
        fs::write(
            root.join("build"),
            format!(
                "{other}\n{driver}\n{driver}\n{{\"reason\":\"build-finished\",\"success\":true}}\n"
            ),
        )?;
        let totals = json!({"branches":{"count":6,"covered":4},"lines":{"count":3,"covered":3},"mcdc":{"count":3,"covered":2}});
        fs::write(
            root.join("export"),
            json!({"data":[{"totals":totals,"files":[{"filename":"src/lib.rs"}]}]}).to_string(),
        )?;
        let mut run = Run::new(root.into());
        run.env.clear();
        run.env.insert(path("PATH"), path(bin));
        run.env.insert(path("FIXTURE"), path(root));
        run.env.insert(path("PASSED"), path("2"));
        run.env.insert(path("LAUNCH"), path(""));
        Ok(run)
    }

    #[test]
    fn line_report_keeps_individual_objects_and_rejects_a_missing_executable() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "line-objects")?;
        let root = temp.path();
        let driver = fixture(root)?;
        let options = |name: &str| Options {
            mode: Mode::Line,
            toolchain: None,
            scope: Scope::Library,
            fixture_only: false,
            output: Some(name.into()),
        };
        run(&driver, options("success"))?;
        let read = |label: &str| -> Result<Value> {
            Ok(serde_json::from_slice(&fs::read(
                root.join(label).join("evidence.json"),
            )?)?)
        };
        let row = read("success")?;
        assert_eq!(row["status"], "measured");
        assert_eq!(
            row["objects"],
            json!([root.join("bin/calibration"), root.join("bin/driver")])
        );
        assert_eq!(row["measured_files"], json!(["src/lib.rs"]));
        assert_eq!(row["totals"]["lines"]["covered"], 3);
        assert_eq!(row["scope"], "library");
        assert!(fs::read_to_string(root.join("success/report.txt"))?.contains(" -object "));
        fs::write(
            root.join("build"),
            r#"{"reason":"compiler-artifact","executable":null}"#,
        )?;
        assert!(
            run(&driver, options("bad"))
                .unwrap_err()
                .to_string()
                .contains("no executable test artifacts")
        );
        assert_eq!(read("bad")?["status"], "rejected");
        Ok(())
    }

    #[test]
    fn independent_effects_are_calibrated_before_workspace_reporting() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "calibration")?;
        let root = temp.path();
        let driver = fixture(root)?;
        run(
            &driver,
            Options {
                mode: Mode::Mcdc,
                scope: Scope::Workspace,
                toolchain: Some("fixture".into()),
                fixture_only: false,
                output: None,
            },
        )?;
        let output = root.join("target/coverage-mcdc");
        let row: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(row["passed"], true);
        assert_eq!(row["scope"], "workspace");
        assert_eq!(row["mode"], "mcdc");
        for (case, b, m) in [
            ("partial", 2, 0),
            ("branch-complete", 6, 2),
            ("complete", 6, 3),
        ] {
            assert_eq!(row["calibration"][case]["branches"]["covered"], b);
            assert_eq!(row["calibration"][case]["mcdc"]["covered"], m);
            assert_eq!(
                fs::read_to_string(output.join(format!("calibration/{case}.profraw")))?,
                case
            );
        }
        assert_eq!(row["totals"]["mcdc"]["covered"], 2);
        let report = fs::read_to_string(output.join("report.txt"))?;
        assert!(report.contains("--show-branch-summary"));
        assert!(report.contains("--show-mcdc-summary"));
        Ok(())
    }
}
