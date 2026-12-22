#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn publication_rechecks_patches_streams_and_binary_digests_across_profiles() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "windows-logical-receipt")?;
        let src = scratch.path().join("src");
        let dir = scratch.path().join("output");
        fs::create_dir_all(src.join("xtask/tests"))?;
        fs::create_dir_all(src.join("src/storage/logical"))?;
        fs::create_dir_all(dir.join("binaries"))?;
        fs::create_dir_all(dir.join("patches"))?;
        let original = include_str!("../../../src/storage/logical/stream.rs");
        let registry = windows::PUBLICATION_CASES;
        let data = parse_inventory(registry)?;
        let names: Vec<_> = data.cases.iter().map(|c| &c.name).collect();
        fs::write(
            src.join("xtask/tests/mutations-windows-logical.json"),
            registry,
        )?;
        fs::write(src.join("src/storage/logical/stream.rs"), original)?;
        let inventory = qualification_inventory(&src, &[])?;
        let files = "src/storage/logical/stream.rs\0xtask/tests/mutations-windows-logical.json\0";
        let manifest = json!({"revision":"abc","tree":"def","r1":{"windows_publication":{"required":true,"cases":names,"profiles":["debug","release"]}}});
        let root = r"C:\checkout";
        let output = format!(r"{root}\target\windows-publication");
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
        log("git-head", "git rev-parse HEAD", root, "abc", false)?;
        log("git-tree", "git rev-parse HEAD^{tree}", root, "def", false)?;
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
            for profile in ["debug", "release"] {
                for mutant in [false, true] {
                    let label = format!(
                        "{}-{profile}-{}",
                        case.name,
                        if mutant { "mutant" } else { "baseline" }
                    );
                    let target = format!(r"{output}\build-{label}");
                    let exe = format!(r"{target}\{profile}\test.exe");
                    let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},"target":{"name":"weekend_db","kind":["rlib","cdylib"]},"executable":exe});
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
                        case.test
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
        log("git-head-after", HEAD, root, "abc", false)?;
        let evidence=json!({"passed":true,"native_windows_verified":true,"restored":true,"source_unchanged":true,"source":"abc","tree":"def","parents":"xyz","profiles":["debug","release"],"selected":names,"dirty_status":"","copied_source_sha256":inventory,"fixture_sha256":digest(registry.as_bytes()),
            "fixture_provenance":{"source_commit":data.source_commit,"source_sha256":data.source_sha256},
            "controlled_environment":{"CARGO_BUILD_TARGET":"removed for test commands","CARGO_ENCODED_RUSTDOCFLAGS":"","CARGO_ENCODED_RUSTFLAGS":"","CARGO_INCREMENTAL":"0","CARGO_TERM_COLOR":"never"},
            "runner_sha256":digest(b"runner"),"rustc":version("rustc"),"cargo":version("cargo"),"commands":commands,"results":results}).to_string();
        fs::write(dir.join("evidence.json"), &evidence)?;
        let pin = digest(evidence.as_bytes());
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
}
