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
        let status = run(
            &driver,
            Options {
                skip_odin: true,
                skip_wgpu: true,
                output: out.clone(),
            },
        );
        assert!(status.is_ok(), "{status:?}");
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
    // The full compiler matrix costs dozens of child executions. Here, only
    // an opted-in local test gets recorded command replies and inert files.
    // The earlier end-to-end fixtures still use the real command supervisor.
    thread_local! { static SCRIPT:std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    impl Campaign<'_> {
        pub(super) fn toolcmd(
            &mut self,
            args: Vec<OsString>,
            name: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String> {
            if !SCRIPT.get() {
                return self.command(args, name, expected, timeout);
            }
            ensure!(expected.is_none(), "unexpected scripted assertion");
            let argv = args
                .iter()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            let mut stdout = String::new();
            let mut stderr = "";
            match argv.as_slice() {
                ["odin", "root"] => stdout = self.run.root.to_str().unwrap().to_string(),
                [tool, "--version" | "version" | "-a" | "-vV"] => stdout = (*tool).into(),
                ["ar", "rcs", dest, object] => {
                    ensure!(Path::new(object).is_file(), "missing compiler output");
                    ensure!(Path::new(dest).starts_with(&self.output));
                    fs::write(dest, "C archive")?;
                    if self.output.ends_with("changed") {
                        let archive = self.run.root.join(format!(
                            "vendor/wgpu/lib/wgpu-macos-{}-release/lib/libwgpu_native.a",
                            std::env::consts::ARCH
                        ));
                        fs::write(archive, "updated fixture")?;
                    }
                }
                [
                    "cargo",
                    "build",
                    "--offline",
                    "--locked",
                    "--manifest-path",
                    _,
                    flags @ ..,
                ] => {
                    let mode = match flags {
                        [] => "debug",
                        ["--release"] => "release",
                        _ => anyhow::bail!("unsupported build options"),
                    };
                    let dest = self.output.join("rust-target").join(mode);
                    fs::create_dir_all(&dest)?;
                    for file in ["libweekend_probe.a", "libweekend_probe.dylib"] {
                        fs::write(dest.join(file), format!("{mode}/{file}"))?;
                    }
                }
                ["odin", "build", source, out, define, _] => {
                    let source = Path::new(source);
                    let library = define
                        .strip_prefix("-define:PROBE_LIB=")
                        .context("missing integration input")?;
                    ensure!(source.join(library).is_file(), "missing staged library");
                    let stage = fs::read_to_string(source.join("integration.odin"))?;
                    if stage == "wgpu" && library.contains("rust-target") && library.ends_with(".a")
                    {
                        stderr = "duplicate symbol";
                    } else {
                        let binary =
                            Path::new(out.strip_prefix("-out:").context("missing Odin output")?);
                        ensure!(binary.starts_with(&self.output));
                        fs::write(binary, "Odin output")?;
                    }
                }
                ["rustc", ..] if name == "rust-lifetime-mistake" => {
                    stderr = "does not live long enough"
                }
                ["rustc" | "cc", ..] => {
                    let dest = argv
                        .windows(2)
                        .find(|w| w[0] == "-o")
                        .context("missing output path")?[1];
                    ensure!(Path::new(dest).starts_with(&self.output));
                    fs::write(dest, name)?;
                }
                [file] if Path::new(file).is_file() => {
                    if name == "c-lifetime-mistake" {
                        stderr = "heap-use-after-free";
                    }
                }
                _ => anyhow::bail!("unexpected command {name}"),
            }
            let code = i32::from(!stderr.is_empty());
            let report = crate::supervise::Report {
                returncode: Some(code),
                cleanup_verified: true,
                failure: (code != 0).then(|| format!("child exit Some({code})")),
                stdout_bytes: stdout.len() as u64,
                stderr_bytes: stderr.len() as u64,
                ..Default::default()
            };
            fs::write(self.output.join(format!("{name}.stdout.log")), &stdout)?;
            fs::write(self.output.join(format!("{name}.stderr.log")), stderr)?;
            self.evidence["commands"].as_array_mut().unwrap().push(json!({"name":name,"argv":argv,"supervision":report,"scripted":true,"passed":code==0,"exit_code":code}));
            ensure!(code == 0, "scripted diagnostic");
            Ok(stdout)
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn archive_bound_matrix_checks_every_odin_and_wgpu_outcome() -> Result<()> {
        matrix(false)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn final_archive_check_rejects_drift_after_a_complete_matrix() -> Result<()> {
        matrix(true)
    }

    #[cfg(target_os = "macos")]
    fn matrix(change: bool) -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "matrix")?;
        let root = temp.path();
        let driver = fixture(root)?;
        for tool in ["cc", "ar", "odin", "uname"] {
            script(&root.join("bin").join(tool), "exit 7")?;
        }
        let arch = std::env::consts::ARCH;
        let archive = root.join(format!(
            "vendor/wgpu/lib/wgpu-macos-{arch}-release/lib/libwgpu_native.a"
        ));
        fs::create_dir_all(archive.parent().unwrap())?;
        fs::write(&archive, "fixture archive")?;
        for (file, contents) in [
            ("include/weekend_probe.h", "header"),
            ("c/weekend_probe.c", "body"),
            ("consumers/odin/main.odin", "main"),
            ("consumers/integration/wgpu.odin", "wgpu"),
            ("consumers/integration/plain.odin", "plain"),
        ] {
            let file = root.join("probe").join(file);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, contents)?;
        }
        for skip_wgpu in [false, true] {
            let output = root.join(if change {
                "changed"
            } else if skip_wgpu {
                "plain"
            } else {
                "integrated"
            });
            SCRIPT.set(true);
            let result = run(
                &driver,
                Options {
                    skip_odin: false,
                    skip_wgpu,
                    output: output.clone(),
                },
            );
            SCRIPT.set(false);
            if change {
                assert_eq!(
                    result.err().map(|e| e.to_string()).as_deref(),
                    Some("wgpu archive changed")
                );
                let proof: serde_json::Value =
                    serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
                assert_eq!(proof["passed"], false);
                assert_eq!(proof["results"].as_array().unwrap().len(), 29);
                return Ok(());
            }
            assert_eq!(result.err().map(|error| format!("{error:#}")), None);
            let proof: serde_json::Value =
                serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
            assert_eq!(proof["passed"], true);
            let env = &proof["environment"];
            assert_eq!(env["odin"], "odin");
            assert_eq!(env["platform"], "uname");
            for name in ["rustc", "cargo", "cc"] {
                assert_eq!(env[name], name);
            }
            if skip_wgpu {
                assert_eq!(env["skipped"], json!(["wgpu"]));
                assert!(env.get("wgpu_sha256").is_none());
            } else {
                assert_eq!(env["skipped"], json!([]));
                assert_eq!(env["wgpu_sha256"], sha(&archive)?);
            }
            let rows = proof["results"].as_array().unwrap();
            let stride = if skip_wgpu { 1 } else { 2 };
            assert_eq!(rows.len(), 13 + 8 * stride);
            for (i, base) in rows[..8].iter().enumerate() {
                let label = base["case"].as_str().unwrap();
                let index = 13 + i * stride;
                assert_eq!(rows[index]["case"], format!("{label}-plain"));
                assert_eq!(rows[index]["odin"], "pass");
                if !skip_wgpu {
                    assert_eq!(rows[index + 1]["case"], format!("{label}-wgpu"));
                    assert_eq!(
                        rows[index + 1]["odin"],
                        if label.starts_with("rust-static-") {
                            "duplicate-symbol failure"
                        } else {
                            "pass"
                        }
                    );
                }
            }
            let commands = proof["commands"].as_array().unwrap();
            let failures = commands.iter().filter(|r| r["exit_code"] == 1).count();
            assert_eq!(failures, if skip_wgpu { 2 } else { 4 });
            let builds = commands
                .iter()
                .filter(|r| r["argv"][0] == "cargo" && r["argv"][1] == "build")
                .collect::<Vec<_>>();
            assert_eq!(builds.len(), 2);
            assert_eq!(builds[0]["argv"].as_array().unwrap().len(), 6);
            assert_eq!(builds[1]["argv"][6], "--release");
        }
        fs::remove_file(root.join("bin/ar"))?;
        let output = root.join("without-ar");
        let rejected = run(
            &driver,
            Options {
                skip_odin: true,
                skip_wgpu: true,
                output: output.clone(),
            },
        );
        assert_eq!(
            rejected.err().map(|e| e.to_string()).as_deref(),
            Some("missing tool ar; select only applicable explicit skips")
        );
        assert!(!output.exists());
        Ok(())
    }
    #[test]
    fn static_rust_consumers_bind_exact_native_libraries_in_both_languages() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "probe-flags")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let bin = root.join("bin");
        for name in ["cc", "rustc"] {
            script(
                &bin.join(name),
                r#"while [ "$1" != -o ]; do shift; done
exec /bin/cp "$FIXTURE/bin/ok" "$2""#,
            )?;
        }
        script(&bin.join("ok"), "exit 0")?;
        let mut c = Campaign::detached(&driver, &root.join("probe-commands"), "probe flags")?;
        c.evidence["results"] = json!([]);
        let lib = c.output.join("library");
        fs::write(&lib, "data")?;
        let native = [
            "-framework",
            "Security",
            "-framework",
            "CoreFoundation",
            "-liconv",
        ];
        for (index, label) in ["rust-static", "rust-shared"].into_iter().enumerate() {
            let static_link = index == 0;
            let status = consumers(&mut c, root, label, &lib, static_link);
            assert!(status.is_ok(), "{status:?}");
            let c_args = c.evidence["commands"][index * 4]["argv"]
                .as_array()
                .unwrap();
            let rust_args = c.evidence["commands"][index * 4 + 2]["argv"]
                .as_array()
                .unwrap();
            let expected = if static_link { &native[..] } else { &[] };
            let after_lib = c_args.iter().position(|s| s == &json!(lib)).unwrap() + 1;
            assert_eq!(
                &c_args[after_lib..c_args.len() - 3],
                json!(expected).as_array().unwrap()
            );
            let links = rust_args
                .iter()
                .filter_map(|s| s.as_str()?.strip_prefix("link-arg="))
                .collect::<Vec<_>>();
            assert_eq!(links[0], lib.to_str().unwrap());
            assert_eq!(&links[2..], expected);
            assert_eq!(c.evidence["results"][index]["library_sha256"], sha(&lib)?);
        }
        Ok(())
    }
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    #[test]
    #[cfg(target_os = "macos")]
    fn offline_tool_selection_preserves_the_archive_before_a_failed_build() -> Result<()> {
        check_arch(std::env::consts::ARCH)
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn offline_tool_selection_uses_the_other_architecture_archive() -> Result<()> {
        let arm = !cfg!(target_arch = "aarch64");
        let old = ARM.replace(arm);
        let result = check_arch(if arm { "aarch64" } else { "x86_64" });
        ARM.set(old);
        result
    }

    #[cfg(target_os = "macos")]
    fn check_arch(arch: &str) -> Result<()> {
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
        for name in ["platform", "rustc", "cargo", "cc", "odin"] {
            assert!(
                receipt["environment"][name]
                    .as_str()
                    .is_some_and(|s| !s.is_empty()),
                "{name}"
            );
        }
        fs::remove_file(&archive)?;
        let out = root.join("plain-stop");
        let rejected = run(
            &driver,
            Options {
                output: out.clone(),
                skip_odin: false,
                skip_wgpu: true,
            },
        );
        assert!(rejected.is_err());
        let plain: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(plain["environment"]["skipped"], json!(["wgpu"]));
        assert_eq!(plain["environment"]["odin"], "odin");
        assert!(plain["environment"].get("wgpu_archive").is_none());
        assert_eq!(
            plain["commands"].as_array().unwrap().last().unwrap()["name"],
            "c-debug-archive"
        );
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

#[cfg(all(test, unix))]
thread_local! {
    static ARM: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_arch = "aarch64")) };
}
#[cfg(all(test, unix))]
fn arm64() -> bool {
    ARM.get()
}
