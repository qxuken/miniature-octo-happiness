//! Narrow admission to review-only CI. A changed test in the runtime
//! inventory, registry, worker, or any unfamiliar path keeps normal CI.
use serde_json::Value;
use std::{env, fs::OpenOptions, io::Write, path::Path, process::Command};

const LEDGER: &str = "docs/decisions/current-scope.json";
const WORKFLOW: &str = ".github/workflows/check.yml";

fn evidence(path: &str) -> bool {
    matches!(
        path,
        "docs/decisions/tooling-observed-tier-a.md"
            | "docs/decisions/tooling-loops.md"
            | "docs/decisions/tooling-propagation.md"
    ) || (path.starts_with("tools/decision-inventory/tests/") && path.ends_with(".rs"))
}

// Discard only the review references. A changed control, target, source pin,
// test registration or any future field must still compare byte-for-value.
fn contract(mut ledger: Value) -> Option<Value> {
    ledger["reference_files"]
        .as_object_mut()?
        .retain(|name, _| !evidence(name));
    for group in ledger["groups"].as_array_mut()? {
        group["references"]
            .as_array_mut()?
            .retain(|name| !name.as_str().is_some_and(evidence));
    }
    Some(ledger)
}

fn route(paths: &[&str], before: Value, after: Value) -> &'static str {
    let Some(original) = contract(before) else {
        return "normal";
    };
    if paths.is_empty()
        || contract(after) != Some(original)
        || paths.iter().any(|p| {
            !evidence(p)
                && !matches!(
                    *p,
                    LEDGER
                        | WORKFLOW
                        | "docs/qualification.md"
                        | "docs/remaining-roadmap.md"
                        | "docs/tooling-review.md"
                )
        })
    {
        return "normal";
    }
    if paths.contains(&WORKFLOW) {
        "engine"
    } else {
        "review"
    }
}

#[test]
fn only_tooling_evidence_can_omit_workers() {
    use serde_json::json;
    let old = json!({"groups":[{"references":["a"]}],"reference_files":{"a":"1"},"controls":[]});
    let mut new = old.clone();
    let report = "docs/decisions/tooling-loops.md";
    new["reference_files"][report] = json!("new");
    new["groups"][0]["references"] = json!(["a", report]);
    let check = |paths: &[&str], candidate: &Value| route(paths, old.clone(), candidate.clone());
    assert_eq!(
        check(
            &[
                LEDGER,
                report,
                "tools/decision-inventory/tests/fixtures/local/a.rs"
            ],
            &new
        ),
        "review"
    );
    assert_eq!(check(&[WORKFLOW, LEDGER, report], &new), "engine");
    for file in [
        "src/lib.rs",
        "Cargo.lock",
        "tests/lib.rs",
        "xtask/tests/mutations.json",
        "tools/decision-inventory/src/main.rs",
        ".github/workflows/r1.yml",
        "unknown.md",
        "new\npath.rs",
    ] {
        assert_eq!(check(&[report, file], &new), "normal", "{file}");
    }
    for key in [
        "controls",
        "source_files",
        "schema_version",
        "future_field",
        "reference_files",
        "groups",
    ] {
        let mut changed = new.clone();
        changed[key] = json!("different");
        assert_eq!(check(&[LEDGER], &changed), "normal", "{key}");
    }
    new["reference_files"]["a"] = json!("2");
    assert_eq!(check(&[LEDGER], &new), "normal");
    assert_eq!(check(&[], &old), "normal");
}

#[test]
#[ignore = "CI checkout with an explicit PR base and output file"]
fn select_pull_request() {
    let base = env::var("PR_BASE").unwrap();
    assert!(base.len() == 40 && base.bytes().all(|b| b.is_ascii_hexdigit()));
    let git = |args: &[&str]| {
        let result = Command::new("git")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "git {args:?} failed");
        String::from_utf8(result.stdout).unwrap()
    };
    let ancestor = git(&["merge-base", &base, "HEAD"]);
    let diff = git(&[
        "diff",
        "--no-renames",
        "--name-only",
        "-z",
        ancestor.trim(),
        "HEAD",
    ]);
    let paths = diff.split_terminator('\0').collect::<Vec<_>>();
    let load =
        |rev: &str| serde_json::from_str(&git(&["show", &format!("{rev}:{LEDGER}")])).unwrap();
    let scope = route(&paths, load(ancestor.trim()), load("HEAD"));
    println!("Selected {scope} for {} paths", paths.len());
    let mut output = OpenOptions::new()
        .append(true)
        .open(env::var_os("GITHUB_OUTPUT").unwrap())
        .unwrap();
    writeln!(output, "scope={scope}").unwrap();
}
