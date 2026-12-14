//! Arrange original, independently pinned downloads for offline bundle replay.
//! Directory creation reserves a fresh output. Only the final pins file commits it.
use super::{
    Hosted, Options, Scheduled, digest, host_schedule, inputs, inventory, load, publish_pins,
    scheduled,
};
use crate::{
    r1_plan::qualify::{Candidate, Files, MANIFEST, plan_for, save},
    support::{Run, copy_qualification_tree},
};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

type Pins = BTreeMap<String, String>;

fn copy_pinned(from: &Path, to: &Path, pin: &str) -> Result<()> {
    let bytes = fs::read(from)?;
    ensure!(digest(&bytes) == pin, "dispatch input changed");
    fs::write(to, bytes)?;
    Ok(())
}

fn host(root: &Path, opts: &Options, files: &Files, pins: Pins) -> Result<String> {
    let d = &opts.dispatch;
    save(&root.join("plan"), files)?;
    let hosted = root.join("hosted-plan");
    fs::create_dir(&hosted)?;
    for (name, bytes) in files {
        if name != MANIFEST {
            fs::write(hosted.join(name), bytes)?;
        }
    }
    copy_pinned(&d.jobs, &root.join("jobs.json"), &d.jobs_sha256)?;
    if let Some(path) = &d.retries {
        copy_pinned(
            path,
            &root.join("retries.json"),
            d.retries_sha256.as_deref().context("missing retries pin")?,
        )?;
    }
    let bytes = serde_json::to_vec_pretty(&pins)?;
    fs::write(root.join("receipts/pins.json"), &bytes)?;
    let descriptor = Hosted {
        base: d.candidate.base.clone(),
        run_id: d.run_id,
        attempt: d.attempt,
        plan_sha256: d.plan_sha256.clone(),
        jobs_sha256: d.jobs_sha256.clone(),
        retries_sha256: d.retries_sha256.clone(),
        pins_sha256: digest(&bytes),
    };
    let bytes = serde_json::to_vec_pretty(&descriptor)?;
    fs::write(root.join("hosted.json"), &bytes)?;
    Ok(digest(&bytes))
}

fn reserve(input: &Path, output: &Path) -> Result<()> {
    let parent = output.parent().context("missing output parent")?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    ensure!(
        !dunce::canonicalize(parent)?.starts_with(dunce::canonicalize(input)?),
        "output inside downloaded receipts"
    );
    fs::create_dir(output)?;
    Ok(())
}

// Check all supplied platforms before copying any of the worker logs.
fn select<'a>(
    dispatch: &'a super::Dispatch,
    target: &Files,
    pins: &Pins,
) -> Result<Vec<Scheduled<'a>>> {
    ensure!(!pins.is_empty(), "no supplied workers");
    let mut jobs = scheduled(dispatch, true)?;
    jobs.retain(|job| pins.contains_key(&job.artifact.0));
    ensure!(jobs.len() == pins.len(), "unscheduled hosted receipts");
    let mut checked = BTreeSet::new();
    for job in &jobs {
        let (name, id, _) = &job.artifact;
        ensure!(dispatch.passed.contains(id), "job did not pass: {name}");
        if let Some(row) = &job.row {
            let label = row["os"].as_str().context("missing host")?;
            if checked.insert(label) {
                ensure!(
                    host_schedule(target, label)? == host_schedule(&dispatch.files, label)?,
                    "hosted schedule differs for {label}"
                );
            }
        }
    }
    Ok(jobs)
}

pub fn stage(run: &Run, opts: Options, full: bool) -> Result<()> {
    let d = &opts.dispatch;
    let dispatch = load(run, d)?;
    let pins = inputs(&opts.input, &opts.pins_sha256)?;
    let revision = &d.candidate.revision;
    let full_plan = full
        .then(|| {
            plan_for(
                &run.root,
                &Candidate {
                    revision: revision.clone(),
                    base: None,
                },
                true,
            )
        })
        .transpose()?;
    let target = full_plan.as_ref().unwrap_or(&dispatch.files);
    let mut receipts = Pins::new();
    let mut hosts = BTreeMap::<&str, Pins>::new();
    let jobs = select(&dispatch, target, &pins)?;
    reserve(&opts.input, &opts.output)?;
    for Scheduled {
        artifact: (name, _, _),
        row,
    } in jobs
    {
        let pin = &pins[&name];
        let (dest, windows) = if let Some(row) = row {
            let label = row["os"].as_str().context("missing host")?;
            let key = match label {
                "ubuntu-latest" => "linux",
                "macos-latest" => "mac",
                "windows-latest" => "windows",
                _ => anyhow::bail!("unsupported host"),
            };
            if key == "windows" {
                let profile = row["profile"].as_str().context("missing profile")?;
                (
                    opts.output.join("coordinator").join(profile),
                    Some((format!("windows_{profile}"), "mutations/evidence.json")),
                )
            } else {
                hosts
                    .entry(key)
                    .or_default()
                    .insert(name.clone(), pin.clone());
                (
                    opts.output
                        .join("unix")
                        .join(key)
                        .join("receipts")
                        .join(&name),
                    None,
                )
            }
        } else {
            (
                opts.output.join("publication"),
                Some(("publication".into(), "evidence.json")),
            )
        };
        fs::create_dir_all(dest.parent().context("worker destination")?)?;
        copy_qualification_tree(&opts.input.join(name), &dest)?;
        let hashes = inventory(&dest, pin)?;
        if let Some((key, path)) = windows {
            receipts.insert(
                key,
                hashes
                    .get(path)
                    .context("missing Windows evidence")?
                    .clone(),
            );
        }
    }
    for (key, group) in hosts {
        let root = opts.output.join("unix").join(key);
        receipts.insert(
            format!("hosted_{key}"),
            host(&root, &opts, &dispatch.files, group)?,
        );
    }
    let plan_sha256 = digest(&target[MANIFEST]);
    let bytes = serde_json::to_vec_pretty(
        &json!({"revision":revision,"plan_sha256":plan_sha256,"receipts":receipts}),
    )?;
    publish_pins(&opts.output, |file| fs::write(file, &bytes))?;
    println!("{}", digest(&bytes));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn selection_requires_successful_jobs_and_exact_host_schedule() {
        let matrix =
            json!({"include":[{"os":"ubuntu-latest","list":"a","profile":"debug","shard":0}]});
        let mut dispatch = super::super::Dispatch {
            pages: vec![json!({"jobs":[{"id":8,"run_attempt":2}]})],
            files: Files::from([
                ("matrix.json".into(), matrix.to_string().into_bytes()),
                ("a".into(), b"one\ntwo\n".to_vec()),
            ]),
            jobs: BTreeMap::from([("R1 ubuntu-latest debug shard 0".into(), 8)]),
            passed: BTreeSet::from([8]),
        };
        let target = dispatch.files.clone();
        let mut pins = Pins::new();
        assert!(select(&dispatch, &target, &pins).is_err());
        pins.insert("r1-ubuntu-latest-debug-0-2".into(), "pin".into());
        assert_eq!(select(&dispatch, &target, &pins).unwrap().len(), 1);
        let mut changed = target.clone();
        changed.insert("a".into(), b"two\none\n".to_vec());
        assert!(select(&dispatch, &changed, &pins).is_err());
        pins.insert("r1-ubuntu-latest-debug-0-1".into(), "old".into());
        assert!(select(&dispatch, &target, &pins).is_err());
        pins.remove("r1-ubuntu-latest-debug-0-1");
        dispatch.passed.clear();
        assert!(select(&dispatch, &target, &pins).is_err());
    }

    #[test]
    fn output_is_exclusive_and_cannot_recurse_into_downloads() {
        let tmp = Scratch::new(&std::env::temp_dir(), "stage-hosted").unwrap();
        let input = tmp.path().join("input");
        fs::create_dir(&input).unwrap();
        let nested = input.join("nested");
        assert!(reserve(&input, &nested).is_err());
        assert!(!nested.exists());
        let output = tmp.path().join("out");
        reserve(&input, &output).unwrap();
        assert!(reserve(&input, &output).is_err());
        assert!(reserve(&input, &input).is_err());
    }

    #[test]
    fn changed_dispatch_inputs_are_never_re_pinned() {
        let tmp = Scratch::new(&std::env::temp_dir(), "stage-pins").unwrap();
        let source = tmp.path().join("source");
        let dest = tmp.path().join("saved");
        fs::write(&source, b"jobs").unwrap();
        assert!(copy_pinned(&source, &dest, &digest(b"other")).is_err());
        assert!(!dest.exists());
        copy_pinned(&source, &dest, &digest(b"jobs")).unwrap();
        assert_eq!(fs::read(dest).unwrap(), b"jobs");
    }
}
