//! Review planning only. No tier or generated input is a disposition.
use super::Result;
use serde_json::{Value, json};
use std::collections::BTreeMap;

// Keep the lower-risk list narrow. In particular, a validator in a benchmark
// or a helper shared with an example does not inherit the caller's tier.
fn tier(file: &str, owner: &str) -> &'static str {
    match (file, owner) {
        (
            "examples/file.rs"
            | "examples/memory.rs"
            | "examples/raw_tasks.rs"
            | "examples/simulated.rs"
            | "examples/storage_lifecycle.rs"
            | "examples/typed.rs"
            | "examples/crdt_policy_migration.rs"
            | "examples/study_progress.rs",
            "main",
        )
        | ("xtask/src/mutations/preview.rs", "explain") => "C",

        ("xtask/src/package.rs", "copy_tree" | "relocate")
        | (
            "xtask/src/maintenance_space.rs",
            "create_probe" | "setup" | "raise" | "install" | "command" | "tool",
        )
        | (
            "xtask/src/faults.rs",
            "fresh" | "copy_tree" | "stage_runner" | "call" | "save" | "new" | "image",
        )
        | ("xtask/src/quota_guest.rs", "fill" | "statvfs" | "space" | "inode_ballast")
        | (
            "xtask/src/quota_host.rs",
            "command" | "copy_executable" | "prepare" | "create" | "seed" | "private_directory",
        )
        | ("xtask/src/quota_writeback.rs", "prepare" | "medium" | "new" | "held_fixture")
        | (
            "xtask/src/monthly_workload.rs",
            "workload" | "docker" | "free_port" | "write_csv" | "save",
        )
        | ("xtask/src/follower_backup.rs", "init" | "ship")
        | ("xtask/src/incident_recovery.rs", "command" | "journals")
        | ("xtask/src/interactive.rs", "start" | "command" | "send_until" | "line_until")
        | (
            "xtask/src/artifact_trace.rs",
            "nonce" | "output_path" | "write_json" | "vendor_config",
        )
        | ("tools/resource-envelope/src/compound.rs", "pressure" | "seed" | "nested")
        | ("tools/resource-envelope/src/breadth_sustained.rs", "wait" | "wait_for_arrival")
        | ("tools/serialization-scale/examples/cache-forks.rs", "measure" | "seed")
        | (
            "fuzz/examples/crdt_seeds.rs"
            | "fuzz/examples/operations_seeds.rs"
            | "fuzz/examples/seed_corpus.rs"
            | "fuzz/examples/snapshot_seeds.rs",
            "main" | "seed",
        ) => "B",
        _ => "A",
    }
}

// In a read-once AND/OR tree, set every sibling of the chosen leaf to its
// parent's neutral value. This exposes the leaf at the root. A repeated
// source expression can make a row infeasible, so these are drafts only.
fn pairs(formula: &str, width: usize) -> Result<Vec<[String; 2]>> {
    if !(1..=64).contains(&width) {
        return Err("unsupported Boolean template width".into());
    }
    let mut stack: Vec<Vec<String>> = Vec::new();
    for token in formula.bytes() {
        let fill = match token {
            b'x' => {
                stack.push(vec!["0".into()]);
                continue;
            }
            b'&' => "1",
            b'|' => "0",
            _ => return Err("unknown Boolean operator".into()),
        };
        let right = stack.pop().ok_or("missing right input")?;
        let left = stack.last_mut().ok_or("missing left input")?;
        let prefix = fill.repeat(left.len());
        let suffix = fill.repeat(right.len());
        for row in left.iter_mut() {
            row.push_str(&suffix);
        }
        left.extend(right.iter().map(|row| prefix.clone() + row));
    }
    let [rows] = stack.as_mut_slice() else {
        return Err("invalid Boolean template".into());
    };
    if rows.len() != width {
        return Err("template width mismatch".into());
    }
    Ok(rows
        .drain(..)
        .enumerate()
        .map(|(i, low)| {
            let mut high = low.clone();
            high.replace_range(i..=i, "1");
            [low, high]
        })
        .collect())
}

fn plan(d: &Value) -> Result<Value> {
    let kind = d["kind"].as_str().ok_or("missing decision kind")?;
    let suggestion = match kind {
        "try_propagation" => "propagation",
        "for_iteration" => "iteration",
        "if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or" => {
            let width = d["conditions"]
                .as_array()
                .ok_or("missing conditions")?
                .len();
            if width > 64 {
                return Ok(json!({"work":"manual"}));
            }
            let formula = d["boolean_postfix"]
                .as_str()
                .ok_or("missing Boolean formula")?;
            return Ok(json!({"work":"predicate","draft_pairs":pairs(formula,width)?}));
        }
        _ => "alternatives",
    };
    Ok(json!({"work":suggestion}))
}

#[derive(Default)]
struct Totals {
    decisions: usize,
    open: usize,
    work: BTreeMap<String, usize>,
}

// Zip the two lists only after checking identity. The scanner and review use
// the same deterministic order. The resolved target scope wins over file scope.
pub(super) fn annotate(review: &mut Value, decisions: &[Value]) -> Result<String> {
    let mut totals = BTreeMap::<&str, Totals>::new();
    let records = review["records"]
        .as_array_mut()
        .ok_or("missing review records")?;
    if records.len() != decisions.len() {
        return Err("review record count changed".into());
    }
    for (r, d) in records.iter_mut().zip(decisions) {
        if r["id"] != d["id"] {
            return Err("review decision order changed".into());
        }
        if r["scope"] != "tooling" {
            continue;
        }
        let file = d["location"]["file"]
            .as_str()
            .ok_or("missing source file")?;
        let owner = d["owner"].as_str().ok_or("missing decision owner")?;
        let level = tier(file, owner);
        r["tooling_tier"] = json!(level);
        let counts = totals.entry(level).or_default();
        counts.decisions += 1;
        if r["disposition"] == "G" {
            let hint = plan(d)?;
            *counts
                .work
                .entry(hint["work"].as_str().unwrap().to_owned())
                .or_default() += 1;
            counts.open += 1;
            r["suggestion"] = hint;
            r["suggestion"]["owner"] = json!(owner);
        }
    }
    let mut out = String::from(
        "\n[Tooling review plan](tooling-review.md) · Suggestions carry no execution credit.\n\n| Tier | Decisions | Open | Propagation | Iteration | Predicates | Other |\n|---|---:|---:|---:|---:|---:|---:|\n",
    );
    for (level, t) in totals {
        let count = |s: &str| t.work.get(s).copied().unwrap_or_default();
        let (errors, loops, predicates) =
            (count("propagation"), count("iteration"), count("predicate"));
        let other = t.open - errors - loops - predicates;
        out.push_str(&format!(
            "| {level} | {} | {} | {errors} | {loops} | {predicates} | {other} |\n",
            t.decisions, t.open
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validators_and_unknown_owners_stay_critical() {
        assert_eq!(tier("xtask/src/package.rs", "copy_tree"), "B");
        assert_eq!(tier("xtask/src/package.rs", "verify_exports"), "A");
        assert_eq!(tier("xtask/src/benchmark.rs", "verify"), "A");
        assert_eq!(tier("xtask/src/benchmark.rs", "retained_text"), "A");
        assert_eq!(tier("xtask/src/benchmark.rs", "new_helper"), "A");
        assert_eq!(tier("examples/typed.rs", "main"), "C");
        assert_eq!(tier("examples/typed.rs", "verify"), "A");
        assert_eq!(tier("examples/new.rs", "main"), "A");
        assert_eq!(tier("xtask/src/coverage_verify.rs", "run"), "A");
        assert_eq!(tier("tools/decision-inventory/src/tooling.rs", "tier"), "A");
    }

    #[test]
    fn hand_computed_pairs_and_independent_truth_functions() {
        assert_eq!(pairs("x", 1).unwrap(), [["0", "1"]]);
        assert_eq!(
            pairs("xx&x|", 3).unwrap(),
            [["010", "110"], ["100", "110"], ["000", "001"]]
        );
        assert_eq!(
            pairs("xxx|&", 3).unwrap(),
            [["011", "111"], ["100", "110"], ["100", "101"]]
        );
        let rows = pairs("xx|xx&x||", 5).unwrap();
        let eval = |s: &str| {
            let b = |i: usize| s.as_bytes()[i] == b'1';
            b(0) || b(1) || ((b(2) && b(3)) || b(4))
        };
        for (i, [low, high]) in rows.iter().enumerate() {
            assert!(!eval(low) && eval(high));
            for j in 0..5 {
                assert_eq!(low.as_bytes()[j] != high.as_bytes()[j], i == j);
            }
        }
    }

    #[test]
    fn bad_formulas_never_generate_a_draft() {
        for (formula, width) in [
            ("", 1),
            ("x", 0),
            ("x", 2),
            // Taking only the first subtree would otherwise pass the width check.
            ("xx", 1),
            ("xx", 2),
            ("x&", 1),
            ("|", 1),
            ("xx?", 2),
        ] {
            assert!(pairs(formula, width).is_err());
        }
        let wide = |n| json!({"kind":"if","conditions":vec![true;n],"boolean_postfix":format!("x{}", "x&".repeat(n-1))});
        assert_eq!(
            plan(&wide(64)).unwrap()["draft_pairs"]
                .as_array()
                .unwrap()
                .len(),
            64
        );
        assert_eq!(plan(&wide(65)).unwrap(), json!({"work":"manual"}));
    }

    #[test]
    fn incomplete_decisions_cannot_silently_drop_a_review() {
        for (formula, why) in [("|", "missing right input"), ("x&", "missing left input")] {
            assert_eq!(pairs(formula, 1).unwrap_err().to_string(), why);
        }
        let mut r = json!({});
        assert_eq!(
            annotate(&mut r, &[]).unwrap_err().to_string(),
            "missing review records"
        );
        let mut d = json!({"id":"x"});
        for (field, value, reason) in [
            (
                "location",
                json!({"file":"xtask/src/benchmark.rs"}),
                "missing source file",
            ),
            ("owner", json!("verify"), "missing decision owner"),
            ("kind", json!("if"), "missing decision kind"),
            ("conditions", json!([{}]), "missing conditions"),
            ("boolean_postfix", json!("x"), "missing Boolean formula"),
        ] {
            let mut review = json!({"records":[{"id":"x","scope":"tooling","disposition":"G"}]});
            let result = annotate(&mut review, std::slice::from_ref(&d));
            assert_eq!(result.unwrap_err().to_string(), reason);
            assert_eq!(review["records"][0]["disposition"], "G");
            d[field] = value;
        }
        assert_eq!(plan(&d).unwrap()["draft_pairs"], json!([["0", "1"]]));
    }

    #[test]
    fn tiers_cannot_change_dispositions_or_cross_target_scopes() {
        let mut report = json!({"records":[
            {"id":"a","scope":"tooling","disposition":"G"},
            {"id":"b","scope":"driver","disposition":"G"},
            {"id":"c","scope":"runtime","disposition":"G"},
            {"id":"d","scope":"tooling","disposition":"named_source_control"},
            {"id":"e","scope":"tooling","disposition":"G"},
            {"id":"f","scope":"tooling","disposition":"G"},
            {"id":"g","scope":"tooling","disposition":"G"}
        ]});
        let before = report.clone();
        let mut ds: Vec<_> = [
            "try_propagation",
            "if",
            "if",
            "match",
            "for_iteration",
            "if",
            "match",
        ]
        .iter()
        .enumerate()
        .map(|(i, kind)| {
            json!({"id":report["records"][i]["id"],"location":{"file":"xtask/src/benchmark.rs"},
                "owner":"verify","kind":kind,"conditions":[{}],"boolean_postfix":"x"})
        })
        .collect();
        ds[4]["location"]["file"] = json!("xtask/src/package.rs");
        ds[4]["owner"] = json!("copy_tree");
        ds[6]["location"]["file"] = json!("examples/typed.rs");
        ds[6]["owner"] = json!("main");
        let table = annotate(&mut report, &ds).unwrap();
        assert!(table.contains("| A | 3 | 2 | 1 | 0 | 1 | 0 |"));
        assert!(table.contains("| B | 1 | 1 | 0 | 1 | 0 | 0 |"));
        assert!(table.contains("| C | 1 | 1 | 0 | 0 | 0 | 1 |"));
        let rows = report["records"].as_array().unwrap();
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row["disposition"], before["records"][i]["disposition"]);
        }
        assert_eq!(rows[1], before["records"][1]);
        assert_eq!(rows[2], before["records"][2]);
        assert_eq!(rows[3]["tooling_tier"], "A");
        assert!(rows[3].get("suggestion").is_none());
        assert_eq!(rows[5]["suggestion"]["draft_pairs"], json!([["0", "1"]]));
        assert_eq!(rows[0]["suggestion"]["work"], "propagation");
        assert_eq!(rows[4]["suggestion"]["work"], "iteration");
        assert_eq!(rows[6]["suggestion"]["work"], "alternatives");
        assert_eq!(rows[6]["suggestion"]["owner"], "main");
        assert!(annotate(&mut before.clone(), &ds[..6]).is_err());
        ds.swap(0, 1);
        assert!(annotate(&mut before.clone(), &ds).is_err());
    }
}
