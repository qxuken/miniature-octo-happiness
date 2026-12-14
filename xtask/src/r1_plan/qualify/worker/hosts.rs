//! Independent replay. The archived runners are hashed and never executed.
use super::super::{MANIFEST, plan_for};
use super::{Candidate, Files, attempts, checked, digest, jobs, receipt, verify};
use crate::{
    assurance::{self, Campaign},
    support::{Run, qualification_inventory, sha},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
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
    /// Contains mac/ and linux/ with audited.json and receipts/, plus mac-runner and linux-runner.
    #[arg(long)]
    input: PathBuf,
    /// Independently recorded SHA-256 of mac/audited.json.
    #[arg(long)]
    mac_sha256: String,
    /// Independently recorded SHA-256 of linux/audited.json.
    #[arg(long)]
    linux_sha256: String,
    /// Fresh private output for source reconstruction and replay results.
    #[arg(long)]
    output: PathBuf,
}

fn compiler(text: &str, host: &str) -> Result<()> {
    let mut hosts = text.lines().filter_map(|s| s.strip_prefix("host: "));
    let triple = hosts.next().context("missing compiler host")?;
    let suffix = match host {
        "macos" => "-apple-darwin",
        "linux" => "-unknown-linux-gnu",
        _ => anyhow::bail!("unsupported host"),
    };
    ensure!(
        hosts.next().is_none()
            && triple.ends_with(suffix)
            && text.starts_with("rustc 1.100.0 ")
            && text.lines().any(|s| s == "release: 1.100.0"),
        "wrong compiler or host"
    );
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 8 * 1024 * 1024,
        "invalid receipt file"
    );
    Ok(fs::read(path)?)
}

pub struct ReplaySet<'a> {
    input: &'a Path,
    revision: &'a str,
    plan_sha256: &'a str,
    files: &'a Files,
    source: Value,
    registry: String,
}

impl<'a> ReplaySet<'a> {
    pub fn new(
        src: &Path,
        input: &'a Path,
        revision: &'a str,
        plan_sha256: &'a str,
        files: &'a Files,
    ) -> Result<Self> {
        let source = json!({"source":revision,"copied_source_sha256":qualification_inventory(src,&[])?,
        "source_hashes":assurance::snapshot(src)?});
        let registry = fs::read_to_string(src.join("xtask/tests/mutations.json"))?;
        let manifest: Value = serde_json::from_slice(&files[MANIFEST])?;
        ensure!(
            digest(registry.as_bytes()) == manifest["r1"]["registry_sha256"],
            "archived registry mismatch"
        );
        Ok(Self {
            input,
            revision,
            plan_sha256,
            files,
            source,
            registry,
        })
    }
    pub fn hosted_worker(&self, dir: &Path, os: &str, list: &str, release: bool) -> Result<Value> {
        let evidence: Value = serde_json::from_slice(&read(&dir.join("evidence.json"))?)?;
        let rustc = evidence["rustc"].as_str().context("missing compiler")?;
        compiler(rustc, os)?;
        let runner = evidence["runner_sha256"]
            .as_str()
            .context("missing runner")?;
        ensure!(
            runner.len() == 64
                && runner
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "invalid recorded runner hash"
        );
        let mut source = self.source.clone();
        source["rustc"] = json!(rustc);
        let input = receipt::Replay {
            source,
            registry: &self.registry,
            host: os,
            hosted: true,
        };
        receipt::replay(dir, &input, list, release)?;
        Ok(
            json!({"rustc":rustc,"recorded_runner_sha256":runner,"cases":list.lines().count(),
            "commands":evidence["commands"].as_array().context("commands")?.len()}),
        )
    }

    pub fn host(&self, name: &str, os: &str, label: &str, pin: &str) -> Result<Value> {
        let root = self.input.join(name);
        let store = root.join("receipts");
        ensure!(
            root.symlink_metadata()?.is_dir() && store.symlink_metadata()?.is_dir(),
            "invalid receipt root"
        );
        let report = read(&root.join("audited.json"))?;
        ensure!(digest(&report) == pin, "{name} audit pin mismatch");
        let runner = self.input.join(format!("{name}-runner"));
        ensure!(runner.symlink_metadata()?.is_file(), "invalid runner");
        let mut source = self.source.clone();
        source["runner_sha256"] = json!(sha(&runner)?);
        let selected = jobs(self.files, label, None)?;
        ensure!(
            fs::read_dir(&store)?.collect::<Result<Vec<_>, _>>()?.len() == selected.len(),
            "unexpected job count"
        );
        let mut verified = BTreeMap::new();
        let mut device = None;
        for job in &selected {
            let parent = store.join(&job.name);
            let number = attempts(&parent)?;
            ensure!(number > 0, "missing receipt for {}", job.name);
            let dir = parent.join(number.to_string());
            let record: Value = serde_json::from_slice(&read(&dir.join("attempt.json"))?)?;
            let dev = record["identity"]["device"]
                .as_u64()
                .context("missing device")?;
            ensure!(*device.get_or_insert(dev) == dev, "worker device changed");
            let identity = json!({"plan_sha256":self.plan_sha256,"job":job.name,
            "case_sha256":digest(job.list.as_bytes()),"number":number,"device":dev});
            if source["rustc"].is_null() {
                let worker = dir.join("worker");
                ensure!(
                    worker.symlink_metadata()?.is_dir(),
                    "invalid worker directory"
                );
                let text = String::from_utf8(read(&worker.join("rustc-version.stdout.log"))?)?;
                compiler(&text, os)?;
                source["rustc"] = json!(text.trim_end());
            }
            let input = receipt::Replay {
                source: source.clone(),
                host: os,
                registry: &self.registry,
                hosted: false,
            };
            let hash = checked(&dir, &identity, job, &input).with_context(|| job.name.clone())?;
            verified.insert(&job.name, json!({"attempt":number,"sha256":hash}));
        }
        let expected = json!({"scope":"selected local R1 jobs only","host":label,"revision":self.revision,
        "planned":selected.len(),"job_filter":null,"complete":true,"plan_sha256":self.plan_sha256,
        "verified":verified,"rejected":{}});
        let mut bytes = serde_json::to_vec_pretty(&expected)?;
        bytes.push(b'\n');
        ensure!(bytes == report, "{name} audit differs from replay");
        Ok(
            json!({"audit_sha256":pin,"verified":verified,"rustc":source["rustc"],"runner_sha256":source["runner_sha256"]}),
        )
    }
}

fn replay(c: &mut Campaign<'_>, opts: &Options, files: &Files) -> Result<()> {
    let src = super::super::extract(c, &opts.candidate)?;
    let revision = &opts.candidate.revision;
    let manifest: Value = serde_json::from_slice(&files[MANIFEST])?;
    let set = ReplaySet::new(&src, &opts.input, revision, &opts.plan_sha256, files)?;
    let mac = set.host("mac", "macos", "macos-latest", &opts.mac_sha256)?;
    let linux = set.host("linux", "linux", "ubuntu-latest", &opts.linux_sha256)?;
    let matrix: Value = serde_json::from_slice(&files["matrix.json"])?;
    let other: Vec<_> = matrix["include"]
        .as_array()
        .context("matrix")?
        .iter()
        .filter(|row| row["os"] != "macos-latest" && row["os"] != "ubuntu-latest")
        .collect();
    c.evidence["replay"] = json!({"revision":revision,"plan_sha256":opts.plan_sha256,"mac":mac,"linux":linux,
        "outside_scope":{"jobs":other,"windows_publication_required":manifest["r1"]["windows_publication"]["required"],"coverage_required":manifest["coverage"]["required"]}});
    Ok(())
}

pub fn verify_hosts(run: &Run, opts: Options) -> Result<()> {
    let files = plan_for(&run.root, &opts.candidate, true)?;
    verify(&opts.plan, &files, &opts.plan_sha256)?;
    let mut c = Campaign::new_private(
        run,
        &opts.output,
        "Archived Linux and macOS R1 receipts only",
    )?;
    let result = replay(&mut c, &opts, &files);
    let report = c.evidence["replay"].clone();
    c.finish(result)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiler_must_match_the_scheduled_platform_and_version() {
        let mac = "rustc 1.100.0 (build)\nhost: aarch64-apple-darwin\nrelease: 1.100.0";
        compiler(mac, "macos").unwrap();
        assert!(compiler(mac, "linux").is_err());
        let linux = mac.replace("aarch64-apple-darwin", "x86_64-unknown-linux-gnu");
        compiler(&linux, "linux").unwrap();
        assert!(compiler(&linux.replace("1.100.0", "1.99.0"), "linux").is_err());
        assert!(compiler(&format!("{linux}\nhost: aarch64-apple-darwin"), "linux").is_err());
    }
}
