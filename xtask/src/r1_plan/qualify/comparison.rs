//! Compare native verify-coverage receipts. Never add branch counts across objects.
use super::{commit, digest};
use crate::{
    coverage_verify::{profile_name, receipt_hash},
    support::Run,
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Args)]
pub struct Options {
    #[arg(long)]
    revision: String,
    /// Directory containing mac/ and linux/ with collector.json and replay.json each.
    #[arg(long)]
    input: PathBuf,
    /// Independently recorded hash of mac/replay.json.
    #[arg(long)]
    mac_sha256: String,
    /// Independently recorded hash of linux/replay.json.
    #[arg(long)]
    linux_sha256: String,
}

fn pinned(path: &Path, pin: &str) -> Result<Value> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 64 * 1024 * 1024,
        "invalid receipt file"
    );
    let data = fs::read(path)?;
    ensure!(
        digest(&data) == pin,
        "receipt digest mismatch for {}",
        path.display()
    );
    crate::delivery::json(&data)
}

const MEASURED: &str = "measured-parent-object";

// Native replay hashes files. Here we can still check the archived names,
// digest syntax and PID attribution without access to that host's disk.
fn profiles(row: &Value) -> Result<(Vec<&Value>, Vec<&Value>)> {
    let pid = row["pid"]
        .as_u64()
        .filter(|n| (1..=u32::MAX as u64).contains(n))
        .context("parent PID")?;
    let raw = row["all_raw_profiles"].as_array().context("raw profiles")?;
    let mut names = BTreeSet::new();
    for file in raw {
        ensure!(names.insert(profile_name(file)?), "duplicate raw profile");
        receipt_hash(&file["sha256"])?;
    }
    Ok(raw.iter().partition(|p| p["pid"] == pid))
}

fn status(row: &Value) -> Result<&'static str> {
    ensure!(
        row["test_exit"] == 0 && row["child_profiles_qualified"] == false,
        "invalid parent exit or profile attribution"
    );
    receipt_hash(&row["object_sha256"])?;
    let (parents, children) = profiles(row)?;
    let totals = &row["totals_for_this_object_only"];
    if row["tests_passed"].is_null() {
        ensure!(
            totals.is_null()
                && row["profile_sha256"].is_null()
                && row["parent_profiles"].is_null()
                && row["child_profiles_unqualified"].is_null(),
            "empty run has measurements"
        );
        return Ok("unqualified-empty-tests");
    }
    ensure!(
        row["tests_passed"].as_u64().context("test count")? > 0,
        "zero passes"
    );
    receipt_hash(&row["profile_sha256"])?;
    ensure!(
        !parents.is_empty()
            && row["parent_profiles"] == json!(parents)
            && row["child_profiles_unqualified"] == json!(children),
        "parent profile partition mismatch"
    );
    let branches = &totals["branches"];
    let count = branches["count"].as_u64().context("branch count")?;
    let covered = branches["covered"].as_u64().context("covered")?;
    ensure!(
        covered <= count && branches["notcovered"] == count - covered,
        "invalid branch count"
    );
    Ok(if count == 0 {
        "unqualified-empty-production-scope"
    } else {
        MEASURED
    })
}

struct Host {
    sources: Value,
    rows: BTreeMap<String, &'static str>,
    report: Value,
    clean: bool,
}

fn inspect(rev: &str, triple: &str, proof: &Value, collector: &Value) -> Result<Host> {
    let replay = &proof["replay"];
    ensure!(
        proof["passed"] == true
            && proof["verified"] == true
            && proof["cancelled"] == false
            && replay["revision"] == rev
            && replay["selection"] == json!([])
            && replay["toolchain"] == "nightly-2026-10-09",
        "expected full successful native replay"
    );
    let source = collector["source"].as_str().context("collector commit")?;
    ensure!(
        source.len() == 40
            && source.bytes().all(|b| b.is_ascii_hexdigit())
            && replay["collector_commit"] == source
            && collector["dirty"] == false
            && collector["cancelled"] == false
            && collector["flags"]
                == json!([
                    "-C",
                    "instrument-coverage",
                    "-Z",
                    "coverage-options=condition"
                ]),
        "collector identity or mode mismatch"
    );
    let compiler = collector["compiler"].as_str().context("compiler")?;
    ensure!(
        compiler
            .lines()
            .filter_map(|s| s.strip_prefix("host: "))
            .eq([triple]),
        "wrong compiler host"
    );
    let sources = &collector["source_hashes"];
    ensure!(
        sources.as_object().is_some_and(|m| !m.is_empty())
            && sources["tools/coverage-fixture.rs"].is_string()
            && sources["tools/coverage-fixture.rs"] == collector["fixture_sha256"],
        "missing source inventory"
    );
    let artifacts = collector["artifacts"].as_array().context("artifacts")?;
    let mut expected = BTreeMap::new();
    for a in artifacts {
        ensure!(
            a["selected"].is_boolean() && a["eligible"] == a["selected"],
            "partial artifact selection"
        );
        if a["eligible"] == true {
            let label = a["label"].as_str().context("label")?;
            ensure!(
                !label.is_empty() && expected.insert(label, a).is_none(),
                "duplicate or empty label"
            );
        }
    }
    let mut rows = BTreeMap::new();
    for row in collector["results"].as_array().context("results")? {
        let label = row["label"].as_str().context("result label")?;
        let artifact = expected
            .remove(label)
            .context("unexpected or duplicate result")?;
        ensure!(
            artifact
                .as_object()
                .context("artifact")?
                .iter()
                .all(|(k, v)| row.get(k) == Some(v)),
            "artifact drift for {label}"
        );
        let verdict = status(row)?;
        ensure!(row["status"] == verdict, "wrong status for {label}");
        rows.insert(label.to_owned(), verdict);
    }
    ensure!(
        !rows.is_empty() && expected.is_empty(),
        "incomplete result set"
    );
    let measured = rows.values().filter(|s| **s == MEASURED).count();
    let all = rows.len() == measured;
    let state = if all {
        "completed-separated-reports"
    } else {
        "degraded-separated-reports"
    };
    ensure!(
        replay["measured"] == measured
            && replay["attempted"] == rows.len()
            && replay["unqualified"] == rows.len() - measured
            && replay["all_selected_qualified"] == all
            && collector["passed"] == all
            && replay["status"] == state
            && collector["status"] == state,
        "verdict drift"
    );
    let clean = source == rev
        && proof["dirty"] == false
        && proof["source"] == rev
        && proof["source_hashes"] == *sources;
    let mut report = json!({"measured":measured,"unqualified":rows.len()-measured,"host":triple,"collector_commit":source,
        "collector_sha256":replay["evidence_sha256"],"replay_commit":proof["source"],"replay_dirty":proof["dirty"],"same_clean_revision":clean});
    if proof.get("tooling_replay").is_some() {
        report["tooling"] = crate::coverage_verify::tooling_receipt(proof, collector)?;
    }
    if proof.get("child_replay").is_some() {
        report["children"] = crate::coverage_verify::children::receipt(proof, collector)?;
    }
    Ok(Host {
        sources: sources.clone(),
        rows,
        report,
        clean,
    })
}

fn load(dir: &Path, pin: &str, rev: &str, triple: &str) -> Result<Host> {
    ensure!(dir.symlink_metadata()?.is_dir(), "expected host directory");
    let proof = pinned(&dir.join("replay.json"), pin)?;
    let collector = pinned(
        &dir.join("collector.json"),
        proof["replay"]["evidence_sha256"]
            .as_str()
            .context("collector pin")?,
    )?;
    let mut host = inspect(rev, triple, &proof, &collector)?;
    host.report["replay_sha256"] = json!(pin);
    Ok(host)
}

fn compare(rev: &str, mac: Host, linux: Host) -> Result<Value> {
    ensure!(
        mac.report.get("children").is_some() == linux.report.get("children").is_some(),
        "only one host supplied child evidence"
    );
    ensure!(
        mac.report.get("tooling").is_some() == linux.report.get("tooling").is_some(),
        "only one host supplied tooling evidence"
    );
    ensure!(
        mac.sources == linux.sources && mac.rows.keys().eq(linux.rows.keys()),
        "host sources or target sets differ"
    );
    let mut gaps = BTreeMap::new();
    let mut shared = 0;
    for (label, m) in &mac.rows {
        let l = linux.rows[label];
        if *m != MEASURED || l != MEASURED {
            shared += usize::from(*m != MEASURED && l != MEASURED);
            gaps.insert(label, json!({"mac":m,"linux":l}));
        }
    }
    Ok(
        json!({"scope":"separate parent condition reports only","revision":rev,"mac":mac.report,"linux":linux.report,
        "labels":mac.rows.len(),"unqualified_on_both":shared,"gaps":gaps,
        "complete":gaps.is_empty() && mac.clean && linux.clean}),
    )
}

pub(super) fn pair(
    input: &Path,
    rev: &str,
    mac_pin: &str,
    linux_pin: &str,
    sources: Option<&Value>,
) -> Result<Value> {
    let mac = load(&input.join("mac"), mac_pin, rev, "aarch64-apple-darwin")?;
    let linux = load(
        &input.join("linux"),
        linux_pin,
        rev,
        "aarch64-unknown-linux-gnu",
    )?;
    if let Some(expected) = sources {
        ensure!(
            mac.sources == *expected && mac.clean && linux.clean,
            "coverage source or replay revision mismatch"
        );
    }
    compare(rev, mac, linux)
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let rev = &opts.revision;
    commit(&run.root, rev)?;
    let report = pair(&opts.input, rev, &opts.mac_sha256, &opts.linux_sha256, None)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    ensure!(
        report["complete"] == true,
        "incomplete native coverage pair"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const REV: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn fixture() -> (Value, Value) {
        let hashes = json!({"tools/coverage-fixture.rs":"fixture"});
        let state = "completed-separated-reports";
        let proof = json!({"passed":true,"verified":true,"cancelled":false,"source":REV,"dirty":false,"source_hashes":hashes,
      "replay":{"revision":REV,"selection":[],"toolchain":"nightly-2026-10-09","collector_commit":REV,"attempted":1,"measured":1,"unqualified":0,"all_selected_qualified":true,"status":state}});
        let raw =
            json!({"pid":7,"path":"/raw/7-a.profraw","name_valid":true,"sha256":"a".repeat(64)});
        let child =
            json!({"pid":8,"path":"/raw/8-b.profraw","name_valid":true,"sha256":"b".repeat(64)});
        let c = json!({"source":REV,"dirty":false,"cancelled":false,"flags":["-C","instrument-coverage","-Z","coverage-options=condition"],
      "compiler":"host: native","source_hashes":hashes,"fixture_sha256":"fixture","artifacts":[{"label":"a","eligible":true,"selected":true}],
      "results":[{"label":"a","eligible":true,"selected":true,"test_exit":0,"child_profiles_qualified":false,"tests_passed":1,
      "pid":7,"object_sha256":"c".repeat(64),"profile_sha256":"d".repeat(64),
      "all_raw_profiles":[raw,child],"parent_profiles":[raw],"child_profiles_unqualified":[child],
      "totals_for_this_object_only":{"branches":{"count":2,"covered":1,"notcovered":1}},"status":MEASURED}],"passed":true,"status":state});
        (proof, c)
    }
    #[test]
    fn ordinary_parents_require_a_consistent_profile_partition() {
        let (proof, collector) = fixture();
        let row = &collector["results"][0];
        assert_eq!(status(row).unwrap(), MEASURED);
        for (key, value) in [
            ("object_sha256", Value::Null),
            ("profile_sha256", json!("A".repeat(64))),
            ("pid", json!(0)),
            ("pid", json!(u64::from(u32::MAX) + 1)),
            ("parent_profiles", json!([])),
            ("child_profiles_unqualified", json!([])),
            (
                "all_raw_profiles",
                row["child_profiles_unqualified"].clone(),
            ),
        ] {
            let mut changed = collector.clone();
            changed["results"][0][key] = value;
            assert!(inspect(REV, "native", &proof, &changed).is_err(), "{key}");
        }
        for (key, value) in [
            ("name_valid", json!(false)),
            ("sha256", json!("bad")),
            ("path", json!("9-a.profraw")),
            ("path", json!("7-.profraw")),
            ("path", json!("7-a.txt")),
        ] {
            let mut changed = row.clone();
            for list in ["parent_profiles", "all_raw_profiles"] {
                changed[list][0][key] = value.clone();
            }
            assert!(status(&changed).is_err(), "{key} {value}");
        }
        let mut duplicate = row.clone();
        for list in ["parent_profiles", "all_raw_profiles"] {
            duplicate[list]
                .as_array_mut()
                .unwrap()
                .push(row["parent_profiles"][0].clone());
        }
        assert!(status(&duplicate).is_err());
    }

    #[test]
    fn parent_counts_and_empty_test_receipts_are_distinct() {
        let (_, collector) = fixture();
        let mut row = collector["results"][0].clone();
        let totals = "totals_for_this_object_only";
        row[totals]["branches"]["notcovered"] = json!(2);
        assert!(status(&row).is_err());
        row[totals]["branches"] = json!({"count":0,"covered":0,"notcovered":0});
        assert_eq!(status(&row).unwrap(), "unqualified-empty-production-scope");
        row["tests_passed"] = Value::Null;
        row[totals] = Value::Null;
        row["profile_sha256"] = Value::Null;
        assert!(status(&row).is_err());
        row["parent_profiles"] = Value::Null;
        row["child_profiles_unqualified"] = Value::Null;
        assert_eq!(status(&row).unwrap(), "unqualified-empty-tests");
    }

    #[test]
    fn pair_requires_clean_replays_and_identical_source_and_labels() {
        let (mut p, c) = fixture();
        let host = || {
            let (p, c) = fixture();
            inspect(REV, "native", &p, &c).unwrap()
        };
        assert_eq!(compare(REV, host(), host()).unwrap()["complete"], true);
        let mut one = host();
        one.report["tooling"] = json!({});
        assert!(compare(REV, one, host()).is_err());
        let mut one = host();
        one.report["children"] = json!({});
        assert!(compare(REV, host(), one).is_err());
        let mut invalid = p.clone();
        invalid["tooling_replay"] = Value::Null;
        assert!(inspect(REV, "native", &invalid, &c).is_err());
        p["dirty"] = json!(true);
        assert_eq!(
            compare(REV, host(), inspect(REV, "native", &p, &c).unwrap()).unwrap()["complete"],
            false
        );
        let mut other = host();
        other.sources["other"] = json!(true);
        assert!(compare(REV, host(), other).is_err());
        let mut other = host();
        other.rows.insert("extra".into(), MEASURED);
        assert!(compare(REV, other, host()).is_err());
        let mut other = host();
        other.rows.insert("a".into(), "unqualified-empty-tests");
        let report = compare(REV, other, host()).unwrap();
        assert_eq!(report["complete"], false);
        assert_eq!(report["unqualified_on_both"], 0);
    }
    #[test]
    fn incomplete_or_inconsistent_inputs_fail_before_comparison() {
        let (p, c) = fixture();
        assert!(inspect(REV, "other", &p, &c).is_err());
        for (key, val) in [
            ("selection", json!(["a"])),
            ("attempted", json!(2)),
            ("measured", json!(0)),
            ("all_selected_qualified", json!(false)),
        ] {
            let mut proof = p.clone();
            proof["replay"][key] = val;
            assert!(inspect(REV, "native", &proof, &c).is_err());
        }
        for results in [json!([]), json!([c["results"][0], c["results"][0]])] {
            let mut x = c.clone();
            x["results"] = results;
            assert!(inspect(REV, "native", &p, &x).is_err());
        }
        for (key, val) in [
            ("selected", json!(false)),
            ("child_profiles_qualified", json!(true)),
            ("test_exit", json!(1)),
            ("tests_passed", Value::Null),
            (
                "totals_for_this_object_only",
                json!({"branches":{"count":0,"covered":0}}),
            ),
        ] {
            let mut x = c.clone();
            x["results"][0][key] = val;
            assert!(inspect(REV, "native", &p, &x).is_err());
        }
    }
}
