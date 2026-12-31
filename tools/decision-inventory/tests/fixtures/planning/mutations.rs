#[cfg(all(test, unix))]
thread_local! {
    static HINTS: std::cell::RefCell<Vec<String>> = const {std::cell::RefCell::new(Vec::new())};
    static SUMMARIES: std::cell::RefCell<Vec<String>> = const {std::cell::RefCell::new(Vec::new())};
    static CLEANUP: std::cell::Cell<Option<(bool,bool)>> = const {std::cell::Cell::new(None)};
    static LISTED: std::cell::RefCell<Vec<String>> = const {std::cell::RefCell::new(Vec::new())};
}

#[cfg(all(test, unix))]
fn hint(output: &Path, case: &Case) {
    HINTS.with_borrow_mut(|hints| hints.push(case.name.clone()));
    preview::explain(output, case);
}

#[cfg(all(test, unix))]
mod capture {
    macro_rules! summary {
        ($($arg:tt)*) => {{
            let text = format!($($arg)*);
            eprintln!("{text}");
            SUMMARIES.with_borrow_mut(|lines| lines.push(text));
        }};
    }
    pub(super) use summary;
}
#[cfg(all(test, unix))]
use capture::summary;

// Inject just one bad report into the final lease decision. All later rows
// remain clean, so bypassing the first rejection would release the lease.
// The supervisor and its actual process cleanup run unmodified.
#[cfg(all(test, unix))]
fn lease_report(row: &Value) -> Value {
    let mut report = row["supervision"].clone();
    if let Some((verified, failed)) = CLEANUP.take() {
        report["cleanup_verified"] = json!(verified);
        if failed {
            report["cleanup_failure"] = json!("simulated");
        }
    }
    report
}

#[cfg(all(test, unix))]
fn listed(name: &str) {
    println!("{name}");
    LISTED.with_borrow_mut(|lines| lines.push(name.to_owned()));
}

#[cfg(all(test, unix))]
pub(crate) mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn checkout_copies_exact_files_and_never_follows_a_source_link() {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-checkout").unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let output = root.join("output");
        let src = root.join("src");
        fs::create_dir(&src).unwrap();
        fs::create_dir(&output).unwrap();
        for file in ["a.rs", "b.rs"] {
            fs::write(src.join(file), file).unwrap();
        }
        let names = "src/a.rs\0src\0missing\0output/old\0src/b.rs\0";
        let copied = copy_source(&root, &output, names);
        assert!(copied.is_ok(), "{copied:?}");
        let hashes = copied.unwrap();
        assert_eq!(hashes.as_object().unwrap().len(), 2);
        for name in ["src/a.rs", "src/b.rs"] {
            assert_eq!(hashes[name], sha(&root.join(name)).unwrap());
            assert_eq!(
                hashes[name],
                sha(&output.join("source").join(name)).unwrap()
            );
        }
        fs::write(output.join("receipt"), "retained").unwrap();
        fs::create_dir(output.join("build")).unwrap();
        let failed = || Err(anyhow::anyhow!("worker failed"));
        assert!(finish_output(Mode::Qualification, &output, failed()).is_err());
        finish_output(Mode::Worker, &output, Ok(())).unwrap();
        assert!(output.join("source/src/a.rs").exists() && output.join("build").exists());
        finish_output(Mode::Qualification, &output, Ok(())).unwrap();
        assert!(!output.join("source").exists() && !output.join("build").exists());
        std::os::unix::fs::symlink("a.rs", src.join("alias")).unwrap();
        for bad in ["src/alias", "../alias", "/alias"] {
            assert!(copy_source(&root, &output, bad).is_err());
            assert!(finish_output(Mode::Preview { cold: true }, &output, failed()).is_err());
            assert!(!output.join("source").exists());
        }
        assert_eq!(fs::read(output.join("receipt")).unwrap(), b"retained");
    }

    #[test]
    fn list_only_requires_eligible_cases_and_a_nonempty_shard() {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-list").unwrap();
        let root = tmp.path();
        let runner = Run::new(root.to_owned());
        let file = root.join("selection");
        let options = |index, count| Options {
            prefixes: vec!["memory-depth-".into()],
            list: true,
            cases_file: Some(file.clone()),
            output: None,
            toolchain: None,
            release: false,
            shard_index: index,
            shard_count: count,
        };
        fs::write(&file, "memory-depth-zero\nmemory-depth-upper\n").unwrap();
        run(&runner, options(0, 2)).unwrap();
        assert_eq!(LISTED.take(), ["memory-depth-zero"]);
        run(&runner, options(1, 2)).unwrap();
        assert_eq!(LISTED.take(), ["memory-depth-upper"]);
        assert!(run(&runner, options(2, 2)).is_err());
        assert!(run(&runner, options(0, 3)).is_err());
        for raw in [
            "",
            "missing",
            "memory-depth-zero\nmemory-depth-zero",
            "memory-entries",
        ] {
            fs::write(&file, raw).unwrap();
            assert!(run(&runner, options(0, 1)).is_err());
        }
        assert!(LISTED.take().is_empty());
        fs::write(&file, "memory-depth-zero\nmemory-depth-upper\n").unwrap();
        assert!(run(&runner, options(0, 1)).is_ok());
        assert_eq!(LISTED.take(), ["memory-depth-zero", "memory-depth-upper"]);
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }
    // A disposable, dependency-free project accepts exactly one registry case.
    // Its deliberately tiny test allows the whole compiler/receipt path to run
    // offline. Neither the input nor Cargo outputs reference the real workspace.
    pub(crate) fn tiny_project(dir: &Path, registry: bool) -> Run {
        let parent = dunce::canonicalize(dir).unwrap();
        let root = parent.join("toy");
        let mut run = Run::new(root.clone());
        for (name, value) in [
            ("CARGO_HOME", parent.join("offline")),
            ("CARGO_TARGET_DIR", parent.join("target")),
        ] {
            run.env.insert(path(name), path(value));
        }
        run.env.insert(path("CARGO_NET_OFFLINE"), path("true"));
        for (name, text) in [
            (
                "Cargo.toml",
                r#"[package]
name="weekend-db"
version="0.0.1"
edition="2024"
publish=false
[workspace]
"#,
            ),
            (
                "Cargo.lock",
                "version = 4\n[[package]]\nname = \"weekend-db\"\nversion = \"0.0.1\"\n",
            ),
            ("src/lib.rs", "mod memory; pub use memory::Depth;"),
            (
                "src/memory.rs",
                "pub struct Depth { pub max_depth:usize } impl Depth { pub fn invalid(&self)->bool { self.max_depth == 0 } }",
            ),
            (
                "tests/allocation.rs",
                "#[test] fn allocation_limits_reject_each_independent_invalid_configuration(){ assert!(weekend_db::Depth{max_depth:0}.invalid());assert!(!weekend_db::Depth{max_depth:1}.invalid()); }",
            ),
            (".gitignore", "/target\n"),
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        if registry {
            fs::create_dir_all(root.join("xtask/tests")).unwrap();
            fs::write(root.join("xtask/tests/mutations.json"), FIXTURE).unwrap();
        }
        run.status(&cmd(["git", "init", "-q"])).unwrap();
        run.status(&cmd(["git", "add", "-f", "."])).unwrap();
        run.status(&cmd([
            "git",
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@localhost",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "tiny project",
        ]))
        .unwrap();
        run
    }

    #[test]
    fn source_lookup_and_cleanup_preserve_non_missing_errors() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-blocked")?;
        let root = tmp.path();
        let output = root.join("output");
        fs::create_dir(&output)?;
        fs::write(root.join("file"), b"not a directory")?;
        let result = copy_source(root, &output, "file/more.rs");
        assert!(
            matches!(result,Err(ref e) if e.downcast_ref::<std::io::Error>().is_some_and(|e|e.kind()==std::io::ErrorKind::NotADirectory))
        );
        let build = output.join("build");
        fs::write(&build, b"foreign")?;
        let result = finish_output(Mode::Qualification, &output, Ok(()));
        assert!(matches!(result,Err(ref e) if e.to_string()==format!("remove {}",build.display())));
        assert_eq!(fs::read(build)?, b"foreign");
        assert!(output.join("source").is_dir());
        Ok(())
    }
    #[test]
    fn qualification_removal_accepts_a_missing_second_directory() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "retired-source")?;
        let root = tmp.path();
        fs::create_dir(root.join("build"))?;
        fs::write(root.join("receipt"), b"keep")?;
        let removed = finish_output(Mode::Qualification, root, Ok(()));
        assert!(removed.is_ok(), "{removed:?}");
        assert!(!root.join("build").try_exists()?);
        assert!(!root.join("source").try_exists()?);
        assert_eq!(fs::read(root.join("receipt"))?, b"keep");
        Ok(())
    }
    // A command transcript, independent of the real Cargo smoke test below.
    // Keep every file, tool and receipt inside this disposable workspace.
    fn grouped_campaign(root: &Path, scenario: &str) -> Result<(Result<()>, PathBuf)> {
        use crate::coverage::tests_artifacts::script;
        let bin = root.join("bin");
        fs::create_dir(&bin)?;
        fs::write(root.join("one.rs"), "alpha")?;
        fs::write(
            root.join("two.rs"),
            if scenario == "preflight" {
                "obsolete"
            } else {
                "beta"
            },
        )?;
        let mut driver = Run::new(root.into());
        driver.env = std::collections::BTreeMap::from([
            (path("PATH"), path(&bin)),
            (path("SCENARIO"), path(scenario)),
        ]);
        script(
            &bin.join("git"),
            r#"case "$1" in
rev-parse) printf offline ;;
status) : ;;
ls-files) printf 'one.rs\0two.rs\0' ;;
*) exit 7 ;;
esac"#,
        )?;
        script(&bin.join("rustc"), r#"test "$1" = -vV; printf offline"#)?;
        script(
            &bin.join("cargo"),
            r#"case "$1" in
clean) exit 0 ;;
test) : ;;
*) exit 7 ;;
esac
one=$(/bin/cat one.rs)
two=$(/bin/cat two.rs)
case "$one/$two" in
alpha/beta) result=ok ;;
alpha/changed|changed/beta|other/beta) result=FAILED ;;
*) exit 8 ;;
esac
case "$SCENARIO" in
miss|preview-miss) result=ok ;;
esac
case "$*" in
*--message-format=*)
    fresh=false
    if [ "$one" = other ] && [ "$SCENARIO" = stale ]; then fresh=true; fi
    printf '{"reason":"compiler-artifact","target":{"name":"probe","kind":["test"]},"profile":{"test":true},"executable":"probe","fresh":%s}\n' "$fresh"
    printf '{"reason":"build-finished","success":true}\n' ;;
esac
printf 'running 1 test\ntest check ... %s\n' "$result"
if [ "$result" = FAILED ]; then
    if [ "$one" = other ] && [ "$SCENARIO" = drift ]; then printf drift > two.rs; fi
    printf 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n'
    exit 101
fi
printf 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n'"#,
        )?;
        let data=parse_inventory(&json!({"source_commit":"simulated","source_sha256":"a".repeat(64),"cases":[
            {"name":"first","file":"one.rs","old":"alpha","new":"changed","package":"weekend-db","target":"--test","test":"probe","exact_test":"check","occurrence":1},
            {"name":"second","file":"two.rs","old":"beta","new":"changed","package":"weekend-decision-inventory","manifest":"tools/decision-inventory/Cargo.toml","target":"--test","test":"probe","occurrence":1},
            {"name":"third","file":"one.rs","old":"alpha","new":"other","package":"weekend-db","target":"--test","test":"probe","exact_test":"check","occurrence":1}
        ]}).to_string())?;
        let output = root.join("simulated");
        let args = Options {
            prefixes: if matches!(scenario, "lease" | "preview-miss" | "miss") {
                vec!["first".into()]
            } else {
                vec![]
            },
            list: false,
            cases_file: None,
            output: Some(output.clone()),
            toolchain: None,
            release: false,
            shard_index: 0,
            shard_count: 1,
        };
        let mode = if scenario == "stale" {
            Mode::Preview { cold: true }
        } else if matches!(scenario, "lease" | "preview-miss") {
            Mode::Preview { cold: false }
        } else {
            Mode::Qualification
        };
        let result = campaign(&driver, args, data, mode);
        assert_eq!(fs::read(root.join("one.rs"))?, b"alpha");
        assert_eq!(
            fs::read(root.join("two.rs"))?,
            if scenario == "preflight" {
                &b"obsolete"[..]
            } else {
                &b"beta"[..]
            }
        );
        Ok((result, output))
    }

    #[test]
    fn only_preview_explains_misses_and_prints_the_summary() -> Result<()> {
        for scenario in ["preview-miss", "miss"] {
            let tmp = Scratch::new(&std::env::temp_dir(), "mutation-miss")?;
            let (result, output) = grouped_campaign(tmp.path(), scenario)?;
            assert_eq!(
                result.unwrap_err().to_string(),
                "one or more mutants were not detected by a genuine test failure"
            );
            if scenario == "preview-miss" {
                assert_eq!(HINTS.take(), ["first"]);
                assert_eq!(
                    SUMMARIES.take(),
                    [format!("Preview caught 0/1. Logs in {}", output.display())]
                );
            } else {
                assert!(HINTS.take().is_empty());
                assert!(SUMMARIES.take().is_empty());
            }
        }
        Ok(())
    }

    // Run each lease state separately. All cases are complete campaigns
    // with their own cache directory and command transcripts.
    fn cache_state(injected: Option<(bool, bool)>) -> Result<Option<Vec<u8>>> {
        let tmp = Scratch::new(&std::env::temp_dir(), "mutation-lease")?;
        let active = tmp.path().join("target/debug/xtask-preview-v1/active");
        CLEANUP.set(injected);
        let (result, _) = grouped_campaign(tmp.path(), "lease")?;
        CLEANUP.take();
        result?;
        if active.try_exists()? {
            return Ok(Some(fs::read(active.join("source/one.rs"))?));
        }
        Ok(None)
    }

    #[test]
    fn unverified_cleanup_keeps_the_preview_cache() -> Result<()> {
        assert_eq!(
            cache_state(Some((false, false)))?.as_deref(),
            Some(&b"alpha"[..])
        );
        Ok(())
    }

    #[test]
    fn a_cleanup_failure_keeps_the_preview_cache() -> Result<()> {
        assert_eq!(
            cache_state(Some((true, true)))?.as_deref(),
            Some(&b"alpha"[..])
        );
        Ok(())
    }

    #[test]
    fn only_verified_cleanup_releases_the_preview_cache() -> Result<()> {
        assert_eq!(cache_state(None)?, None);
        Ok(())
    }

    #[test]
    fn campaign_groups_only_equal_baselines_and_cleans_the_selected_manifest() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "grouped-campaign")?;
        let (result, output) = grouped_campaign(tmp.path(), "ok")?;
        assert!(result.is_ok(), "{result:?}");
        let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["passed"], true);
        assert_eq!(proof["profile"], "debug");
        assert!(
            proof["scope"]
                .as_str()
                .unwrap()
                .starts_with("Safe guard mutants")
        );
        let commands = proof["commands"].as_array().unwrap();
        let names = commands
            .iter()
            .map(|c| c["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            &names[4..],
            [
                "first-baseline",
                "second-baseline",
                "first-clean",
                "first",
                "first-restore-clean",
                "second-clean",
                "second",
                "second-restore-clean",
                "third-clean",
                "third",
                "third-restore-clean"
            ]
        );
        for i in [9, 11] {
            assert_eq!(
                commands[i]["argv"],
                json!([
                    "cargo",
                    "clean",
                    "--offline",
                    "--locked",
                    "-p",
                    "weekend-decision-inventory",
                    "--manifest-path",
                    "tools/decision-inventory/Cargo.toml"
                ])
            );
        }
        assert_eq!(commands[7]["expected_assertion"], "test check ... FAILED");
        assert_eq!(commands[10]["expected_assertion"], "test result: FAILED");
        for (i, name) in ["first", "second", "third"].into_iter().enumerate() {
            assert_eq!(proof["results"][i]["name"], name);
            assert_eq!(proof["results"][i]["caught"], true);
        }
        assert!(!output.join("source").exists());

        for (scenario, message) in [
            ("preflight", "source expression changed for second"),
            ("drift", "isolated source changed after restoration: two.rs"),
        ] {
            let changed = Scratch::new(&std::env::temp_dir(), "changed-campaign")?;
            let (result, output) = grouped_campaign(changed.path(), scenario)?;
            assert!(
                matches!(&result,Err(e) if e.to_string().starts_with(message)),
                "{scenario} {result:?}"
            );
            assert_eq!(output.exists(), scenario == "drift");
        }
        Ok(())
    }

    #[test]
    fn campaign_rejects_second_source_drift_before_and_after_execution() -> Result<()> {
        for (scenario, message) in [
            ("preflight", "source expression changed for second"),
            ("drift", "isolated source changed after restoration: two.rs"),
            ("stale", "one or more mutants were not detected"),
        ] {
            let tmp = Scratch::new(&std::env::temp_dir(), "source-drift")?;
            let (result, output) = grouped_campaign(tmp.path(), scenario)?;
            assert!(
                matches!(&result,Err(e) if e.to_string().starts_with(message)),
                "{scenario} {result:?}"
            );
            if scenario == "preflight" {
                assert!(!output.exists());
                continue;
            }
            let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["passed"], false);
            assert_eq!(proof["results"][2]["caught"], scenario == "drift");
            assert_eq!(output.join("source").exists(), scenario == "drift");
        }
        Ok(())
    }
}
