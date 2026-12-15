//! Replay direct children separately. Only test drivers with a reviewed
//! executable and a fixed launch count participate.
use super::{Replay, array, check_dir, regular, source_key};
use crate::{
    assurance::Campaign,
    coverage,
    support::{path, sha, text},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub const ENV: &str = "WDB_TEST_COVERAGE_LAUNCHES";

const GROUPS: [(&str, &str, usize); 5] = [
    ("study-peer::cli", "study-peer", 11),
    ("study-peer::service_diagnostics", "study-peer", 23),
    ("weekend-replicate::audit_cli", "weekend-replicate", 12),
    // Seven list runs, three invalid shards and two failing Cargo commands.
    ("xtask::commands", "xtask", 12),
    // Four supervision and table calls, ten admission or setup failures and one cancellation.
    ("xtask::supervise", "xtask", 15),
];

pub fn policy(label: &str) -> Option<(&'static str, usize)> {
    GROUPS
        .into_iter()
        .find(|g| g.0 == label)
        .map(|(_, app, n)| (app, n))
}

pub fn launches(dir: &Path) -> Result<Value> {
    check_dir(dir)?;
    let mut launched = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        regular(&p)?;
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .context("launch PID")?;
        let pid = name.parse::<u32>()?;
        ensure!(
            pid > 0
                && pid.to_string() == name
                && p.metadata()?.len() <= 16384
                && launched.len() < 64,
            "invalid launch record"
        );
        launched.insert(pid, fs::read_to_string(p)?);
    }
    Ok(json!(launched))
}

fn bind(row: &Value, artifacts: &[Value], records: &Value) -> Result<(PathBuf, String)> {
    let (program, count) = policy(text(&row["label"])?).context("unreviewed child target")?;
    let label = format!("{program}::{program}");
    let mut matching = artifacts.iter().filter(|a| {
        a["label"] == label && a["profile_test"] == false && a["kind"] == json!(["bin"])
    });
    let artifact = matching.next().context("missing child executable")?;
    ensure!(
        matching.next().is_none() && row["package_id"] == artifact["package_id"],
        "ambiguous or unrelated binary"
    );
    let object = text(&artifact["object"])?;
    let launched = records.as_object().context("launch inventory")?;
    let children = array(&row["child_profiles_unqualified"])?;
    ensure!(
        launched.len() == count && children.len() == count && *records == row["direct_launches"],
        "launch inventory drift"
    );
    let mut seen = BTreeSet::new();
    for child in children {
        let pid = child["pid"].as_u64().context("child PID")?;
        ensure!(
            (1..=u32::MAX as u64).contains(&pid)
                && pid != row["pid"]
                && seen.insert(pid)
                && launched.get(&pid.to_string()).and_then(Value::as_str) == Some(object),
            "unbound child profile"
        );
    }
    Ok((object.into(), text(&artifact["object_sha256"])?.into()))
}

/// Validate pinned replay metadata. Raw profiles and the merged digest still
/// require native replay with the pinned LLVM tools.
pub(crate) fn receipt(proof: &Value, collector: &Value) -> Result<Value> {
    let report = &proof["child_replay"];
    let groups = array(&report["direct_children"])?;
    ensure!(
        report["revision"] == proof["replay"]["revision"]
            && report["evidence_sha256"] == proof["replay"]["evidence_sha256"]
            && groups.len() == GROUPS.len(),
        "child replay identity or inventory mismatch"
    );
    let inputs = &collector["source_hashes"];
    let mut result = BTreeMap::new();
    for (label, app, count) in GROUPS {
        let group = groups
            .iter()
            .find(|g| g["parent"] == label)
            .context("missing child group")?;
        let row = array(&collector["results"])?
            .iter()
            .find(|r| r["label"] == label)
            .context("missing child parent")?;
        let (_, hash) = bind(
            row,
            array(&collector["artifacts"])?,
            &row["direct_launches"],
        )?;
        let pid = row["pid"]
            .as_u64()
            .filter(|p| (1..=u32::MAX as u64).contains(p))
            .context("parent PID")?;
        let (parents, children): (Vec<_>, Vec<_>) = array(&row["all_raw_profiles"])?
            .iter()
            .partition(|p| p["pid"] == pid);
        ensure!(
            !parents.is_empty()
                && json!(parents) == row["parent_profiles"]
                && json!(children) == row["child_profiles_unqualified"]
                && row["tests_passed"].as_u64().is_some_and(|n| n > 0)
                && group["binary"] == app
                && group["profiles"] == count
                && super::receipt_hash(&group["object_sha256"])? == hash,
            "child profile or executable mismatch for {label}"
        );
        let profile = super::receipt_hash(&group["profile_sha256"])?;
        let mut summary = json!({"parent":label,"binary":app,"object_sha256":hash,
            "profile_sha256":profile,"profiles":count});
        if app == "xtask" {
            let tools = &group["tooling"];
            let files = serde_json::from_value(tools["files"].clone())?;
            ensure!(
                tools["files"]["xtask/src/main.rs"]["covered_regions"]
                    .as_u64()
                    .is_some_and(|n| n > 0)
                    && super::tooling::aggregate(inputs, "xtask::xtask", files)? == *tools,
                "invalid child tooling counts for {label}"
            );
            summary["scope"] = json!("tooling only");
            summary["tooling"] = tools.clone();
            ensure!(summary == *group, "mixed child tooling scope");
            summary["tooling"]
                .as_object_mut()
                .context("child tooling")?
                .remove("files");
        } else {
            let files = array(&group["files"])?;
            let prefix = format!("apps/{app}/src/");
            let names = files.iter().map(text).collect::<Result<Vec<_>>>()?;
            ensure!(
                names
                    .windows(2)
                    .all(|pair| Path::new(pair[0]) < Path::new(pair[1]))
                    && names.iter().all(|name| inputs[*name].is_string())
                    && names.iter().any(|name| name.starts_with(&prefix))
                    && group["covered_branches"]
                        .as_u64()
                        .context("child covered")?
                        <= group["branches"].as_u64().context("child branches")?,
                "invalid child source or branch counts for {label}"
            );
            summary["branches"] = group["branches"].clone();
            summary["covered_branches"] = group["covered_branches"].clone();
            summary["files"] = json!(names);
            ensure!(summary == *group, "mixed child application scope");
            summary
                .as_object_mut()
                .context("child report")?
                .remove("files");
        }
        result.insert(label, summary);
    }
    Ok(json!(result))
}

impl Replay<'_> {
    pub(super) fn children(
        &self,
        c: &mut Campaign<'_>,
        i: usize,
        row: &Value,
        artifacts: &[Value],
    ) -> Result<Value> {
        let name = format!("object-{i:03}");
        let dir = self.dir.join(&name);
        let records = launches(&dir.join("launches"))?;
        let (original, hash) = bind(row, artifacts, &records)?;
        let saved = self.dir.join("by-hash");
        let binary = if saved.try_exists()? {
            saved.join(&hash)
        } else {
            original
        };
        regular(&binary)?;
        ensure!(sha(&binary)? == hash, "child binary changed");
        let merged = c.output.join(format!("{name}-children.profdata"));
        let mut args = vec![
            path(self.llvm.join("llvm-profdata")),
            path("merge"),
            path("-sparse"),
        ];
        // Parent replay has checked the complete profile directory and partition.
        for r in array(&row["child_profiles_unqualified"])? {
            let file = dir.join("profiles").join(
                Path::new(text(&r["path"])?)
                    .file_name()
                    .context("profile name")?,
            );
            regular(&file)?;
            ensure!(sha(&file)? == r["sha256"], "child profile changed");
            args.push(path(file));
        }
        args.extend([path("-o"), path(&merged)]);
        coverage::checked_llvm(c, args, &format!("{name}-children-merge"))?;
        let app = policy(text(&row["label"])?).context("child target")?.0;
        if app == "xtask" {
            let profile = sha(&merged)?;
            let export = coverage::checked_llvm(
                c,
                vec![
                    path(self.llvm.join("llvm-cov")),
                    path("export"),
                    path("-summary-only"),
                    path(&binary),
                    path(format!("-instr-profile={}", merged.display())),
                ],
                &format!("{name}-children-export"),
            )?;
            let summary = super::tooling::summarize(
                self.original,
                self.inputs,
                "xtask::xtask",
                &serde_json::from_str(&export)?,
            )?;
            ensure!(
                summary["files"]["xtask/src/main.rs"]["covered_regions"]
                    .as_u64()
                    .is_some_and(|n| n > 0)
                    && sha(&binary)? == hash
                    && sha(&merged)? == profile,
                "unexecuted xtask entry or changed child inputs"
            );
            return Ok(
                json!({"parent":row["label"],"binary":app,"object_sha256":hash,
                "profiles":records.as_object().unwrap().len(),"profile_sha256":profile,
                "scope":"tooling only","tooling":summary}),
            );
        }
        let export = coverage::checked_llvm(
            c,
            vec![
                path(self.llvm.join("llvm-cov")),
                path("export"),
                path(&binary),
                path(format!("-instr-profile={}", merged.display())),
                path(format!("-ignore-filename-regex={}", self.exclusions)),
            ],
            &format!("{name}-children-export"),
        )?;
        let export: Value = serde_json::from_str(&export)?;
        let data = coverage::export_data(&export)?;
        let (branches, covered) = coverage::metric_counts(&data["totals"], "branches")?;
        let mut files = BTreeSet::new();
        for item in array(&data["files"])? {
            let key = source_key(self.original, Path::new(text(&item["filename"])?))?;
            ensure!(
                self.inputs
                    .get(key.to_str().context("source name")?)
                    .is_some()
                    && files.insert(key),
                "unbound or repeated child source"
            );
        }
        ensure!(
            files
                .iter()
                .any(|p| p.starts_with(Path::new("apps").join(app).join("src")))
                && sha(&binary)? == hash,
            "missing application mapping or changed child"
        );
        Ok(
            json!({"parent":row["label"],"binary":app,"object_sha256":hash,"profiles":records.as_object().unwrap().len(),
        "branches":branches,"covered_branches":covered,"files":files,"profile_sha256":sha(&merged)?}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_receipts_require_every_partition_and_keep_scopes_separate() {
        let mut artifacts = BTreeMap::new();
        let mut rows = vec![];
        let mut groups = vec![];
        let mut sources = json!({});
        for (label, app, count) in GROUPS {
            let path = format!("/bin/{app}");
            let object = "a".repeat(64);
            let profile = "b".repeat(64);
            artifacts.insert(
                app,
                json!({"label":format!("{app}::{app}"),"kind":["bin"],"profile_test":false,
                "object":path,"object_sha256":object,"package_id":app}),
            );
            let records = (1..=count)
                .map(|pid| (pid, &path))
                .collect::<BTreeMap<_, _>>();
            let mut raw = (1..=count)
                .map(|pid| json!({"pid":pid}))
                .collect::<Vec<_>>();
            let children = raw.clone();
            raw.push(json!({"pid":99}));
            rows.push(
                json!({"label":label,"pid":99,"package_id":app,"direct_launches":records,
                "tests_passed":1,"all_raw_profiles":raw,"parent_profiles":[{"pid":99}],
                "child_profiles_unqualified":children}),
            );
            let mut group = json!({"parent":label,"binary":app,"profiles":count,
                "object_sha256":object,"profile_sha256":profile});
            if app == "xtask" {
                sources["xtask/src/main.rs"] = json!("src");
                group["scope"] = json!("tooling only");
                group["tooling"] = json!({"branches":2,"covered_branches":1,"regions":4,"covered_regions":2,
                    "unmapped_xtask_sources":[],"branch_status":"measured",
                    "files":{"xtask/src/main.rs":{"branches":2,"covered_branches":1,"regions":4,"covered_regions":2}}});
            } else {
                let entry = format!("apps/{app}/src/main.rs");
                sources[&entry] = json!("src");
                group["files"] = json!([entry]);
                group["branches"] = json!(2);
                group["covered_branches"] = json!(1);
            }
            groups.push(group);
        }
        let collector = json!({"artifacts":artifacts.into_values().collect::<Vec<_>>(),
            "results":rows,"source_hashes":sources});
        let proof = json!({"replay":{"revision":"rev","evidence_sha256":"pin"},
            "child_replay":{"revision":"rev","evidence_sha256":"pin","direct_children":groups}});
        let result = receipt(&proof, &collector).unwrap();
        assert_eq!(result["study-peer::cli"]["profiles"], 11);
        assert_eq!(result["xtask::commands"]["tooling"]["covered_regions"], 2);
        for (key, value) in [
            ("/revision", json!("other")),
            ("/evidence_sha256", json!("other")),
            ("/direct_children/0/parent", json!("xtask::commands")),
            ("/direct_children/0/profiles", json!(10)),
            ("/direct_children/0/object_sha256", json!("b".repeat(64))),
            ("/direct_children/0/profile_sha256", json!("bad")),
            ("/direct_children/0/covered_branches", json!(3)),
            ("/direct_children/0/files/0", json!("xtask/src/main.rs")),
            ("/direct_children/3/scope", json!("application")),
            ("/direct_children/4/tooling/regions", json!(0)),
        ] {
            let mut bad = proof.clone();
            *bad["child_replay"].pointer_mut(key).unwrap() = value;
            assert!(receipt(&bad, &collector).is_err(), "{key}");
        }
        let mut bad = collector.clone();
        bad["results"][0]["all_raw_profiles"][0]["pid"] = json!(99);
        assert!(receipt(&proof, &bad).is_err());
    }
    #[test]
    fn xtask_harnesses_require_their_own_launch_count_and_non_test_binary() {
        for (label, count, other) in [
            ("xtask::commands", 12, "xtask::supervise"),
            ("xtask::supervise", 15, "xtask::commands"),
        ] {
            let records = json!(
                (1..=count)
                    .map(|pid| (pid, "/bin/xtask"))
                    .collect::<BTreeMap<_, _>>()
            );
            let mut row = json!({"label":label,"pid":16,"package_id":"tools","direct_launches":records,
            "child_profiles_unqualified":(1..=count).map(|pid|json!({"pid":pid})).collect::<Vec<_>>()});
            let mut binary = json!({"label":"xtask::xtask","profile_test":false,"kind":["bin"],"package_id":"tools","object":"/bin/xtask","object_sha256":"hash"});
            assert!(bind(&row, &[binary.clone()], &records).is_ok());
            binary["profile_test"] = json!(true);
            assert!(bind(&row, &[binary.clone()], &records).is_err());
            binary["profile_test"] = json!(false);
            row["label"] = json!(other);
            assert!(bind(&row, &[binary], &records).is_err());
        }
    }
    #[test]
    fn every_launch_needs_one_distinct_child_profile_for_the_exact_binary() {
        let binary = json!({"label":"study-peer::study-peer","profile_test":false,"kind":["bin"],"package_id":"study","object":"/out/study-peer","object_sha256":"hash"});
        let artifacts = [binary.clone()];
        let records = json!(
            (1..=11)
                .map(|pid| (pid, "/out/study-peer"))
                .collect::<BTreeMap<_, _>>()
        );
        let row = json!({"label":"study-peer::cli","pid":12,"package_id":"study","direct_launches":records,
        "child_profiles_unqualified":(1..=11).map(|pid|json!({"pid":pid})).collect::<Vec<_>>()});
        assert_eq!(
            bind(&row, &artifacts, &records).unwrap().0,
            Path::new("/out/study-peer")
        );
        assert!(bind(&row, &[], &records).is_err());
        assert!(bind(&row, &[binary.clone(), binary], &records).is_err());
        for pid in [2, 12, 13] {
            let mut r = row.clone();
            r["child_profiles_unqualified"][0]["pid"] = json!(pid);
            assert!(bind(&r, &artifacts, &records).is_err());
        }
        let mut r = row.clone();
        r["direct_launches"]["1"] = json!("/other/study-peer");
        assert!(bind(&r, &artifacts, &r["direct_launches"]).is_err());
        assert!(bind(&row, &artifacts, &r["direct_launches"]).is_err());
        let mut r = row.clone();
        r["child_profiles_unqualified"]
            .as_array_mut()
            .unwrap()
            .pop();
        r["direct_launches"].as_object_mut().unwrap().remove("9");
        assert!(bind(&r, &artifacts, &r["direct_launches"]).is_err());
    }
}
