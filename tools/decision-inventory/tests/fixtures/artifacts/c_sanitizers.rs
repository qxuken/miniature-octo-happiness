#[cfg(unix)]
use crate::support::os_is;

#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;
    use serde_json::Value;

    // Local shell transcripts model compiler outputs. No instrumented binary is built.
    #[test]
    fn shared_runtime_transcript_requires_four_calibrations_before_all_consumers() -> Result<()> {
        check_shared(std::env::consts::OS)
    }

    #[test]
    fn alternate_runtime_and_link_flags_match_the_selected_platform() -> Result<()> {
        let host = if cfg!(target_os = "macos") {
            "linux"
        } else {
            "macos"
        };
        crate::support::with_host(host, || check_shared(host))
    }

    fn check_shared(host: &str) -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "shared-runtime-transcript")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        let bin = root.join("bin");
        let extension = if host == "macos" { "dylib" } else { "so" };
        driver.env.insert(path("EXT"), path(extension));
        let runtime = root.join("runtime");
        fs::write(&runtime, "fixture")?;
        script(
            &bin.join("driver"),
            r#"case "${1-}" in
c-valid|rust-valid) exit 0 ;;
c-invalid|rust-invalid) echo 'AddressSanitizer: heap-buffer-overflow' >&2;exit 86 ;;
*/file.wdb) test "${0##*/}" = c-file ;;
'') test "${0##*/}" = c-memory || test "${0##*/}" = c-threads ;;
*) exit 9 ;;
esac"#,
        )?;
        script(
            &bin.join("clang"),
            r#"case "$1" in
--version) printf clang;exit ;;
-print-file-name=libclang_rt.asan*) printf '%s' "$FIXTURE/runtime";exit ;;
-std=c11) test "$7" = -fsanitize=address ;;
*) exit 8 ;;
esac
while [ "$#" -gt 2 ];do shift;done
test "$1" = -o
/bin/cp "$FIXTURE/bin/driver" "$2""#,
        )?;
        script(
            &bin.join("rustc"),
            r#"test "$1" = +fixture
if [ "$2" = -vV ];then printf 'host: fixture';exit;fi
test "$3 $4 $5" = '--crate-type=cdylib -Zsanitizer=address -Zexternal-clangrt'
test "$7" = "link-arg=$FIXTURE/runtime"
test "$9" = -o
printf calibration > "${10}""#,
        )?;
        script(
            &bin.join("cargo"),
            r#"test "$*" = '+fixture build --locked -Zbuild-std --lib --features crdt,replication --target fixture'
/bin/mkdir -p "$CARGO_TARGET_DIR/fixture/debug"
printf library > "$CARGO_TARGET_DIR/fixture/debug/libweekend_db.$EXT""#,
        )?;
        let out = root.join("receipt");
        let campaign = run(
            &driver,
            Options {
                output: out.clone(),
                cc: "clang".into(),
                toolchain: "fixture".into(),
            },
        );
        assert_eq!(campaign.err().map(|e| format!("{e:#}")), None);
        let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(report["passed"], true);

        assert_eq!(report["runtime"]["sha256"], sha(&runtime)?);
        let commands = report["commands"].as_array().unwrap();
        let runtime = commands
            .iter()
            .find(|c| c["name"] == "asan-runtime")
            .unwrap();
        let name = if host == "macos" {
            "libclang_rt.asan_osx_dynamic.dylib"
        } else {
            "libclang_rt.asan-fixture.so"
        };
        assert_eq!(runtime["argv"][1], format!("-print-file-name={name}"));
        let compiled = commands
            .iter()
            .filter(|c| c["argv"][1] == "-std=c11")
            .collect::<Vec<_>>();
        assert_eq!(compiled.len(), 4);
        for row in compiled {
            assert_eq!(
                row["argv"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::json!("-shared-libasan")),
                host == "linux"
            );
        }
        let lib = out.join(format!("build/fixture/debug/libweekend_db.{extension}"));
        assert_eq!(report["library"]["sha256"], sha(&lib)?);
        assert_eq!(
            report["calibration"],
            json!(
                ["c-valid", "rust-valid", "c-invalid", "rust-invalid"]
                    .map(|mode| json!({"mode":mode,"passed":true}))
            )
        );
        let digest = sha(&bin.join("driver"))?;
        assert_eq!(
            report["consumers"],
            json!(
                ["memory", "threads", "file"]
                    .map(|name| json!({"name":name,"sha256":digest,"passed":true}))
            )
        );
        Ok(())
    }
}
