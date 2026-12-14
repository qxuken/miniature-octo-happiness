//! Independent tooling scope for the three xtask harnesses. Counts include
//! inline test code and never contribute to production or child totals.
use super::{Replay, array, checkout_key, regular};
use crate::{
    assurance::Campaign,
    coverage,
    support::{path, sha, text},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub(super) const TARGETS: [&str; 3] = ["xtask::commands", "xtask::supervise", "xtask::xtask"];

fn counts(summary: &Value, metric: &str) -> Result<(u64, u64)> {
    let data = &summary[metric];
    let count = data["count"].as_u64().context("missing mapped count")?;
    let hit = data["covered"].as_u64().context("missing covered count")?;
    ensure!(
        hit <= count && data["notcovered"] == count - hit,
        "inconsistent {metric}"
    );
    Ok((count, hit))
}

pub(super) fn summarize(root: &Path, inputs: &Value, label: &str, export: &Value) -> Result<Value> {
    let entry = match label {
        "xtask::commands" => "xtask/tests/commands.rs",
        "xtask::supervise" => "xtask/tests/supervise.rs",
        "xtask::xtask" => "xtask/src/main.rs",
        _ => anyhow::bail!("unknown xtask target"),
    };
    let mut files = BTreeMap::new();
    let mut total = [0u64; 4];
    for item in array(&coverage::export_data(export)?["files"])? {
        let file = Path::new(text(&item["filename"])?);
        ensure!(file.is_absolute(), "relative LLVM source");
        // LLVM also reports the standard library and registry dependencies.
        if !file.starts_with(root) {
            continue;
        }
        let key = checkout_key(root, file)?;
        let key = key.to_str().context("non-UTF8 tooling source")?;
        let allowed = if label == "xtask::xtask" {
            key.starts_with("xtask/src/")
                || matches!(
                    key,
                    "tools/sqlite-baseline/src/arrivals.rs"
                        | "tools/sqlite-baseline/src/workload.rs"
                )
        } else {
            key == entry || (label == "xtask::commands" && key == "tests/support/coverage_child.rs")
        };
        ensure!(
            allowed && key.ends_with(".rs") && inputs[key].is_string(),
            "unbound or unexpected tooling source {key}"
        );
        let (branches, covered) = counts(&item["summary"], "branches")?;
        let (regions, hit) = counts(&item["summary"], "regions")?;
        let row = json!({"branches":branches,"covered_branches":covered,"regions":regions,"covered_regions":hit});
        ensure!(
            files.insert(key.to_owned(), row).is_none(),
            "duplicate tooling mapping"
        );
        for (sum, n) in total.iter_mut().zip([branches, covered, regions, hit]) {
            *sum = sum.checked_add(n).context("coverage count overflow")?;
        }
    }
    let [branches, covered, regions, hit] = total;
    ensure!(
        files.contains_key(entry) && regions > 0,
        "no measured xtask entry"
    );
    let absent: Vec<_> = inputs
        .as_object()
        .context("inventory")?
        .keys()
        .filter(|key| {
            label == "xtask::xtask"
                && key.starts_with("xtask/src/")
                && key.ends_with(".rs")
                && !files.contains_key(*key)
        })
        .collect();
    Ok(
        json!({"files":files,"unmapped_xtask_sources":absent,"branches":branches,"covered_branches":covered,
        "regions":regions,"covered_regions":hit,"branch_status":if branches==0{"no-mapped-branches"}else{"measured"}}),
    )
}

impl Replay<'_> {
    pub(super) fn tooling(
        &self,
        c: &mut Campaign<'_>,
        index: usize,
        row: &Value,
        bin: &Path,
    ) -> Result<Value> {
        let label = text(&row["label"])?;
        ensure!(
            row["tests_passed"].as_u64().is_some_and(|n| n > 0)
                && row["status"] == "unqualified-empty-production-scope",
            "unexpected xtask parent scope"
        );
        let stage = format!("object-{index:03}");
        // Only the freshly rebuilt parent profile from the verified PID partition.
        let profile = c.output.join(format!("{stage}.profdata"));
        regular(&profile)?;
        let digest = sha(&profile)?;
        let export = coverage::checked_llvm(
            c,
            vec![
                path(self.llvm.join("llvm-cov")),
                path("export"),
                path("-summary-only"),
                path(bin),
                path(format!("-instr-profile={}", profile.display())),
            ],
            &format!("{stage}-tooling"),
        )?;
        ensure!(
            sha(bin)? == row["object_sha256"] && sha(&profile)? == digest,
            "tooling inputs changed"
        );
        let mut report = summarize(
            self.original,
            self.inputs,
            label,
            &serde_json::from_str(&export)?,
        )?;
        report["object_sha256"] = row["object_sha256"].clone();
        report["profile_sha256"] = json!(digest);
        report["tests_passed"] = row["tests_passed"].clone();
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn file(name: &str) -> Value {
        json!({"filename":name,"summary":{"branches":{"count":2,"covered":1,"notcovered":1},"regions":{"count":4,"covered":4,"notcovered":0}}})
    }
    fn report(label: &str, files: Vec<Value>) -> Result<Value> {
        let inputs = json!({"xtask/src/main.rs":"a","xtask/src/windows.rs":"b","xtask/tests/commands.rs":"c",
            "tools/sqlite-baseline/src/workload.rs":"d","src/engine.rs":"e"});
        summarize(
            Path::new("/old"),
            &inputs,
            label,
            &json!({"data":[{"files":files,"totals":{}}]}),
        )
    }
    #[test]
    fn tooling_filters_dependencies_and_records_unmapped_files() {
        let main = file("/old/xtask/src/main.rs");
        let shared = file("/old/xtask/src/../../tools/sqlite-baseline/src/workload.rs");
        let label = "xtask::xtask";
        let result = report(
            label,
            vec![main.clone(), shared.clone(), file("/old2/lib.rs")],
        )
        .unwrap();
        assert_eq!(result["covered_branches"], 2);
        assert_eq!(result["branches"], 4);
        assert_eq!(
            result["unmapped_xtask_sources"],
            json!(["xtask/src/windows.rs"])
        );
        assert!(report(label, vec![shared.clone()]).is_err());
        for extra in [
            "/old/src/engine.rs",
            "/old/xtask/src/other.rs",
            "/old/../old/xtask/src/windows.rs",
            "/old/tools/sqlite-baseline/src/workload.rs",
            "/old/xtask/tests/commands.rs",
            "main.rs",
        ] {
            assert!(
                report(label, vec![main.clone(), shared.clone(), file(extra)]).is_err(),
                "{extra}"
            );
        }
    }
    #[test]
    fn empty_branches_stay_visible_and_malformed_counts_fail() {
        let mut item = file("/old/xtask/tests/commands.rs");
        let label = "xtask::commands";
        item["summary"]["branches"] = json!({"count":0,"covered":0,"notcovered":0});
        let result = report(label, vec![item.clone()]).unwrap();
        assert_eq!(result["branch_status"], "no-mapped-branches");
        assert_eq!(result["covered_regions"], 4);
        assert!(report("xtask::supervise", vec![item.clone()]).is_err());
        for value in [
            json!({"count":0,"covered":1,"notcovered":0}),
            json!({"count":2,"covered":1,"notcovered":0}),
            Value::Null,
        ] {
            item["summary"]["branches"] = value;
            assert!(report(label, vec![item.clone()]).is_err());
        }
    }
}
