#[cfg(test)]
pub(crate) mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn publication_rechecks_patches_streams_and_binary_digests_across_profiles() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "windows-logical-receipt")?;
        let src = scratch.path().join("src");
        let dir = scratch.path().join("output");
        fs::create_dir_all(src.join("xtask/tests"))?;
        fs::create_dir_all(src.join("src/storage/logical"))?;
        let original = include_str!("../../../src/storage/logical/stream.rs");
        let registry = windows::PUBLICATION_CASES;
        let data = parse_inventory(registry)?;
        let names: Vec<_> = data.cases.iter().map(|c| &c.name).collect();
        fs::write(
            src.join("xtask/tests/mutations-windows-logical.json"),
            registry,
        )?;
        fs::write(src.join("src/storage/logical/stream.rs"), original)?;
        let manifest = json!({"revision":"abc","tree":"def","r1":{"windows_publication":{"required":true,"cases":names,"profiles":["debug","release"]}}});
        let pin = write_transcript(&src, &dir, registry, &data, original, None, ["abc", "def"])?;
        let replay = || publication(&src, &manifest, &dir, &pin);
        let report = replay();
        assert!(
            matches!(&report, Ok(row) if row["cases"] == 2 && row["commands"] == 17),
            "{report:?}"
        );
        for path in [
            format!("patches/{}.mutant.rs", names[0]),
            "git-head-after.stdout".into(),
            format!("binaries/{}-release-mutant.exe", names[1]),
        ] {
            let file = dir.join(path);
            let saved = fs::read(&file)?;
            fs::write(&file, b"changed")?;
            assert!(replay().is_err());
            fs::write(file, saved)?;
        }
        Ok(())
    }

    // Both controller types use the same captured-command layout. Inert
    // bytes stand in for executable files. No process is launched.
    fn write_transcript(
        src: &Path,
        dir: &Path,
        registry: &str,
        data: &Inventory,
        original: &str,
        profile: Option<&str>,
        [revision, tree]: [&str; 2],
    ) -> Result<String> {
        fs::create_dir_all(dir.join("binaries"))?;
        fs::create_dir_all(dir.join("patches"))?;
        let inventory = qualification_inventory(src, &[])?;
        let names: Vec<_> = data.cases.iter().map(|c| &c.name).collect();
        let coordinator = profile.is_some();
        let profiles = profile.map_or_else(|| vec!["debug", "release"], |p| vec![p]);
        let files = inventory
            .keys()
            .map(|name| format!("{name}\0"))
            .collect::<String>();
        let files = files.as_str();
        let root = r"C:\checkout";
        let output = if coordinator {
            format!(r"{root}\target\r1\mutations")
        } else {
            format!(r"{root}\target\windows-publication")
        };
        let mut commands = vec![];
        let mut log = |label: &str,
                       args: &str,
                       cwd: &str,
                       stdout: &str,
                       mutant: bool|
         -> Result<()> {
            let argv: Vec<_> = args
                .split_whitespace()
                .map(|arg| json!({"Windows":arg.encode_utf16().collect::<Vec<_>>()}))
                .collect();
            fs::write(dir.join(format!("{label}.stdout")), stdout)?;
            fs::write(dir.join(format!("{label}.stderr")), [])?;
            commands.push(json!({"argv":argv,"cwd":cwd,"stdout_sha256":digest(stdout.as_bytes()),"stderr_sha256":digest(&[]),
                 "report":{"exit":if mutant{101}else{0},"cleanup_verified":true,"failure":null,"timed_out":false,"stopped":false,"output_exceeded":false,"pid":7,"creation_time_100ns":1,"seconds":0.2}}));
            Ok(())
        };
        log("git-head", "git rev-parse HEAD", root, revision, false)?;
        log("git-tree", "git rev-parse HEAD^{tree}", root, tree, false)?;
        log(
            "git-parents",
            "git show -s --format=%P HEAD",
            root,
            "xyz",
            false,
        )?;
        log("git-dirty", "git status --porcelain", root, "", false)?;
        let version = |tool: &str| {
            format!("{tool} 1.100.0 (fixture)\nhost: x86_64-pc-windows-msvc\nrelease: 1.100.0\n")
        };
        for tool in ["rustc", "cargo"] {
            log(
                tool,
                &format!("{tool} +1.100.0 -vV"),
                root,
                &version(tool),
                false,
            )?;
        }
        log("git-files", FILES, root, files, false)?;
        let mut results = Vec::new();
        for case in &data.cases {
            let changed = original.replacen(&case.old, &case.new, 1);
            fs::write(
                dir.join(format!("patches/{}.original.rs", case.name)),
                original,
            )?;
            fs::write(
                dir.join(format!("patches/{}.mutant.rs", case.name)),
                &changed,
            )?;
            for &profile in &profiles {
                for mutant in [false, true] {
                    let label = format!(
                        "{}-{profile}-{}",
                        case.name,
                        if mutant { "mutant" } else { "baseline" }
                    );
                    let target = if coordinator {
                        log(
                            &format!("{label}-clean"),
                            "cargo +1.100.0 clean --offline --locked -p write-coordinator",
                            &format!(r"{output}\source"),
                            "",
                            false,
                        )?;
                        format!(r"{output}\build\{profile}")
                    } else {
                        format!(r"{output}\build-{label}")
                    };
                    let exe = format!(r"{target}\{profile}\test.exe");
                    let target_spec = if coordinator {
                        json!({"name":"write-coordinator","kind":["bin"]})
                    } else {
                        json!({"name":"weekend_db","kind":["rlib","cdylib"]})
                    };
                    let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},"target":target_spec,"executable":exe});
                    let assertion = if mutant {
                        Some(windows::assertion(case)?)
                    } else {
                        None
                    };
                    let verdict = if let Some(marker) = &assertion {
                        format!("FAILED\n{marker}\ntest result: FAILED. 0 passed; 1 failed")
                    } else {
                        "ok\ntest result: ok. 1 passed; 0 failed".to_owned()
                    };
                    let stdout = format!(
                        "{artifact}\nrunning 1 test\ntest {} ... {verdict}; 0 ignored; 0 measured; 9 filtered out; finished in 0.01s\n",
                        case.exact_test.as_deref().unwrap_or(&case.test)
                    );
                    let argv = windows::test_command(case, Some("1.100.0"), profile == "release");
                    log(
                        &label,
                        &argv.join(" "),
                        &format!(r"{output}\source"),
                        &stdout,
                        mutant,
                    )?;
                    // A distinct inert payload for every archived executable.
                    fs::write(dir.join(format!("binaries/{label}.exe")), &label)?;
                    let patch = if mutant {
                        changed.as_bytes()
                    } else {
                        original.as_bytes()
                    };
                    results.push(json!({"case":case,"profile":profile,"mutant":mutant,"passed":true,"executable":exe,"binary":format!(r"{output}\binaries\{label}.exe"),"binary_sha256":digest(label.as_bytes()),"source_sha256":digest(patch),"expected_assertion":assertion,"target":target}));
                }
            }
        }
        log("git-files-after", FILES, root, files, false)?;
        log("git-head-after", HEAD, root, revision, false)?;
        let mut evidence = json!({"passed":true,"native_windows_verified":true,"restored":true,"source_unchanged":true,"source":revision,"tree":tree,"parents":"xyz","profiles":profiles,"selected":names,"dirty_status":"","copied_source_sha256":inventory,"fixture_sha256":digest(registry.as_bytes()),
            "fixture_provenance":{"source_commit":data.source_commit,"source_sha256":data.source_sha256},
            "controlled_environment":{"CARGO_BUILD_TARGET":"removed for test commands","CARGO_ENCODED_RUSTDOCFLAGS":"","CARGO_ENCODED_RUSTFLAGS":"","CARGO_INCREMENTAL":"0","CARGO_TERM_COLOR":"never"},
            "runner_sha256":digest(b"runner"),"rustc":version("rustc"),"cargo":version("cargo"),"commands":commands,"results":results});
        if coordinator {
            let oracle = windows::COORDINATOR_ORACLE.as_bytes();
            evidence["coordinator_oracle_sha256"] = json!(digest(oracle));
            evidence["oracle_source_commit"] =
                serde_json::from_slice::<Value>(oracle)?["source_commit"].clone();
        }
        let evidence = evidence.to_string();
        fs::write(dir.join("evidence.json"), &evidence)?;
        Ok(digest(evidence.as_bytes()))
    }
    #[test]
    fn coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list()
    -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "windows-coordinator-receipt")?;
        let src = scratch.path().join("src");
        let input = scratch.path().join("input");
        fs::create_dir_all(src.join("xtask/tests"))?;
        fs::create_dir_all(src.join("apps/write-coordinator/src/native"))?;
        let original = include_str!("../../../apps/write-coordinator/src/native/protocol.rs");
        fs::write(
            src.join("apps/write-coordinator/src/native/protocol.rs"),
            original,
        )?;
        let registry = coordinator_registry()?;
        let data = parse_inventory(&registry)?;
        fs::write(src.join("xtask/tests/mutations.json"), &registry)?;
        fs::write(
            src.join("xtask/tests/coordinator-windows-oracle.json"),
            windows::COORDINATOR_ORACLE,
        )?;
        let manifest = json!({"revision":"abc","tree":"def","r1":{"registry_sha256":digest(registry.as_bytes())}});
        let list = b"r1-coordinator-auth-length\nr1-coordinator-auth-value\n";
        let write = |profile: &str| -> Result<String> {
            let dir = input.join(profile);
            let pin = write_transcript(
                &src,
                &dir.join("mutations"),
                &registry,
                &data,
                original,
                Some(profile),
                ["abc", "def"],
            )?;
            fs::write(dir.join("selected.txt"), list)?;
            Ok(pin)
        };
        let debug = write("debug")?;
        let release = write("release")?;
        let replay = |names: &[u8]| verify(&src, &manifest, names, &input, [&debug, &release]);
        let result = replay(list);
        assert!(result.is_ok(), "{result:?}");
        let report = result?;
        for (profile, pin) in [("debug", &debug), ("release", &release)] {
            assert_eq!(report[profile]["evidence_sha256"], pin.as_str());
            assert_eq!(report[profile]["cases"], 2);
            assert_eq!(report[profile]["commands"], 17);
        }
        assert!(replay(b"r1-coordinator-auth-value\nr1-coordinator-auth-length\n").is_err());
        assert!(replay(b"\xff").is_err());
        let clean =
            input.join("release/mutations/r1-coordinator-auth-value-release-mutant-clean.stdout");
        fs::write(&clean, b"changed")?;
        let failure = replay(list);
        assert!(
            failure.is_err_and(|e| e.to_string()
                == "changed r1-coordinator-auth-value-release-mutant-clean.stdout")
        );
        fs::remove_file(clean)?;
        assert!(replay(list).is_err_and(|e| e.to_string() == "unexpected receipt file count"));

        // A registry matching its updated digest still needs both reviewed patches.
        let mut altered: Value = serde_json::from_str(&registry)?;
        altered["cases"][1]["new"] = json!("unreviewed");
        let changed = altered.to_string();
        fs::write(src.join("xtask/tests/mutations.json"), &changed)?;
        let mut rebound = manifest.clone();
        rebound["r1"]["registry_sha256"] = json!(digest(changed.as_bytes()));
        let rejected = verify(&src, &rebound, list, &input, [&debug, &release]);
        assert_eq!(
            rejected.err().map(|e| e.to_string()).as_deref(),
            Some("unreviewed Windows case")
        );
        Ok(())
    }

    fn coordinator_registry() -> Result<String> {
        let mut data = windows::coordinator_cases()?;
        data.cases.retain(|case| {
            matches!(
                case.name.as_str(),
                "r1-coordinator-auth-length" | "r1-coordinator-auth-value"
            )
        });
        assert_eq!(data.cases.len(), 2);
        Ok(json!({"source_sha256":data.source_sha256,"source_commit":data.source_commit,"cases":data.cases}).to_string())
    }

    pub(crate) fn windows_sources(src: &Path) -> Result<()> {
        for (name, text) in [
            (
                "xtask/tests/mutations.json",
                coordinator_registry()?.as_str(),
            ),
            (
                "xtask/tests/coordinator-windows-oracle.json",
                windows::COORDINATOR_ORACLE,
            ),
            (
                "xtask/tests/mutations-windows-logical.json",
                windows::PUBLICATION_CASES,
            ),
            (
                "src/storage/logical/stream.rs",
                include_str!("../../../src/storage/logical/stream.rs"),
            ),
            (
                "apps/write-coordinator/src/native/protocol.rs",
                include_str!("../../../apps/write-coordinator/src/native/protocol.rs"),
            ),
        ] {
            let path = src.join(name);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, text)?;
        }
        Ok(())
    }

    pub(crate) fn windows_archives(
        src: &Path,
        root: &Path,
        identity: [&str; 2],
    ) -> Result<[String; 3]> {
        let publication = windows::PUBLICATION_CASES;
        let data = parse_inventory(publication)?;
        let pin = write_transcript(
            src,
            &root.join("publication"),
            publication,
            &data,
            &fs::read_to_string(src.join("src/storage/logical/stream.rs"))?,
            None,
            identity,
        )?;
        let registry = coordinator_registry()?;
        let data = parse_inventory(&registry)?;
        let original =
            fs::read_to_string(src.join("apps/write-coordinator/src/native/protocol.rs"))?;
        let write = |profile: &str| -> Result<String> {
            let dir = root.join("coordinator").join(profile);
            let hash = write_transcript(
                src,
                &dir.join("mutations"),
                &registry,
                &data,
                &original,
                Some(profile),
                identity,
            )?;
            fs::write(
                dir.join("selected.txt"),
                "r1-coordinator-auth-length\nr1-coordinator-auth-value\n",
            )?;
            Ok(hash)
        };
        Ok([write("debug")?, write("release")?, pin])
    }
}
