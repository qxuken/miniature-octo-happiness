//! Plan one exact selection before dispatching native mutation workers.
use crate::support::Run;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const REGISTRY: &str = "xtask/tests/mutations.json";
const LEDGER: &str = "docs/decisions/current-scope.json";
const SHARD_SIZE: usize = 128;

#[derive(Debug, Args)]
pub struct Options {
    /// Compare against the merge base with this commit. Omit to qualify all platforms.
    #[arg(long)]
    pub base: Option<String>,
    #[arg(long)]
    pub output: PathBuf,
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .current_dir(root)
        .args(args)
        .output()?;
    ensure!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}

#[derive(Deserialize)]
struct Registry {
    cases: Vec<Value>,
}

#[derive(Deserialize)]
struct Ledger {
    // Older campaigns duplicated every portable case on macOS when a
    // shared change forced full case selection. Preserve their replay.
    #[serde(default)]
    native_macos_on_diff: bool,
    controls: Vec<Value>,
    reference_files: BTreeMap<String, String>,
}

fn name(item: &Value) -> Result<&str> {
    item["name"].as_str().context("missing name")
}

fn indexed(rows: &[Value]) -> Result<BTreeMap<&str, &Value>> {
    rows.iter().map(|r| Ok((name(r)?, r))).collect()
}

fn darwin_case(c: &Value) -> bool {
    let test = c["test"].as_str().unwrap_or_default();
    c["os"] == "macos"
        || (c["os"].is_null()
            && (matches!(
                c["file"].as_str(),
                Some("src/storage/file.rs" | "src/storage/replacement.rs")
            ) || test.starts_with("storage::file::")
                || matches!(
                    test,
                    "ffi::tests::file_factories_forward_options_and_preserve_stage_errors"
                        | "ffi::decision_tests::native_path_length_boundary_and_encoding_contract"
                )
                || c["exact_test"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("native_"))))
}

struct Selection {
    full: bool,
    all_macos: bool,
    names: BTreeSet<String>,
}

fn affected(
    current: &Registry,
    ledger: &Ledger,
    old: &Registry,
    old_ledger: &Ledger,
    paths: &BTreeSet<&str>,
) -> Result<Selection> {
    let previous = indexed(&old.cases)?;
    let previous_controls = indexed(&old_ledger.controls)?;
    let mut mapped = BTreeSet::from([REGISTRY, LEDGER]);
    let mut names = BTreeSet::new();
    for c in &current.cases {
        let n = name(c)?;
        let file = c["file"].as_str().context("missing mutated file")?;
        mapped.insert(file);
        if paths.contains(file) || previous.get(n) != Some(&c) {
            names.insert(n.to_owned());
        }
    }
    for c in &ledger.controls {
        let mut changed = previous_controls.get(name(c)?) != Some(&c);
        for t in c["tests"].as_array().context("missing control tests")? {
            let file = t["file"].as_str().context("missing test file")?;
            mapped.insert(file);
            changed |= paths.contains(file);
        }
        if changed {
            for n in c["mutations"]
                .as_array()
                .context("missing control mutations")?
            {
                names.insert(n.as_str().context("missing mutation name")?.to_owned());
            }
        }
    }
    // Shared infrastructure, unbound fixtures and unknown inputs need the full suite.
    let full = paths.iter().any(|p| {
        p.starts_with("xtask/src/")
            || p.starts_with("tools/decision-inventory/")
            || p.starts_with(".github/workflows/")
            || (!mapped.contains(p)
                && (!p.ends_with(".md")
                    || ledger.reference_files.contains_key(*p)
                    || old_ledger.reference_files.contains_key(*p)))
    });
    Ok(Selection {
        full,
        all_macos: full && !ledger.native_macos_on_diff,
        names,
    })
}

// Historical controls keep their original CLI names. A ledger reference brings
// those mutations into R1 alongside the explicitly named r1-* cases.
fn campaign_cases<'a>(
    registry: &'a Registry,
    ledger: &Ledger,
    selection: &Selection,
) -> Result<Vec<(&'a str, &'a Value)>> {
    let mut bound = BTreeSet::new();
    for control in &ledger.controls {
        for mutation in control["mutations"]
            .as_array()
            .context("missing control mutations")?
        {
            bound.insert(mutation.as_str().context("missing mutation name")?);
        }
    }
    let mut selected = Vec::new();
    for case in &registry.cases {
        let n = name(case)?;
        if (n.starts_with("r1-") || bound.contains(n))
            && (selection.full || selection.names.contains(n))
        {
            selected.push((n, case));
        }
    }
    Ok(selected)
}

#[derive(Serialize)]
struct Job<'a> {
    os: &'a str,
    shard: usize,
    profile: &'a str,
    list: String,
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let root = &run.root;
    let registry: Registry = serde_json::from_slice(&fs::read(root.join(REGISTRY))?)?;
    let ledger: Ledger = serde_json::from_slice(&fs::read(root.join(LEDGER))?)?;
    let (sel, _) = selection(root, "HEAD", opts.base.as_deref(), &registry, &ledger)?;
    let files = render(&registry, &ledger, &sel)?;
    fs::create_dir_all(&opts.output)?;
    for (path, bytes) in files {
        fs::write(opts.output.join(path), bytes)?;
    }
    Ok(())
}

pub mod qualify;

fn selection(
    root: &Path,
    revision: &str,
    base: Option<&str>,
    registry: &Registry,
    ledger: &Ledger,
) -> Result<(Selection, Option<String>)> {
    if let Some(base) = base {
        ensure!(
            base.len() == 40 && base.bytes().all(|b| b.is_ascii_hexdigit()),
            "base must be a commit SHA"
        );
        let ancestor = git(root, &["merge-base", base, revision])?;
        let ancestor = ancestor.trim();
        let old = |path: &str| git(root, &["show", &format!("{ancestor}:{path}")]);
        let diff = git(
            root,
            &[
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                ancestor,
                revision,
            ],
        )?;
        let selection = affected(
            registry,
            ledger,
            &serde_json::from_str(&old(REGISTRY)?)?,
            &serde_json::from_str(&old(LEDGER)?)?,
            &diff.split_terminator('\0').collect(),
        )?;
        Ok((selection, Some(ancestor.to_owned())))
    } else {
        Ok((
            Selection {
                full: true,
                all_macos: true,
                names: BTreeSet::new(),
            },
            None,
        ))
    }
}

type Files = BTreeMap<String, Vec<u8>>;

fn render(registry: &Registry, ledger: &Ledger, sel: &Selection) -> Result<Files> {
    let mut files = Files::new();
    let campaign = campaign_cases(registry, ledger, sel)?;
    let mut jobs = Vec::new();
    for os in ["ubuntu-latest", "macos-latest", "windows-latest"] {
        let mut names = Vec::new();
        for &(n, case) in &campaign {
            let eligible = match os {
                "ubuntu-latest" => case["os"] != "macos",
                "macos-latest" => case["os"] != "linux" && (sel.all_macos || darwin_case(case)),
                _ => n.starts_with("r1-coordinator-"),
            };
            if eligible {
                names.push(n);
            }
        }
        let count = names.len().div_ceil(SHARD_SIZE);
        for shard in 0..count {
            let list = format!("{os}-{shard}.txt");
            let cases: Vec<_> = names.iter().skip(shard).step_by(count).copied().collect();
            files.insert(list.clone(), (cases.join("\n") + "\n").into_bytes());
            for profile in ["debug", "release"] {
                jobs.push(Job {
                    os,
                    shard,
                    profile,
                    list: list.clone(),
                });
            }
        }
    }
    files.insert(
        "matrix.json".into(),
        serde_json::to_vec(&json!({"include":jobs}))?,
    );
    eprintln!(
        "R1 full={} all_macos={} profile jobs={}",
        sel.full,
        sel.all_macos,
        jobs.len()
    );
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> Registry {
        Registry {
            cases: vec![
                json!({"name":"r1-a","file":"src/a.rs"}),
                json!({"name":"r1-ab","file":"src/b.rs"}),
            ],
        }
    }
    fn ledger() -> Ledger {
        Ledger {
            native_macos_on_diff: true,
            controls: vec![
                json!({"name":"A","tests":[{"file":"tests/a.rs"}],"mutations":["r1-a"]}),
            ],
            reference_files: BTreeMap::new(),
        }
    }
    #[test]
    fn shared_changes_select_all_cases_without_duplicating_portable_workers() {
        let mut registry = registry();
        registry.cases.extend([
            json!({"name":"r1-native","file":"src/storage/file.rs"}),
            json!({"name":"r1-mac","file":"src/a.rs","os":"macos"}),
            json!({"name":"r1-linux","file":"src/storage/file.rs","os":"linux"}),
            json!({"name":"r1-coordinator-test","file":"src/a.rs"}),
        ]);
        let plan = |ledger: &Ledger, path| {
            let selection = affected(
                &registry,
                ledger,
                &registry,
                ledger,
                &BTreeSet::from([path]),
            )
            .unwrap();
            render(&registry, ledger, &selection).unwrap()
        };
        let current = ledger();
        let legacy: Ledger = serde_json::from_value(json!({
            "controls":current.controls, "reference_files":{}
        }))
        .unwrap();
        let shared = plan(&current, "xtask/src/support.rs");
        let old = plan(&legacy, "xtask/src/support.rs");
        assert_eq!(
            shared["ubuntu-latest-0.txt"],
            b"r1-a\nr1-ab\nr1-native\nr1-linux\nr1-coordinator-test\n"
        );
        assert_eq!(shared["windows-latest-0.txt"], b"r1-coordinator-test\n");
        assert_eq!(shared["macos-latest-0.txt"], b"r1-native\nr1-mac\n");
        assert_eq!(
            old["macos-latest-0.txt"],
            b"r1-a\nr1-ab\nr1-native\nr1-mac\nr1-coordinator-test\n"
        );
        assert_eq!(shared["ubuntu-latest-0.txt"], old["ubuntu-latest-0.txt"]);
        assert_eq!(shared["windows-latest-0.txt"], old["windows-latest-0.txt"]);
        for ledger in [&legacy, &current] {
            assert!(!plan(ledger, "src/b.rs").contains_key("macos-latest-0.txt"));
        }
    }

    #[test]
    fn ledger_bound_cases_survive_full_and_affected_planning() {
        let mut registry = registry();
        registry.cases.extend([
            json!({"name":"memory-depth-zero","file":"src/memory.rs"}),
            json!({"name":"standalone-check","file":"src/memory.rs"}),
        ]);
        let mut ledger = ledger();
        ledger.controls.push(json!({
            "name":"LIMITS",
            "tests":[{"file":"tests/allocation.rs"}],
            "mutations":["memory-depth-zero"]
        }));
        let selected = |s: &Selection| {
            campaign_cases(&registry, &ledger, s)
                .unwrap()
                .into_iter()
                .map(|(n, _)| n)
                .collect::<Vec<_>>()
        };
        let full = Selection {
            full: true,
            all_macos: true,
            names: BTreeSet::new(),
        };
        assert_eq!(selected(&full), ["r1-a", "r1-ab", "memory-depth-zero"]);
        for file in ["src/memory.rs", "tests/allocation.rs"] {
            let affected = affected(
                &registry,
                &ledger,
                &registry,
                &ledger,
                &BTreeSet::from([file]),
            )
            .unwrap();
            assert_eq!(selected(&affected), ["memory-depth-zero"]);
        }
    }

    #[test]
    fn selection_tracks_case_content_source_and_oracles() {
        let old = registry();
        for path in ["src/a.rs", "tests/a.rs", "notes.md"] {
            let selection = affected(
                &registry(),
                &ledger(),
                &old,
                &ledger(),
                &BTreeSet::from([path]),
            )
            .unwrap();
            assert!(!selection.full);
            assert_eq!(selection.names.contains("r1-a"), path != "notes.md");
            assert!(!selection.names.contains("r1-ab"));
        }
        let mut new = registry();
        new.cases[1]["new"] = json!("alternate");
        let mut controls = ledger();
        controls.controls[0]["table"] = json!([]);
        let s = affected(
            &new,
            &controls,
            &old,
            &ledger(),
            &BTreeSet::from([REGISTRY, LEDGER]),
        )
        .unwrap();
        assert!(!s.full);
        assert_eq!(s.names, BTreeSet::from(["r1-a".into(), "r1-ab".into()]));
        let s = affected(
            &new,
            &ledger(),
            &old,
            &ledger(),
            &BTreeSet::from(["tests/support/oracle.rs"]),
        )
        .unwrap();
        assert!(s.full);
    }

    #[test]
    fn shared_paths_and_unmapped_inputs_force_full_planning() {
        let full = |path: &str, mapped: bool, current: bool, previous: bool| {
            let mut cases = registry();
            if mapped {
                cases.cases[0]["file"] = json!(path);
            }
            let mut now = ledger();
            let mut old = ledger();
            if current {
                now.reference_files.insert(path.into(), "current".into());
            }
            if previous {
                old.reference_files.insert(path.into(), "previous".into());
            }
            affected(&cases, &now, &cases, &old, &BTreeSet::from([path]))
                .unwrap()
                .full
        };

        // Keep the unmapped-input fallback false when testing each prefix.
        for path in [
            "xtask/src/planner.md",
            "tools/decision-inventory/spec.md",
            ".github/workflows/check.md",
        ] {
            assert!(full(path, true, false, false), "{path}");
        }
        assert!(!full("ordinary.md", true, false, false));
        assert!(!full("ordinary.md", false, false, false));
        assert!(full("ordinary.md", false, true, false));
        assert!(full("ordinary.md", false, false, true));
        assert!(full("oracle.rs", false, false, false));
        assert!(!full("oracle.rs", true, false, false));
        // An actual shared runner can itself be a mapped mutation source.
        assert!(full("xtask/src/mutations.rs", true, false, false));
    }

    #[test]
    fn source_registry_and_test_changes_select_exact_names() {
        let check = |new: &Registry, controls: &Ledger, path, expected: &[&str]| {
            let result = affected(
                new,
                controls,
                &registry(),
                &ledger(),
                &BTreeSet::from([path]),
            )
            .unwrap();
            assert!(!result.full);
            assert_eq!(
                result.names.iter().map(String::as_str).collect::<Vec<_>>(),
                expected
            );
        };
        let mut new = registry();
        check(&new, &ledger(), REGISTRY, &[]);
        check(&new, &ledger(), "src/b.rs", &["r1-ab"]);
        new.cases[1]["new"] = json!("alternate");
        check(&new, &ledger(), REGISTRY, &["r1-ab"]);
        check(&registry(), &ledger(), "tests/a.rs", &["r1-a"]);
        let mut changed = ledger();
        changed.controls[0]["table"] = json!([]);
        check(&registry(), &changed, LEDGER, &["r1-a"]);
    }

    #[test]
    fn campaign_requires_both_membership_and_selection() {
        // Each row exercises a single case. An explicit request cannot turn a
        // standalone non-R1 fixture into a campaign case.
        let included = |prefixed: bool, bound: bool, full: bool, requested: bool| {
            let name = if prefixed { "r1-case" } else { "historical" };
            let registry = Registry {
                cases: vec![json!({"name":name,"file":"src/case.rs"})],
            };
            let mut controls = ledger();
            if bound {
                controls.controls[0]["mutations"] = json!([name]);
            } else {
                controls.controls.clear();
            }
            let sel = Selection {
                full,
                all_macos: full,
                names: if requested {
                    BTreeSet::from([name.to_owned()])
                } else {
                    BTreeSet::new()
                },
            };
            let cases = campaign_cases(&registry, &controls, &sel).unwrap();
            assert!(cases.iter().all(|(n, _)| *n == name));
            cases.len() == 1
        };
        assert!(!included(false, false, true, false));
        assert!(included(true, false, true, false));
        assert!(included(false, true, true, false));
        assert!(!included(true, false, false, false));
        assert!(included(true, false, false, true));
        assert!(!included(false, false, false, true));
    }

    #[test]
    fn darwin_routes_each_native_source_and_oracle_independently() {
        // A plain case is portable. Linux-only controls stay excluded even
        // if the file would normally select a native macOS worker.
        assert!(!darwin_case(&json!({"os":"linux"})));
        assert!(darwin_case(&json!({"os":"macos"})));
        assert!(!darwin_case(&json!({})));
        for file in ["src/storage/file.rs", "src/storage/replacement.rs"] {
            assert!(darwin_case(&json!({"file":file})));
            assert!(!darwin_case(&json!({"os":"linux","file":file})));
        }
        for test in [
            "storage::file::native_open",
            "ffi::tests::file_factories_forward_options_and_preserve_stage_errors",
            "ffi::decision_tests::native_path_length_boundary_and_encoding_contract",
        ] {
            assert!(darwin_case(&json!({"test":test})), "{test}");
        }
        assert!(darwin_case(&json!({"exact_test":"native_reopen"})));
        assert!(!darwin_case(&json!({
            "file":"src/storage/file.rs.bak",
            "test":"storage::file_other::open",
            "exact_test":"non_native_reopen",
        })));
    }
}
