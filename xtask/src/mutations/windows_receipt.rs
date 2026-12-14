//! Replay captured MSVC jobs without running the archived executables.
use super::{Case, Inventory, parse_inventory, windows};
use crate::{delivery, support::qualification_inventory};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn process(row: &Value, argv: &[String], cwd: &str, mutant: bool) -> Result<()> {
    let expected: Vec<_> = argv
        .iter()
        .map(|s| json!({"Windows":s.encode_utf16().collect::<Vec<_>>()}))
        .collect();
    let r = &row["report"];
    ensure!(
        row["argv"].as_array() == Some(&expected)
            && row["cwd"] == cwd
            && row.get("error").is_none(),
        "command mismatch"
    );
    let exit = if mutant { 101 } else { 0 };
    ensure!(
        r["exit"] == exit
            && r["cleanup_verified"] == true
            && r.get("failure") == Some(&Value::Null)
            && r["timed_out"] == false
            && r["stopped"] == false
            && r["output_exceeded"] == false
            && r["pid"]
                .as_u64()
                .is_some_and(|n| n > 0 && n <= u32::MAX.into())
            && r["creation_time_100ns"].as_u64().is_some_and(|n| n > 0)
            && r["seconds"]
                .as_f64()
                .is_some_and(|n| (0.0..=120.).contains(&n)),
        "invalid Windows process result"
    );
    Ok(())
}

struct Logs<'a> {
    dir: &'a Path,
    commands: std::slice::Iter<'a, Value>,
}
impl Logs<'_> {
    fn command(
        &mut self,
        label: &str,
        argv: &[String],
        cwd: &str,
        mutant: bool,
    ) -> Result<(String, String)> {
        let row = self.commands.next().context("missing Windows command")?;
        process(row, argv, cwd, mutant).with_context(|| label.to_owned())?;
        let stream = |suffix: &str| -> Result<String> {
            let file = self.dir.join(format!("{label}.{suffix}"));
            ensure!(file.metadata()?.len() <= 4 * 1024 * 1024, "oversized log");
            let bytes = fs::read(file)?;
            ensure!(
                row[format!("{suffix}_sha256")] == digest(&bytes),
                "changed {label}.{suffix}"
            );
            Ok(String::from_utf8(bytes)?)
        };
        Ok((stream("stdout")?, stream("stderr")?))
    }
    fn metadata(&mut self, label: &str, args: &str, root: &str) -> Result<String> {
        let argv = args
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        Ok(self.command(label, &argv, root, false)?.0)
    }
}

fn compiler(text: &str, tool: &str) -> Result<()> {
    ensure!(
        text.starts_with(&format!("{tool} 1.100.0 "))
            && text
                .lines()
                .filter_map(|line| line.strip_prefix("host: "))
                .eq(["x86_64-pc-windows-msvc"])
            && text
                .lines()
                .filter_map(|line| line.strip_prefix("release: "))
                .eq(["1.100.0"]),
        "wrong MSVC toolchain"
    );
    Ok(())
}

fn binary_path(executable: &str, target: &str, profile: &str) -> Result<()> {
    let path = executable.replace('/', "\\");
    let rest = path
        .strip_prefix(&format!("{target}\\{profile}\\"))
        .context("executable outside profile")?;
    ensure!(
        rest.ends_with(".exe")
            && rest
                .split('\\')
                .all(|p| !matches!(p, "" | "." | "..") && !p.contains(':')),
        "invalid executable path"
    );
    Ok(())
}

struct Job<'a> {
    logs: Logs<'a>,
    coordinator: bool,
    output: String,
    entries: &'a std::collections::BTreeMap<String, String>,
    results: std::slice::Iter<'a, Value>,
}

impl Job<'_> {
    fn check(&mut self, case: &Case, profile: &str, mutant: bool, source: &str) -> Result<()> {
        let label = format!(
            "{}-{profile}-{}",
            case.name,
            if mutant { "mutant" } else { "baseline" }
        );
        let cwd = format!("{}\\source", self.output);
        if self.coordinator {
            self.logs.metadata(
                &format!("{label}-clean"),
                "cargo +1.100.0 clean --offline --locked -p write-coordinator",
                &cwd,
            )?;
        }
        let argv = windows::test_command(case, Some("1.100.0"), profile == "release");
        let (stdout, stderr) = self.logs.command(&label, &argv, &cwd, mutant)?;
        ensure!(
            windows::verdict(&stdout, &stderr, case, mutant),
            "invalid verdict {label}"
        );
        let exe = windows::artifact_path(&stdout, case)?;
        let target = if self.coordinator {
            format!("{}\\build\\{profile}", self.output)
        } else {
            format!("{}\\build-{label}", self.output)
        };
        binary_path(exe.to_str().context("executable path")?, &target, profile)?;
        let binary = self
            .entries
            .get(&format!("binaries/{label}.exe"))
            .context("missing archived executable")?;
        let row = self.results.next().context("missing result")?;
        let expected = if mutant {
            Some(windows::assertion(case)?)
        } else {
            None
        };
        ensure!(
            binary != &digest(&[])
                && *row
                    == json!({
                        "case":case,"profile":profile,"mutant":mutant,"passed":true,
                        "executable":exe,"binary":format!("{}\\binaries\\{label}.exe",self.output),
                        "binary_sha256":binary,"source_sha256":digest(source.as_bytes()),
                        "expected_assertion":expected,"target":target
                    }),
            "invalid Windows result {label}"
        );
        Ok(())
    }
}

const FILES: &str = "git ls-files --cached --others --exclude-standard -z";
const HEAD: &str = "git rev-parse HEAD";

pub(crate) fn verify(
    src: &Path,
    manifest: &Value,
    list: &[u8],
    input: &Path,
    pins: [&str; 2],
) -> Result<Value> {
    let mut summary = json!({});
    let mut tools = None;
    for (profile, pin) in PROFILES.into_iter().zip(pins) {
        summary[profile] = coordinator(
            src,
            manifest,
            list,
            &input.join(profile),
            pin,
            profile,
            &mut tools,
        )?;
    }
    Ok(summary)
}

pub(crate) fn coordinator(
    src: &Path,
    manifest: &Value,
    list: &[u8],
    dir: &Path,
    pin: &str,
    profile: &str,
    tools: &mut Option<Value>,
) -> Result<Value> {
    ensure!(PROFILES.contains(&profile), "unknown Windows profile");
    let registry = fs::read_to_string(src.join("xtask/tests/mutations.json"))?;
    let oracle = fs::read_to_string(src.join("xtask/tests/coordinator-windows-oracle.json"))?;
    ensure!(
        manifest["r1"]["registry_sha256"] == digest(registry.as_bytes())
            && oracle == windows::COORDINATOR_ORACLE,
        "unreviewed coordinator registry or oracle"
    );
    let data = parse_inventory(&registry)?;
    let reviewed = windows::coordinator_cases()?;
    let names = std::str::from_utf8(list)?.lines().collect::<Vec<_>>();
    let selected = data
        .cases
        .iter()
        .filter(|case| names.contains(&case.name.as_str()))
        .collect::<Vec<_>>();
    ensure!(
        !selected.is_empty()
            && selected
                .iter()
                .map(|c| c.name.as_str())
                .eq(names.iter().copied()),
        "invalid coordinator selection"
    );
    for case in &selected {
        ensure!(
            reviewed
                .cases
                .iter()
                .any(|c| c.name == case.name && json!(c) == json!(case)),
            "unreviewed Windows case"
        );
    }

    let replay = Replay::new(src, manifest, &data, &selected, &registry)?;
    ensure!(
        dir.symlink_metadata()?.is_dir()
            && dir.join("selected.txt").symlink_metadata()?.is_file()
            && dir.join("selected.txt").metadata()?.len() <= 2 * list.len() as u64
            && fs::read_to_string(dir.join("selected.txt"))?
                .replace("\r\n", "\n")
                .as_bytes()
                == list,
        "wrong Windows case list"
    );
    ensure!(
        fs::read_dir(dir)?.count() == 2,
        "unexpected coordinator files"
    );
    let (report, versions) = replay.receipt(&dir.join("mutations"), pin, Some(profile))?;
    ensure!(
        tools.get_or_insert(versions.clone()) == &versions,
        "toolchain changed across profiles"
    );
    Ok(report)
}

const PROFILES: [&str; 2] = ["debug", "release"];

pub(crate) fn publication(src: &Path, manifest: &Value, input: &Path, pin: &str) -> Result<Value> {
    let registry = fs::read_to_string(src.join("xtask/tests/mutations-windows-logical.json"))?;
    ensure!(
        registry == windows::PUBLICATION_CASES,
        "unreviewed publication fixture"
    );
    let data = parse_inventory(&registry)?;
    let selected = data.cases.iter().collect::<Vec<_>>();
    let plan = &manifest["r1"]["windows_publication"];
    let names = selected.iter().map(|case| &case.name).collect::<Vec<_>>();
    ensure!(
        plan["required"] == true
            && plan["cases"] == json!(names)
            && plan["profiles"] == json!(PROFILES),
        "publication job absent or selection differs"
    );
    let replay = Replay::new(src, manifest, &data, &selected, &registry)?;
    let (mut report, _) = replay.receipt(input, pin, None)?;
    report["profiles"] = json!(PROFILES);
    Ok(report)
}

struct Replay<'a> {
    src: &'a Path,
    manifest: &'a Value,
    data: &'a Inventory,
    selected: &'a [&'a Case],
    registry_hash: String,
    inventory: Value,
    files: String,
}
impl<'a> Replay<'a> {
    fn new(
        src: &'a Path,
        manifest: &'a Value,
        data: &'a Inventory,
        selected: &'a [&'a Case],
        registry: &str,
    ) -> Result<Self> {
        let inventory = qualification_inventory(src, &[])?;
        let mut files = String::new();
        for path in inventory.keys() {
            files.push_str(path);
            files.push('\0');
        }
        Ok(Self {
            src,
            manifest,
            data,
            selected,
            registry_hash: digest(registry.as_bytes()),
            inventory: json!(inventory),
            files,
        })
    }
    fn receipt(
        &self,
        dir: &Path,
        pin: &str,
        coordinator_profile: Option<&str>,
    ) -> Result<(Value, Value)> {
        let coordinator = coordinator_profile.is_some();
        let profiles = match &coordinator_profile {
            Some(profile) => std::slice::from_ref(profile),
            None => &PROFILES[..],
        };
        let data = self.data;
        let manifest = self.manifest;
        let names = self
            .selected
            .iter()
            .map(|case| &case.name)
            .collect::<Vec<_>>();
        let entries = qualification_inventory(dir, &[])?;
        // Nine metadata commands, two streams per command, two patches per case,
        // one executable per test. Only coordinator runs clean before each test.
        let tests = names.len() * profiles.len() * 2;
        let commands = 9 + tests * if coordinator { 2 } else { 1 };
        ensure!(
            entries.len() == 1 + commands * 2 + names.len() * 2 + tests,
            "unexpected receipt file count"
        );
        let path = dir.join("evidence.json");
        ensure!(
            path.metadata()?.len() <= 2 * 1024 * 1024,
            "oversized evidence"
        );
        let evidence = fs::read(path)?;
        ensure!(digest(&evidence) == pin, "Windows evidence pin mismatch");
        let e = delivery::json(&evidence)?;
        ensure!(
            e["passed"] == true
                && e["native_windows_verified"] == true
                && e["restored"] == true
                && e["source_unchanged"] == true
                && e.get("failure").is_none()
                && e["source"] == manifest["revision"]
                && e["tree"] == manifest["tree"]
                && e["profiles"] == json!(profiles)
                && e["selected"] == json!(names)
                && e["dirty_status"] == ""
                && e["copied_source_sha256"] == self.inventory
                && e["fixture_sha256"] == self.registry_hash
                && e["fixture_provenance"]
                    == json!({"source_commit":data.source_commit,"source_sha256":data.source_sha256})
                && e["controlled_environment"]
                    == json!({"CARGO_BUILD_TARGET":"removed for test commands","CARGO_ENCODED_RUSTDOCFLAGS":"","CARGO_ENCODED_RUSTFLAGS":"","CARGO_INCREMENTAL":"0","CARGO_TERM_COLOR":"never"}),
            "invalid Windows provenance"
        );
        if coordinator {
            let oracle = windows::COORDINATOR_ORACLE.as_bytes();
            ensure!(
                e["coordinator_oracle_sha256"] == digest(oracle)
                    && e["oracle_source_commit"] == delivery::json(oracle)?["source_commit"],
                "wrong coordinator oracle"
            );
        }
        let runner = e["runner_sha256"].as_str().context("missing runner")?;
        ensure!(
            runner.len() == 64
                && runner
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "invalid runner digest"
        );
        let root = e["commands"][0]["cwd"]
            .as_str()
            .context("Windows checkout")?;
        let mut logs = Logs {
            dir,
            commands: e["commands"].as_array().context("commands")?.iter(),
        };
        for (label, args, key) in [
            ("git-head", HEAD, "source"),
            ("git-tree", "git rev-parse HEAD^{tree}", "tree"),
            ("git-parents", "git show -s --format=%P HEAD", "parents"),
            ("git-dirty", "git status --porcelain", "dirty_status"),
        ] {
            ensure!(
                logs.metadata(label, args, root)?.trim() == e[key],
                "metadata mismatch {label}"
            );
        }
        for tool in ["rustc", "cargo"] {
            let version = logs.metadata(tool, &format!("{tool} +1.100.0 -vV"), root)?;
            compiler(&version, tool)?;
            ensure!(e[tool] == version, "{tool} version mismatch");
        }
        ensure!(
            logs.metadata("git-files", FILES, root)? == self.files,
            "wrong source listing"
        );
        let mut job = Job {
            logs,
            entries: &entries,
            coordinator,
            output: if coordinator {
                format!("{root}\\target\\r1\\mutations")
            } else {
                format!("{root}\\target\\windows-publication")
            },
            results: e["results"].as_array().context("missing results")?.iter(),
        };
        for case in self.selected {
            let original = fs::read_to_string(self.src.join(&case.file))?;
            windows::pinned_source(data, case, &original)?;
            let changed = windows::apply_native(case, &original)?;
            for (suffix, text) in [("original", &original), ("mutant", &changed)] {
                let patch = format!("patches/{}.{suffix}.rs", case.name);
                ensure!(
                    entries.get(&patch) == Some(&digest(text.as_bytes())),
                    "wrong patch {}",
                    case.name
                );
            }
            for profile in profiles {
                job.check(case, profile, false, &original)?;
                job.check(case, profile, true, &changed)?;
            }
        }
        ensure!(
            job.results.next().is_none()
                && job.logs.metadata("git-files-after", FILES, root)? == self.files
                && job.logs.metadata("git-head-after", HEAD, root)?.trim() == e["source"]
                && job.logs.commands.next().is_none(),
            "incomplete source retirement or excess rows"
        );

        // The coordinator also supplies selected.txt outside mutations/.
        let report = json!({
            "evidence_sha256":pin,"runner_sha256":runner,"rustc":e["rustc"],
            "cases":names.len(),"commands":commands,"files":entries.len()+usize::from(coordinator)
        });
        Ok((report, json!([e["rustc"], e["cargo"]])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    fn row() -> Value {
        json!({"argv":[{"Windows":[99,97,114,103,111]}],"cwd":"root",
            "report":{"exit":101,"cleanup_verified":true,"failure":null,
                "timed_out":false,"stopped":false,"output_exceeded":false,
                "pid":7,"creation_time_100ns":1,"seconds":0.2}})
    }

    #[test]
    fn publication_rejects_unscheduled_or_partial_plans() {
        let tmp = Scratch::new(&std::env::temp_dir(), "win-publication-plan").unwrap();
        let dir = tmp.path().join("xtask/tests");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mutations-windows-logical.json"),
            windows::PUBLICATION_CASES,
        )
        .unwrap();
        let plan = json!({"required":true,"profiles":PROFILES,"cases":["windows-logical-canonical-source","windows-logical-staging-parent"]});
        for (field, value) in [
            ("required", json!(false)),
            ("cases", json!(["windows-logical-canonical-source"])),
            ("profiles", json!(["debug"])),
        ] {
            let mut manifest = json!({"r1":{"windows_publication":plan}});
            manifest["r1"]["windows_publication"][field] = value;
            let err = publication(tmp.path(), &manifest, tmp.path(), "pin").unwrap_err();
            assert!(err.to_string().contains("publication job absent"), "{err}");
        }
    }

    #[test]
    fn publication_requires_the_mutants_own_target_and_assertion() {
        let tmp = Scratch::new(&std::env::temp_dir(), "win-publication-test").unwrap();
        let case = &parse_inventory(windows::PUBLICATION_CASES).unwrap().cases[0];
        let label = format!("{}-release-mutant", case.name);
        let target = format!(r"out\build-{label}");
        let exe = format!(r"{target}\release\test.exe");
        let entries =
            std::collections::BTreeMap::from([(format!("binaries/{label}.exe"), digest(b"exe"))]);
        let check = |exe: &str, assertion: &str| {
            let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},"target":{"name":"weekend_db","kind":["rlib","cdylib"]},"executable":exe});
            let log = format!(
                "{artifact}\nrunning 1 test\ntest {} ... FAILED\n{assertion}\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.01s\n",
                case.test
            );
            let mut cmd = row();
            cmd["argv"] = Value::Array(
                windows::test_command(case, Some("1.100.0"), true)
                    .iter()
                    .map(|a| json!({"Windows":a.encode_utf16().collect::<Vec<_>>()}))
                    .collect(),
            );
            cmd["cwd"] = json!(r"out\source");
            for (suffix, bytes) in [("stdout", log.as_bytes()), ("stderr", &[][..])] {
                fs::write(tmp.path().join(format!("{label}.{suffix}")), bytes).unwrap();
                cmd[format!("{suffix}_sha256")] = json!(digest(bytes));
            }
            let result = json!({"case":case,"profile":"release","mutant":true,"passed":true,
                "executable":exe,"binary":format!(r"out\binaries\{label}.exe"),"binary_sha256":digest(b"exe"),
                "source_sha256":digest(b"patch"),"expected_assertion":assertion,"target":target});
            let logs = Logs {
                dir: tmp.path(),
                commands: std::slice::from_ref(&cmd).iter(),
            };
            Job {
                logs,
                entries: &entries,
                coordinator: false,
                output: "out".into(),
                results: std::slice::from_ref(&result).iter(),
            }
            .check(case, "release", true, "patch")
        };
        let assertion = windows::assertion(case).unwrap();
        check(&exe, &assertion).unwrap();
        assert!(check(&exe, "another failure").is_err());
        assert!(check(&exe.replace("mutant", "baseline"), &assertion).is_err());
        assert!(check(&exe.replace(r"\release\", r"\debug\"), &assertion).is_err());
    }

    #[test]
    fn archived_commands_require_exact_arguments_and_clean_retirement() {
        let args = ["cargo".to_owned()];
        let mut good = row();
        process(&good, &args, "root", true).unwrap();
        assert!(process(&good, &args, "root", false).is_err());
        assert!(process(&good, &args, "other", true).is_err());
        assert!(process(&good, &["rustc".into()], "root", true).is_err());
        for (key, value) in [
            ("exit", json!(1)),
            ("cleanup_verified", json!(false)),
            ("failure", json!("failed")),
            ("stopped", json!(true)),
            ("timed_out", json!(true)),
            ("output_exceeded", json!(true)),
            ("pid", json!(0)),
            ("pid", json!(4294967296u64)),
            ("creation_time_100ns", json!(0)),
            ("seconds", json!(-1)),
            ("seconds", json!(120.01)),
        ] {
            let mut bad = good.clone();
            bad["report"][key] = value;
            assert!(process(&bad, &args, "root", true).is_err(), "{key}");
        }
        good["report"]["exit"] = json!(0);
        process(&good, &args, "root", false).unwrap();
    }

    #[test]
    fn archived_command_rechecks_both_streams() {
        let tmp = Scratch::new(&std::env::temp_dir(), "win-streams").unwrap();
        let path = tmp.path();
        let mut command = row();
        for suffix in ["stdout", "stderr"] {
            fs::write(path.join(format!("stage.{suffix}")), suffix).unwrap();
            command[format!("{suffix}_sha256")] = json!(digest(suffix.as_bytes()));
        }
        let read = || {
            Logs {
                dir: path,
                commands: std::slice::from_ref(&command).iter(),
            }
            .command("stage", &["cargo".into()], "root", true)
        };
        read().unwrap();
        for suffix in ["stdout", "stderr"] {
            let file = path.join(format!("stage.{suffix}"));
            fs::write(&file, "changed").unwrap();
            assert!(read().is_err());
            fs::write(file, suffix).unwrap();
        }
    }

    #[test]
    fn archived_msvc_profile_and_artifact_are_exact() {
        let text = "rustc 1.100.0 (build)\nhost: x86_64-pc-windows-msvc\nrelease: 1.100.0";
        compiler(text, "rustc").unwrap();
        for bad in [
            text.replace("msvc", "gnu"),
            text.replace("1.100.0", "1.99.0"),
            format!("{text}\nhost: x86_64-pc-windows-msvc"),
        ] {
            assert!(compiler(&bad, "rustc").is_err());
        }
        let root = r"D:\build\debug";
        binary_path(r"D:\build\debug\debug\deps/test.exe", root, "debug").unwrap();
        for bad in [
            r"D:\build\debug\release\test.exe",
            r"D:\build\debug\debug\..\test.exe",
            r"D:\build\debug\debug\test.txt",
            r"D:\build\debug\debug\foo:bar.exe",
        ] {
            assert!(binary_path(bad, root, "debug").is_err(), "{bad}");
        }
    }
}
