#[cfg(unix)]
use crate::support::os_is;

// Observe the environment at launch. A system shell may remove loader
// variables before the scripted client can inspect them.
#[cfg(unix)]
fn launch(
    c: &mut Campaign<'_>,
    argv: Vec<OsString>,
    name: &str,
    expected: Option<&str>,
    timeout: f64,
    cwd: &Path,
) -> Result<String> {
    let native = matches!(name, "run-consumer-c" | "run-consumer-odin");
    let mac = os_is("macos");
    for (key, value, set) in [
        ("LD_DEBUG", "libs", native && !mac),
        ("DYLD_PRINT_LIBRARIES", "1", native && mac),
    ] {
        assert_eq!(
            c.env.get(OsStr::new(key)),
            set.then(|| path(value)).as_ref(),
            "{name} {key}"
        );
    }
    c.command_at(argv, name, expected, timeout, cwd)
}

#[cfg(test)]
mod tests_artifacts {
    fn run_worker(case: &str) -> Result<Value> {
        use crate::coverage::tests_artifacts::script;
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-worker")?;
        let root = tmp.path();
        let (mut driver, pkg) = trace_package(root)?;
        let seed = root.join("seed");
        fs::create_dir(&seed)?;
        driver.env.insert(path("PRIVATE_SEED"), path(&seed));
        driver.env.insert(path("MODE"), path(case));
        script(
            &root.join("bin/findmnt"),
            r#"
test "$1" = --json && test "$2" = --target
case "$MODE" in
    missing) printf '{}';;
    wrong) printf '{"filesystems":[{"fstype":"other"}]}';;
    *) printf '{"filesystems":[{"fstype":"ext4"}]}';;
esac
if [ "$MODE" = changed ]; then printf drift > "$PRIVATE_SEED/trace.bin"; fi
"#,
        )?;
        for dst in ["relocated-package", "relocated-source"] {
            copy_tree(&pkg, &seed.join(dst))?;
        }
        copy_tree(&root.join("tools/artifact-trace"), &seed.join("inputs"))?;
        let checkout = if case == "available" {
            root.to_owned()
        } else {
            root.join("absent")
        };
        write_json(
            &seed.join("context.json"),
            &json!({"original_checkout":checkout}),
        )?;
        fs::write(
            seed.join("trace.bin"),
            crate::trace_model::fixed(2)?.encode()?,
        )?;
        fs::copy(root.join("transcript"), seed.join("expected.txt"))?;
        let frozen = inventory(&seed, &[])?;
        write_json(&seed.join("seed-manifest.json"), &frozen)?;
        if case == "stale" {
            fs::write(seed.join("trace.bin"), "altered")?;
        }
        let output = root.join("worker");
        let opts = Options {
            package: None,
            source_package: None,
            output: output.clone(),
            odin: None,
            docker_image: None,
            worker: true,
        };
        let result = run(&driver, opts);
        if case == "stale" {
            assert!(result.is_err());
            assert!(!output.try_exists()?);
            return Ok(Value::Null);
        }
        let ok = case == "ok";
        assert_eq!(result.is_ok(), ok, "{case}: {result:?}");
        let receipt = delivery::read_json(&output.join("evidence.json"))?;
        assert!(
            receipt["scope"]
                .as_str()
                .is_some_and(|s| s.starts_with("offline worker"))
        );
        assert_eq!(receipt["passed"], ok);
        assert_eq!(receipt["verified"], ok);
        assert_eq!(
            delivery::read_json(&output.join("frozen-before.json"))?,
            json!(frozen)
        );
        if ok {
            assert_eq!(
                delivery::read_json(&output.join("frozen-after.json"))?,
                json!(frozen)
            );
            assert_eq!(receipt["frozen_inputs_verified"], true);
            assert_eq!(receipt["native"]["original_checkout_available"], false);
            assert_eq!(receipt["native"]["languages"], json!(["rust", "c"]));
            for name in ["build", "runtime"] {
                assert_eq!(
                    receipt["filesystem"][name]["filesystems"][0]["fstype"],
                    "ext4"
                );
            }
        } else {
            assert!(!output.join("frozen-after.json").try_exists()?);
            assert!(receipt["frozen_inputs_verified"].is_null());
        }
        Ok(receipt)
    }
    #[test]
    fn offline_detached_worker_binds_both_filesystems_and_rechecks_seed() -> Result<()> {
        let receipt = run_worker("ok")?;
        assert_eq!(
            receipt["native"]["transcript_sha256"]["rust"],
            crate::trace_model::EXPECTED_SHA256
        );
        Ok(())
    }
    #[test]
    fn offline_worker_rejects_drift_and_access_to_checkout() -> Result<()> {
        assert_eq!(run_worker("stale")?, Value::Null);
        for (case, why) in [
            ("wrong", "ext4"),
            ("missing", "findmnt records"),
            ("changed", "read-only seed changed"),
            ("available", "worker can access original checkout"),
        ] {
            let row = run_worker(case)?;
            assert!(
                row["error"].as_str().is_some_and(|e| e.contains(why)),
                "{case} {}",
                row["error"]
            );
        }
        Ok(())
    }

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
        fs::write(pkg.join("rust-source/Cargo.toml"), "[workspace]")?;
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
    printf 'other: %s/examples/rust_package/Cargo.toml\n' "$PWD" > "$8/release/other.d"
    if [ -f "$FIXTURE/original" ]; then
        printf 'target: %s/src/lib.rs\\n' "$FIXTURE" > "$8/$(/bin/cat "$FIXTURE/original")"
    fi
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
        let loader = if crate::support::Platform::host()? == crate::support::Platform::Mac {
            "dyld"
        } else {
            "calling init"
        };
        script(
            &bin.join("client"),
            &format!(
                r#"test -f "$1"; test "$3" = "$WEEKEND_DB_SOURCE_ID"
printf '{loader}: %s/relocated-package/%s\n' "$PWD" "$LIBRARY" >&2
if [ -f "$FIXTURE/change-source" ]; then printf changed > "$FIXTURE/alternate/$LIBRARY"; fi
exec /bin/cat "$FIXTURE/transcript""#
            ),
        )?;
        Ok((driver, pkg))
    }

    #[test]
    fn alternate_host_relocation_checks_the_loader_message_and_search_path() -> Result<()> {
        use crate::support::with_host;
        let mac = !cfg!(target_os = "macos");
        with_host(if mac { "macos" } else { "linux" }, || {
            let tmp = Scratch::new(&std::env::temp_dir(), "alternate-trace")?;
            let root = tmp.path();
            let (driver, pkg) = trace_package(root)?;
            let output = root.join("report");
            let opts = Options {
                package: Some(pkg),
                source_package: None,
                output: output.clone(),
                odin: None,
                docker_image: None,
                worker: false,
            };
            assert!(run(&driver, opts).is_ok());
            let evidence = delivery::read_json(&output.join("evidence.json"))?;
            let command = |name: &str| {
                evidence["commands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|c| c["name"] == name)
                    .unwrap()["argv"]
                    .clone()
            };
            let build = command("build-c");
            let inspect = command("dependencies-c");
            let (tool, flag, loader) = if mac {
                ("otool", "-L", "@loader_path")
            } else {
                ("readelf", "-d", "$ORIGIN")
            };
            assert_eq!(build[11], format!("-Wl,-rpath,{loader}/relocated-package"));
            assert_eq!(inspect[0], tool);
            assert_eq!(inspect[1], flag);
            Ok(())
        })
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
        let result = run(&driver, opts);
        assert!(result.is_ok());
        let receipt = delivery::read_json(&output.join("evidence.json"))?;
        for name in ["rustc", "cargo", "cc"] {
            let version = format!("{name}-version");
            assert_eq!(
                receipt["commands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|row| row["name"] == version)
                    .count(),
                1
            );
            assert_eq!(
                receipt["native"]["tool_binary_sha256"][name],
                sha(&root.join("bin").join(name))?
            );
        }
        for file in ["consumer.c", "odin/main.odin", "rust/src/main.rs"] {
            assert_eq!(
                fs::read_to_string(output.join("inputs").join(file))
                    .ok()
                    .as_deref(),
                Some(file)
            );
        }
        for lang in ["rust", "c", "odin"] {
            let row = format!("dependencies-{lang}");
            let calls = receipt["commands"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["name"] == row)
                .count();
            assert_eq!(calls, usize::from(lang != "rust"));
        }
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
    fn dependency_inventory_recurses_and_requires_each_file() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-deps")?;
        let root = tmp.path();
        let mut expected = vec![];
        for name in ["a.d", "b.d", "nested/c.d", "nested/d.d"] {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(&path, "item")?;
            expected.push(path);
        }
        expected.sort();
        let mut deps = dep_files(root)?;
        deps.sort();
        assert_eq!(deps, expected);
        Ok(())
    }
    #[test]
    fn a_relocated_trace_rechecks_the_source_package_and_all_compiler_inputs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-drift")?;
        let root = tmp.path();
        let (driver, pkg) = trace_package(root)?;
        let source = root.join("alternate");
        copy_tree(&pkg, &source)?;
        let attempt = |name: &str| {
            run(
                &driver,
                Options {
                    package: Some(pkg.clone()),
                    source_package: Some(source.clone()),
                    output: root.join(name),
                    odin: None,
                    docker_image: None,
                    worker: false,
                },
            )
        };
        assert_eq!(attempt("clean").err().map(|e| e.to_string()), None);
        // Exercise both positions regardless of directory enumeration order.
        for (name, file) in [("flat", "consumer.d"), ("nested", "release/other.d")] {
            fs::write(root.join("original"), file)?;
            let expected = dunce::canonicalize(root)?
                .join(name)
                .join("cargo-target")
                .join(file);
            assert_eq!(
                attempt(name).err().map(|e| e.to_string()),
                Some(format!(
                    "compiler consumed original checkout: {}",
                    expected.display()
                ))
            );
        }
        fs::remove_file(root.join("original"))?;
        fs::write(root.join("change-source"), "")?;
        assert_eq!(
            attempt("changed").err().map(|e| e.to_string()).as_deref(),
            Some("package inventory or payload mismatch")
        );
        fs::remove_file(root.join("change-source"))?;
        fs::write(
            source.join("rust-source/examples/rust_package/Cargo.toml"),
            "[package]\npublish=true",
        )?;
        let mut manifest = delivery::read_json(&source.join("manifest.json"))?;
        manifest["sha256"] = json!(inventory(&source, &["manifest.json"])?);
        write_json(&source.join("manifest.json"), &manifest)?;
        assert_eq!(
            attempt("publishable")
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("packaged Rust crate must declare publish=false")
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

    #[test]
    fn detached_copyback_rechecks_the_seed_and_retires_both_private_names() -> Result<()> {
        detached_copyback(false)
    }

    #[test]
    fn offline_controller_checks_the_worker_transcript_and_cleanup_before_acceptance() -> Result<()>
    {
        detached_copyback(true)
    }

    fn detached_copyback(controller: bool) -> Result<()> {
        use crate::coverage::tests_artifacts::script;
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-seed")?;
        let root = tmp.path();
        let (driver, package) = trace_package(root)?;
        // stage_runner uses Git directly. Restrict its input to the tiny local
        // workspace; no credentials, remote, commit or running container.
        fs::create_dir(root.join("xtask"))?;
        fs::write(root.join("xtask/Cargo.toml"), "[package]")?;
        fs::write(root.join("Cargo.lock"), "locked")?;
        for args in [
            &["init", "-q"][..],
            &["add", "Cargo.toml", "Cargo.lock", "xtask"][..],
        ] {
            let status = std::process::Command::new("git")
                .current_dir(root)
                .args(args)
                .status()?;
            assert!(status.success());
        }
        let bin = root.join("bin");
        script(
            &bin.join("cargo"),
            r#"test "$1 $2 $3" = 'vendor --offline --locked'
while [ "$#" -gt 1 ];do shift;done
/bin/mkdir "$1"
printf vendor > "$1/crate""#,
        )?;
        // Replay the copyback protocol with a fixture directory as the
        // worker's only filesystem. A real daemon is never contacted.
        let mut native = json!({"original_checkout_available":false});
        if controller {
            let expected = sha(&root.join("transcript"))?;
            native["transcript_sha256"] = json!({"rust":expected,"c":expected,"odin":expected});
        }
        fs::write(root.join("native"), native.to_string())?;
        script(
            &bin.join("docker"),
            r#"case "$1" in
image) test "$2" = inspect; printf '%s' "$4";;
volume)
    case "$2" in
    create) printf '%s' "$3" > "$FIXTURE/volume";;
    rm) test "$3" = "$(/bin/cat "$FIXTURE/volume")"; printf '%s' "$3" > "$FIXTURE/retired-volume";;
    ls) printf 'unrelated-volume\n';;
    *) exit 1;;
    esac ;;
run)
    test "$2 $3 $5" = '--pull=never --name --network=none'
    printf '%s' "$4" > "$FIXTURE/container" ;;
cp)
    test "$2" = "$(/bin/cat "$FIXTURE/container"):/private-volume/result"
    seed="${3%/*}/seed"
    /bin/cp -R "$seed" "$3"
    /bin/mv "$3/seed-manifest.json" "$FIXTURE/received"
    printf '{"passed":true,"verified":true,"frozen_inputs_verified":true,"native":' > "$3/evidence.json"
    /bin/cat "$FIXTURE/native" >> "$3/evidence.json"
    printf ',"artifact_sha256":' >> "$3/evidence.json"
    /bin/cat "$FIXTURE/received" >> "$3/evidence.json"
    printf '}\n' >> "$3/evidence.json" ;;
rm) test "$2" = -f; test "$3" = "$(/bin/cat "$FIXTURE/container")"; printf '%s' "$3" > "$FIXTURE/retired-container";;
ps) printf 'unrelated-container\n';;
*) exit 1;;
esac"#,
        )?;
        let image = format!("sha256:{}", "a1".repeat(32));
        if controller {
            let output = root.join("controller");
            let result = run(
                &driver,
                Options {
                    package: Some(package),
                    source_package: None,
                    output: output.clone(),
                    odin: None,
                    docker_image: Some(image),
                    worker: false,
                },
            );
            assert_eq!(result.err().map(|e| format!("{e:#}")), None);
            let report = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(report["verified"], true);
            assert_eq!(report["native"], native);
            assert_eq!(report["docker"]["cleanup_verified"], true);
            assert_eq!(
                report["worker_evidence_sha256"],
                sha(&output.join("linux-result/evidence.json"))?
            );
            return Ok(());
        }
        let redirected = root.join("redirected");
        let invalid = run(
            &driver,
            Options {
                package: Some(package.clone()),
                source_package: None,
                output: redirected.clone(),
                odin: None,
                docker_image: Some("latest".to_owned()),
                worker: false,
            },
        );
        assert!(invalid.is_err_and(|e| e.to_string() == "immutable local Docker image required"));
        let invalid_proof = delivery::read_json(&redirected.join("evidence.json"))?;
        assert_eq!(invalid_proof["passed"], false);
        assert!(invalid_proof["native"].is_null());
        let work = root.join("replay");
        let mut c = Campaign::detached(&driver, &work, "local transcript")?;
        for dir in ["relocated-package", "relocated-source"] {
            copy_tree(&package, &work.join(dir))?;
        }
        copy_tree(&root.join("tools/artifact-trace"), &work.join("inputs"))?;
        for name in ["context.json", "trace.bin", "expected.txt"] {
            fs::write(work.join(name), name)?;
        }
        for bad in ["latest", &format!("sha256:{}", "Z".repeat(64))] {
            assert!(docker(&mut c, bad, "source").is_err());
        }
        let response = docker(&mut c, &image, "source");
        assert_eq!(
            response.map_err(|error| format!("{error:#}")),
            Ok(json!({"original_checkout_available":false}))
        );
        assert_eq!(c.evidence["docker"]["cleanup_verified"], true);
        assert_eq!(c.evidence["docker"]["image"], image);
        let received = delivery::read_json(&root.join("received"))?;
        for name in ["context.json", "trace.bin", "expected.txt"] {
            assert_eq!(received[name], sha(&work.join(name))?, "{name}");
        }
        assert_eq!(
            c.evidence["docker"]["seed_sha256"],
            sha(&root.join("received"))?
        );
        assert_eq!(
            c.evidence["worker_evidence_sha256"],
            sha(&work.join("linux-result/evidence.json"))?
        );
        for kind in ["volume", "container"] {
            let name = fs::read_to_string(root.join(format!("retired-{kind}")))?;
            assert_eq!(c.evidence["docker"][kind], name);
        }
        Ok(())
    }

    #[test]
    fn cleanup_needs_absence_even_when_both_removals_returned_success() -> Result<()> {
        use crate::coverage::tests_artifacts::{fixture, script};
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-retirement")?;
        let root = tmp.path();
        let run = fixture(root)?;
        script(
            &root.join("bin/docker"),
            r#"case "$1" in
ps) printf '%s\n' "$CONTAINER";;
volume) printf '%s\n' "$VOLUME";;
*) exit 9 ;;
esac"#,
        )?;
        for (index, (name, volume, rc, ok)) in [
            ("trace", "other", 0, false),
            ("other", "data", 0, false),
            ("other", "other", 2, false),
            ("other", "other", 1, true),
        ]
        .into_iter()
        .enumerate()
        {
            let mut c = Campaign::detached(&run, &root.join(index.to_string()), "offline cleanup")?;
            c.env.insert(path("CONTAINER"), path(name));
            c.env.insert(path("VOLUME"), path(volume));
            let command = cmd(["/bin/sh", "-c", &format!("exit {rc}")]);
            let observed = docker_retire(&mut c, "trace", "data", [command.clone(), command]);
            assert_eq!(observed.is_ok(), ok, "{index} {observed:?}");
            for label in ["cleanup-0", "cleanup-1"] {
                assert_eq!(c.evidence[label]["returncode"], rc);
                assert_eq!(c.evidence[label]["cleanup_verified"], true);
            }
        }
        Ok(())
    }
    #[test]
    fn vendor_overlay_checks_every_manifest_before_starting_tools() -> Result<()> {
        for (contents, reason) in [
            (
                "[package]\npublish=true",
                "packaged Rust crate must declare publish=false",
            ),
            ("[package", "unclosed table"),
        ] {
            let tmp = Scratch::new(&std::env::temp_dir(), "trace-overlay")?;
            let root = tmp.path();
            let (driver, pkg) = trace_package(root)?;
            let work = root.join("work");
            let mut campaign = Campaign::detached(&driver, &work, "overlay validation")?;
            assert_eq!(
                local(&mut campaign, &work, "fixture", None)
                    .unwrap_err()
                    .to_string(),
                "package is not for the native platform"
            );
            copy_tree(&pkg, &work.join("relocated-package"))?;
            copy_tree(&pkg, &work.join("relocated-source"))?;
            copy_tree(&root.join("tools/artifact-trace"), &work.join("inputs"))?;
            fs::create_dir_all(work.join("vendor"))?;
            let source = work.join("relocated-source/rust-source");
            fs::write(source.join("Cargo.toml"), "[workspace]")?;
            fs::create_dir_all(source.join("z-unused"))?;
            fs::write(source.join("z-unused/Cargo.toml"), contents)?;
            let err = local(&mut campaign, &work, "fixture", None).unwrap_err();
            assert!(err.to_string().contains(reason), "{err}");
            let overlay = work.join("source-overlay");
            let config_path = overlay.join(".cargo/config.toml");
            assert!(config_path.is_file());
            let config: toml::Table = toml::from_str(&fs::read_to_string(config_path)?)?;
            assert_eq!(
                config["source"]["trace-vendor"]["directory"].as_str(),
                work.join("vendor").to_str()
            );
            assert!(campaign.evidence["commands"].as_array().unwrap().is_empty());
            assert!(!source.join(".cargo").exists());
            assert_eq!(
                fs::read_to_string(source.join("examples/rust_package/src/main.rs"))?,
                "displaced source"
            );
        }
        Ok(())
    }
}

#[cfg(all(unix, test))]
fn fixture_seed(run: &Run) -> &Path {
    let seed = Path::new(&run.env[OsStr::new("PRIVATE_SEED")]);
    assert_eq!(seed, run.root.join("seed"));
    seed
}
