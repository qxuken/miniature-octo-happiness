//! Local R1 execution. Every attempt gets its own directory. A completion
//! record is written only after the saved worker evidence has replayed.
pub mod hosts;
use super::{Candidate, Files, digest, schedule, verify};
use crate::{
    mutations::{self, receipt},
    support::{Run, qualification_inventory},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

#[derive(Debug, Args)]
pub struct Options {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    plan: PathBuf,
    #[arg(long)]
    plan_sha256: String,
    /// Local attempt store outside the source inventory, e.g. target/qualification.
    #[arg(long)]
    runs: PathBuf,
    /// Select a single local matrix job, e.g. ubuntu-latest-0-debug.
    #[arg(long)]
    job: Option<String>,
}

#[derive(Debug, Args)]
pub struct Execute {
    #[command(flatten)]
    options: Options,
    /// Recheck completed attempts and run missing jobs.
    #[arg(long)]
    resume: bool,
    /// Explicitly retry a failed, damaged or interrupted attempt.
    #[arg(long, requires = "resume")]
    retry_reason: Option<String>,
}

struct Job<'a> {
    name: String,
    list: &'a str,
    release: bool,
}

fn jobs<'a>(files: &'a Files, os: &str, filter: Option<&str>) -> Result<Vec<Job<'a>>> {
    let matrix: Value = serde_json::from_slice(&files["matrix.json"])?;
    let mut selected = Vec::new();
    for row in matrix["include"].as_array().context("matrix")? {
        if row["os"] != os {
            continue;
        }
        let key = row["list"].as_str().context("list")?;
        let profile = row["profile"].as_str().context("profile")?;
        let name = format!(
            "{}-{profile}",
            key.strip_suffix(".txt").context("case file")?
        );
        if filter.is_none_or(|f| f == name) {
            selected.push(Job {
                name,
                list: std::str::from_utf8(&files[key])?,
                release: profile == "release",
            });
        }
    }
    ensure!(!selected.is_empty(), "no matching local R1 job");
    Ok(selected)
}

fn attempts(parent: &Path) -> Result<usize> {
    if !parent.try_exists()? {
        return Ok(0);
    }
    ensure!(parent.symlink_metadata()?.is_dir(), "invalid job directory");
    let mut count = 0;
    for entry in fs::read_dir(parent)? {
        ensure!(entry?.file_type()?.is_dir(), "unexpected job entry");
        count += 1;
    }
    for i in 1..=count {
        ensure!(
            parent.join(i.to_string()).symlink_metadata()?.is_dir(),
            "attempt sequence gap"
        );
    }
    Ok(count)
}

fn seal(
    dir: &Path,
    identity: &Value,
    job: &Job<'_>,
    source: &receipt::Replay<'_>,
) -> Result<Vec<u8>> {
    let cases = dir.join("cases.txt");
    ensure!(
        cases.symlink_metadata()?.is_file() && fs::read_to_string(cases)? == job.list,
        "saved case list changed"
    );
    ensure!(
        dir.join("attempt.json").symlink_metadata()?.is_file(),
        "invalid attempt record"
    );
    let input = fs::read(dir.join("attempt.json"))?;
    let attempt: Value = serde_json::from_slice(&input)?;
    ensure!(
        &attempt["identity"] == identity,
        "attempt belongs to a different plan or job"
    );
    let worker = dir.join("worker");
    let hashes = qualification_inventory(&worker, &["source", "build"])?;
    receipt::replay(&worker, source, job.list, job.release)?;
    let record = json!({"attempt_sha256":digest(&input),"files":hashes});
    Ok(serde_json::to_vec_pretty(&record)?)
}

fn checked(
    dir: &Path,
    identity: &Value,
    job: &Job<'_>,
    source: &receipt::Replay<'_>,
) -> Result<String> {
    let path = dir.join("complete.json");
    ensure!(
        path.symlink_metadata()?.is_file(),
        "invalid completion record"
    );
    let bytes = fs::read(path)?;
    ensure!(
        bytes == seal(dir, identity, job, source)?,
        "worker files changed"
    );
    Ok(digest(&bytes))
}

struct Session<'a> {
    run: &'a Run,
    root: PathBuf,
    source: receipt::Replay<'a>,
    pin: &'a str,
    retry: Option<&'a str>,
    audit: bool,
}

impl Session<'_> {
    fn job(&self, job: &Job<'_>) -> Result<Value> {
        let parent = self.root.join(&job.name);
        let previous = attempts(&parent)?;
        let device = self.root.metadata()?.dev();
        let identity = |number: usize| {
            json!({"plan_sha256":self.pin,"job":job.name,
            "case_sha256":digest(job.list.as_bytes()),"number":number,"device":device})
        };
        let mut failure = None;
        if previous > 0 {
            let dir = parent.join(previous.to_string());
            match checked(&dir, &identity(previous), job, &self.source) {
                Ok(hash) => return Ok(json!({"attempt":previous,"sha256":hash})),
                Err(err) => {
                    ensure!(
                        self.retry.is_some(),
                        "attempt {previous} rejected ({err:#}), supply --retry-reason to rerun"
                    );
                    failure = Some(format!("{err:#}"));
                }
            }
        }
        ensure!(!self.audit, "missing local receipt");
        if previous == 0 {
            fs::create_dir(&parent)?;
        }
        let number = previous + 1;
        let dir = parent.join(number.to_string());
        fs::create_dir(&dir)?;
        let id = identity(number);
        let attempt = json!({"identity":id,"prior_error":failure,"retry_reason":self.retry.filter(|_|previous>0)});
        fs::write(
            dir.join("attempt.json"),
            serde_json::to_vec_pretty(&attempt)?,
        )?;
        let cases = dir.join("cases.txt");
        fs::write(&cases, job.list)?;
        let worker = dir.join("worker");
        mutations::run_worker(
            self.run,
            mutations::Options {
                prefixes: vec![],
                list: false,
                cases_file: Some(cases),
                output: Some(worker.clone()),
                toolchain: Some("1.100.0".into()),
                release: job.release,
                shard_index: 0,
                shard_count: 1,
            },
        )?;
        let bytes = seal(&dir, &id, job, &self.source)?;
        // Only remove regenerable copies created by this successful invocation.
        for name in ["build", "source"] {
            fs::remove_dir_all(worker.join(name))?;
        }
        fs::write(dir.join("complete.json"), &bytes)?;
        Ok(json!({"attempt":number,"sha256":digest(&bytes)}))
    }
}

pub fn execute(run: &Run, options: Execute) -> Result<()> {
    dispatch(
        run,
        options.options,
        options.resume,
        options.retry_reason,
        false,
    )
}

pub fn audit(run: &Run, options: Options) -> Result<()> {
    dispatch(run, options, true, None, true)
}

fn dispatch(
    run: &Run,
    options: Options,
    resume: bool,
    retry: Option<String>,
    audit: bool,
) -> Result<()> {
    let files = schedule(&run.root, &options.candidate)?;
    verify(&options.plan, &files, &options.plan_sha256)?;
    let os = match std::env::consts::OS {
        "macos" => "macos-latest",
        "linux" => "ubuntu-latest",
        _ => anyhow::bail!("unsupported worker host"),
    };
    let selected = jobs(&files, os, options.job.as_deref())?;
    ensure!(
        retry.as_ref().is_none_or(|s| !s.trim().is_empty()),
        "empty retry reason"
    );
    if !resume {
        fs::create_dir(&options.runs)?;
    }
    ensure!(
        options.runs.symlink_metadata()?.is_dir(),
        "invalid runs directory"
    );
    let root = options.runs.canonicalize()?;
    let lock = fs::File::open(&root)?;
    lock.try_lock()
        .context("another qualification worker owns this directory")?;
    let session = Session {
        run,
        root,
        source: receipt::Replay::local(receipt::source(run, &options.candidate.revision)?),
        pin: &options.plan_sha256,
        retry: retry.as_deref(),
        audit,
    };
    let planned = selected.len();
    let mut verified = BTreeMap::new();
    let mut rejected = BTreeMap::new();
    for job in selected {
        match session.job(&job) {
            Ok(record) => {
                verified.insert(job.name, record);
            }
            Err(error) => {
                rejected.insert(job.name, format!("{error:#}"));
                if !audit {
                    break;
                }
            }
        }
    }
    let report = json!({"scope":"selected local R1 jobs only","host":os,"revision":options.candidate.revision,
        "planned":planned, "job_filter":options.job, "complete":verified.len()==planned,
        "plan_sha256":options.plan_sha256,"verified":verified,"rejected":rejected});
    println!("{}", serde_json::to_string_pretty(&report)?);
    ensure!(rejected.is_empty(), "local R1 verification incomplete");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn selection_never_substitutes_a_different_host_or_profile() {
        let mut files = Files::new();
        files.insert(
            "matrix.json".into(),
            serde_json::to_vec(&json!({"include":[
                {"os":"ubuntu-latest","profile":"debug","list":"ubuntu-latest-1.txt"},
                {"os":"ubuntu-latest","profile":"release","list":"ubuntu-latest-1.txt"},
                {"os":"macos-latest","profile":"debug","list":"macos-latest-0.txt"}
            ]}))
            .unwrap(),
        );
        files.insert("ubuntu-latest-1.txt".into(), b"r1-b\nr1-c\n".to_vec());
        let os = "ubuntu-latest";
        let both = jobs(&files, os, None).unwrap();
        assert_eq!(both.len(), 2);
        assert!(!both[0].release);
        let release = jobs(&files, os, Some("ubuntu-latest-1-release")).unwrap();
        assert_eq!(release.len(), 1);
        assert!(release[0].release);
        assert_eq!(release[0].list, "r1-b\nr1-c\n");
        assert!(jobs(&files, os, Some("macos-latest-0-debug")).is_err());
        assert!(jobs(&files, "windows-latest", None).is_err());
    }

    #[test]
    fn incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected() {
        let scratch = Scratch::new(&std::env::temp_dir(), "attempts").unwrap();
        let dir = scratch.path().join("job");
        assert_eq!(attempts(&dir).unwrap(), 0);
        fs::create_dir_all(dir.join("1")).unwrap();
        fs::create_dir(dir.join("3")).unwrap();
        assert!(attempts(&dir).is_err());
        fs::create_dir(dir.join("2")).unwrap();
        assert_eq!(attempts(&dir).unwrap(), 3);
        let run = Run::new(scratch.path().to_owned());
        let session = Session {
            run: &run,
            root: scratch.path().to_owned(),
            source: receipt::Replay::local(json!({})),
            pin: "pin",
            retry: None,
            audit: true,
        };
        let job = Job {
            name: "job".into(),
            list: "r1-one\n",
            release: false,
        };
        assert!(
            session
                .job(&job)
                .unwrap_err()
                .to_string()
                .contains("attempt 3 rejected")
        );
        assert_eq!(attempts(&dir).unwrap(), 3);
        std::os::unix::fs::symlink(dir.join("1"), dir.join("4")).unwrap();
        assert!(attempts(&dir).is_err());
    }
}
