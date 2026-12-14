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

pub fn policy(label: &str) -> Option<(&'static str, usize)> {
    match label {
        "study-peer::cli" => Some(("study-peer", 11)),
        "study-peer::service_diagnostics" => Some(("study-peer", 23)),
        "weekend-replicate::audit_cli" => Some(("weekend-replicate", 12)),
        // Seven list runs, three invalid shards and two failing Cargo commands.
        "xtask::commands" => Some(("xtask", 12)),
        // Four supervision and table calls, ten admission or setup failures and one cancellation.
        "xtask::supervise" => Some(("xtask", 15)),
        _ => None,
    }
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
            pid != row["pid"]
                && seen.insert(pid)
                && launched.get(&pid.to_string()).and_then(Value::as_str) == Some(object),
            "unbound child profile"
        );
    }
    Ok((object.into(), text(&artifact["object_sha256"])?.into()))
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
