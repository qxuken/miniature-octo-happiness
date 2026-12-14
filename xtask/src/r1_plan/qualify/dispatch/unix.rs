//! Hosted workers omit the local runner and attempt seal. Use the pinned
//! extracted inventory and GitHub job identity instead of fabricating either.
use super::super::{digest, extract, worker::hosts::ReplaySet};
use super::{
    Dispatch, MANIFEST,
    capture::{Scheduled, scheduled},
    load,
};
use crate::mutations::windows_receipt;
use crate::{
    assurance::Campaign,
    delivery,
    support::{Run, qualification_inventory},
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
    dispatch: super::Options,
    /// Directory containing pins.json and one extracted directory per supplied artifact.
    #[arg(long)]
    input: PathBuf,
    #[arg(long)]
    pins_sha256: String,
    #[arg(long)]
    output: PathBuf,
}

fn inventory_pin(hashes: &BTreeMap<String, String>) -> Result<String> {
    ensure!(!hashes.is_empty(), "empty hosted receipt");
    let mut lines = String::new();
    for (file, hash) in hashes {
        ensure!(
            file.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)),
            "unexpected receipt path"
        );
        lines.push_str(&format!("{hash}  {file}\n"));
    }
    Ok(digest(lines.as_bytes()))
}

fn inventory(dir: &Path, pin: &str) -> Result<BTreeMap<String, String>> {
    let hashes = qualification_inventory(dir, &[])?;
    ensure!(
        inventory_pin(&hashes)? == pin,
        "artifact inventory mismatch"
    );
    Ok(hashes)
}

const MAX_PIN_BYTES: u64 = 1024 * 1024;

fn read_pins(reader: impl std::io::Read, pin: &str) -> Result<BTreeMap<String, String>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    reader.take(MAX_PIN_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_PIN_BYTES,
        "pins file grew beyond limit"
    );
    ensure!(digest(&bytes) == pin, "hosted pins mismatch");
    Ok(serde_json::from_value(delivery::json(&bytes)?)?)
}

fn inputs(dir: &Path, pin: &str) -> Result<BTreeMap<String, String>> {
    ensure!(dir.symlink_metadata()?.is_dir(), "invalid hosted inputs");
    let file = dir.join("pins.json");
    let meta = file.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_PIN_BYTES,
        "invalid pins file"
    );
    let pins = read_pins(fs::File::open(file)?, pin)?;
    check_entries(fs::read_dir(dir)?, &pins)?;
    Ok(pins)
}

fn check_entries(
    entries: impl IntoIterator<Item = std::io::Result<fs::DirEntry>>,
    pins: &BTreeMap<String, String>,
) -> Result<()> {
    for entry in entries {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid artifact name"))?;
        ensure!(
            name == "pins.json" || (entry.file_type()?.is_dir() && pins.contains_key(&name)),
            "unexpected artifact {name}"
        );
    }
    Ok(())
}

fn replay(
    c: &mut Campaign<'_>,
    opts: &Options,
    dispatch: Dispatch,
    include_windows: bool,
    scope: &str,
) -> Result<()> {
    let d = &opts.dispatch;
    let src = extract(c, &d.candidate)?;
    let report = collect(&src, opts, dispatch, include_windows, scope, None)?;
    c.evidence["replay"] = report;
    ensure!(
        c.evidence["replay"]["complete"] == true,
        "incomplete hosted campaign"
    );
    Ok(())
}

fn collect(
    src: &Path,
    opts: &Options,
    dispatch: Dispatch,
    include_windows: bool,
    scope: &str,
    label: Option<&str>,
) -> Result<Value> {
    let d = &opts.dispatch;
    let mut pins = inputs(&opts.input, &opts.pins_sha256)?;
    let workers = ReplaySet::new(
        src,
        &opts.input,
        &d.candidate.revision,
        &d.plan_sha256,
        &dispatch.files,
    )?;
    let mut verified = BTreeMap::new();
    let mut rejected = BTreeMap::new();
    let mut missing = Vec::new();
    let manifest: Value = serde_json::from_slice(&dispatch.files[MANIFEST])?;
    let mut tools = None;
    for Scheduled {
        artifact: (name, id, _),
        row,
    } in scheduled(&dispatch, include_windows)?
    {
        if let Some(host) = label
            && row.as_ref().context("missing Unix row")?["os"] != host
        {
            continue;
        }
        let Some(pin) = pins.remove(&name) else {
            missing.push(name);
            continue;
        };
        let result = (|| -> Result<Value> {
            ensure!(dispatch.passed.contains(&id), "job did not pass");
            let dir = opts.input.join(&name);
            let files = inventory(&dir, &pin)?;
            let evidence = |path: &str| {
                files
                    .get(path)
                    .context("missing Windows evidence")
                    .map(String::as_str)
            };
            let report = if let Some(row) = row {
                let list = &dispatch.files[row["list"].as_str().context("list")?];
                let profile = row["profile"].as_str().context("profile")?;
                if row["os"] == "windows-latest" {
                    windows_receipt::coordinator(
                        src,
                        &manifest,
                        list,
                        &dir,
                        evidence("mutations/evidence.json")?,
                        profile,
                        &mut tools,
                    )?
                } else {
                    let os = match row["os"].as_str() {
                        Some("ubuntu-latest") => "linux",
                        Some("macos-latest") => "macos",
                        _ => anyhow::bail!("unsupported worker"),
                    };
                    ensure!(
                        fs::read(dir.join("selected.txt"))? == *list,
                        "wrong selected cases"
                    );
                    let report = workers.hosted_worker(
                        &dir.join("mutations"),
                        os,
                        std::str::from_utf8(list)?,
                        profile == "release",
                    )?;
                    let commands = report["commands"].as_u64().context("commands")?;
                    ensure!(
                        files.len() as u64 == 2 + 3 * commands,
                        "unexpected worker files"
                    );
                    report
                }
            } else {
                windows_receipt::publication(src, &manifest, &dir, evidence("evidence.json")?)?
            };
            Ok(json!({"job_id":id,"files_sha256":pin,"worker":report}))
        })();
        match result {
            Ok(report) => {
                verified.insert(name, report);
            }
            Err(e) => {
                rejected.insert(name, format!("{e:#}"));
            }
        }
    }
    ensure!(pins.is_empty(), "unscheduled hosted receipts");
    let complete = complete(verified.len(), missing.len(), rejected.len());
    let mut report = json!({"scope":scope,"revision":d.candidate.revision,
        "run_id":d.run_id,"attempt":d.attempt,"jobs_sha256":d.jobs_sha256,"plan_sha256":d.plan_sha256,
        "pins_sha256":opts.pins_sha256,"verified":verified,"missing":missing,"rejected":rejected,"complete":complete});
    d.bind_retries(&mut report);
    Ok(report)
}

fn complete(verified: usize, missing: usize, rejected: usize) -> bool {
    verified > 0 && missing == 0 && rejected == 0
}

/// Capture after checking ZIP hashes. Only replay can certify the receipt contents.
pub fn pin_downloads(dir: &Path, bytes: &[u8], pin: &str) -> Result<String> {
    ensure!(digest(bytes) == pin, "download plan pin mismatch");
    let plan = delivery::json(bytes)?;
    let jobs = plan["jobs"].as_object().context("missing download jobs")?;
    let expected = jobs
        .values()
        .filter(|job| job["state"] == "download")
        .count();
    ensure!(expected > 0, "no downloadable receipts");
    ensure!(dir.symlink_metadata()?.is_dir(), "invalid hosted inputs");
    let mut pins = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid artifact name"))?;
        ensure!(
            entry.file_type()?.is_dir()
                && jobs
                    .get(&name)
                    .is_some_and(|job| job["state"] == "download"),
            "unexpected artifact {name}"
        );
        let hashes = qualification_inventory(&entry.path(), &[])?;
        pins.insert(name, inventory_pin(&hashes)?);
    }
    ensure!(pins.len() == expected, "missing downloaded receipts");
    let bytes = serde_json::to_vec_pretty(&pins)?;
    ensure!(bytes.len() <= 1024 * 1024, "oversized pins file");
    publish_pins(dir, |path| fs::write(path, &bytes))?;
    Ok(digest(&bytes))
}

// Linking a finished file creates the final name only if it is still free.
// A short write must leave no partial pins for the next capture to consume.
fn publish_pins(dir: &Path, write: impl FnOnce(&Path) -> std::io::Result<()>) -> Result<()> {
    let mut scratch = crate::support::Scratch::new(dir, "hosted-pins")?;
    let staged = scratch.path().join("pins.json");
    write(&staged)?;
    fs::hard_link(&staged, dir.join("pins.json"))?;
    scratch.close()
}

pub fn run(run: &Run, opts: Options, include_windows: bool) -> Result<()> {
    let dispatch = load(run, &opts.dispatch)?;
    let scope = if include_windows {
        "Hosted R1 jobs only"
    } else {
        "Hosted Unix R1 jobs only"
    };
    let mut c = Campaign::new_private(run, &opts.output, scope)?;
    let result = replay(&mut c, &opts, dispatch, include_windows, scope);
    let report = c.evidence["replay"].clone();
    let finished = c.finish(result);
    if !report.is_null() {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    finished
}

mod stage;
pub use stage::stage;

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Hosted {
    base: Option<String>,
    run_id: u64,
    attempt: u64,
    plan_sha256: String,
    jobs_sha256: String,
    retries_sha256: Option<String>,
    pins_sha256: String,
}

// An affected plan can cover an entire host even when the other host is reduced.
fn host_schedule(files: &super::Files, label: &str) -> Result<Vec<(Value, String)>> {
    let matrix: Value = serde_json::from_slice(&files["matrix.json"])?;
    matrix["include"]
        .as_array()
        .context("matrix")?
        .iter()
        .filter(|row| row["os"] == label)
        .map(|row| {
            let list = row["list"].as_str().context("list")?;
            Ok((
                row.clone(),
                digest(files.get(list).context("missing case list")?),
            ))
        })
        .collect()
}

pub(in crate::r1_plan::qualify) fn bundle(
    run: &Run,
    src: &Path,
    revision: &str,
    files: &super::Files,
    label: &str,
    root: &Path,
    pin: &str,
) -> Result<Value> {
    ensure!(
        root.symlink_metadata()?.is_dir(),
        "invalid hosted directory"
    );
    let (value, hash) = delivery::read_json_hashed(&root.join("hosted.json"))?;
    ensure!(hash == pin, "hosted descriptor pin mismatch");
    let h: Hosted = serde_json::from_value(value)?;
    let opts = Options {
        dispatch: super::Options {
            candidate: super::Candidate {
                revision: revision.into(),
                base: h.base,
            },
            plan: root.join("plan"),
            hosted_plan: root.join("hosted-plan"),
            plan_sha256: h.plan_sha256,
            jobs: root.join("jobs.json"),
            jobs_sha256: h.jobs_sha256,
            run_id: h.run_id,
            attempt: h.attempt,
            retries: h.retries_sha256.as_ref().map(|_| root.join("retries.json")),
            retries_sha256: h.retries_sha256,
        },
        input: root.join("receipts"),
        pins_sha256: h.pins_sha256,
        output: root.to_owned(),
    };
    let dispatch = load(run, &opts.dispatch)?;
    ensure!(
        host_schedule(files, label)? == host_schedule(&dispatch.files, label)?,
        "hosted schedule differs for {label}"
    );
    collect(src, &opts, dispatch, false, label, Some(label))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn host_schedule_binds_profiles_shards_and_case_bytes_independently() {
        let linux = json!({"os":"ubuntu-latest","profile":"debug","list":"l","shard":0});
        let mac = json!({"os":"macos-latest","profile":"release","list":"m","shard":0});
        let plan = |rows: Value| {
            super::super::Files::from([
                (
                    "matrix.json".into(),
                    json!({"include":rows}).to_string().into_bytes(),
                ),
                ("l".into(), b"a\nb\n".to_vec()),
                ("m".into(), b"c\n".to_vec()),
            ])
        };
        let full = plan(json!([linux, mac]));
        let mut part = plan(json!([linux]));
        let schedule = |files: &super::super::Files| host_schedule(files, "ubuntu-latest").unwrap();
        assert_eq!(schedule(&full), schedule(&part));
        assert_ne!(
            host_schedule(&full, "macos-latest").unwrap(),
            host_schedule(&part, "macos-latest").unwrap()
        );
        for (key, value) in [("profile", json!("release")), ("shard", json!(1))] {
            let mut changed = linux.clone();
            changed[key] = value;
            assert_ne!(schedule(&full), schedule(&plan(json!([changed]))));
        }
        part.insert("l".into(), b"b\na\n".to_vec());
        assert_ne!(schedule(&full), schedule(&part));
        part.remove("l");
        assert!(host_schedule(&part, "ubuntu-latest").is_err());
    }

    #[test]
    fn partial_write_and_late_collision_never_publish_partial_or_replace_existing_pins() {
        let scratch = Scratch::new(&std::env::temp_dir(), "pin-write").unwrap();
        let root = scratch.path();
        let file = root.join("pins.json");
        let failed = publish_pins(root, |staged| {
            fs::write(staged, b"{")?;
            assert!(!file.exists());
            Err(std::io::Error::from_raw_os_error(libc::ENOSPC))
        })
        .unwrap_err();
        assert_eq!(
            failed
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error(),
            Some(libc::ENOSPC)
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        publish_pins(root, |staged| fs::write(staged, b"complete")).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"complete");
        fs::remove_file(&file).unwrap();
        let collision = publish_pins(root, |staged| {
            fs::write(staged, b"late")?;
            fs::write(&file, b"first")
        })
        .unwrap_err();
        assert_eq!(
            collision.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&file).unwrap(), b"first");
        let bad_parent =
            publish_pins(&file, |_| panic!("staging under a regular file")).unwrap_err();
        assert!(bad_parent.downcast_ref::<std::io::Error>().is_some());
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[test]
    fn capture_preserves_plan_and_inventory_errors_before_publication() {
        let scratch = Scratch::new(&std::env::temp_dir(), "pin-errors").unwrap();
        let root = scratch.path();
        let reject = |bytes: &[u8], message: &str| {
            let error = pin_downloads(root, bytes, &digest(bytes)).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
            assert!(!root.join("pins.json").exists());
        };
        reject(b"{", "EOF");
        reject(br#"{"jobs":[]}"#, "missing download jobs");
        reject(br#"{"jobs":{}}"#, "no downloadable receipts");
        let plan = br#"{"jobs":{"a":{"state":"download"}}}"#;
        // APFS rejects this name at creation. Linux can deliver it via read_dir.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            let invalid = root.join(std::ffi::OsStr::from_bytes(b"\xff"));
            fs::create_dir(&invalid).unwrap();
            reject(plan, "invalid artifact name");
            fs::remove_dir(invalid).unwrap();
        }
        let artifact = root.join("a");
        fs::create_dir(&artifact).unwrap();
        reject(plan, "empty hosted receipt");
        fs::write(artifact.join("bad name"), b"data").unwrap();
        reject(plan, "unexpected receipt path");
        fs::remove_file(artifact.join("bad name")).unwrap();
        std::os::unix::fs::symlink(root, artifact.join("link")).unwrap();
        reject(plan, "trace input alias");
    }

    #[test]
    fn capture_requires_all_and_only_downloads_and_never_replaces_pins() {
        let scratch = Scratch::new(&std::env::temp_dir(), "hosted-pin").unwrap();
        let root = scratch.path();
        let plan = br#"{"jobs":{"a":{"state":"download"},"b":{"state":"download"},"c":{"state":"pending"}}}"#;
        let capture = || pin_downloads(root, plan, &digest(plan));
        let file = root.join("pins.json");
        let write = |name: &str| {
            fs::create_dir(root.join(name)).unwrap();
            fs::write(root.join(name).join("log"), name).unwrap();
        };
        write("b");
        assert!(capture().is_err());
        write("a");
        write("c");
        assert!(capture().is_err());
        fs::remove_dir_all(root.join("c")).unwrap();
        assert!(pin_downloads(root, plan, &digest(b"other")).is_err());
        assert!(!file.exists());
        let pin = capture().unwrap();
        let pins = inputs(root, &pin).unwrap();
        assert_eq!(pins.len(), 2);
        for name in ["a", "b"] {
            assert_eq!(
                pins[name],
                digest(format!("{}  log\n", digest(name.as_bytes())).as_bytes())
            );
        }
        fs::write(root.join("a/log"), "changed").unwrap();
        assert!(capture().is_err());
        assert_eq!(inputs(root, &pin).unwrap(), pins);
        assert!(inventory(&root.join("a"), &pins["a"]).is_err());
    }

    #[test]
    fn completion_requires_a_verified_worker_and_no_missing_or_rejected_jobs() {
        assert!(complete(1, 0, 0));
        assert!(!complete(0, 0, 0));
        assert!(!complete(1, 1, 0));
        assert!(!complete(1, 0, 1));
    }

    #[test]
    fn pin_binds_every_file_name_and_byte_in_sorted_order() {
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-unix").unwrap();
        let dir = tmp.path();
        let list = dir.join("selected.txt");
        fs::write(&list, b"test\n").unwrap();
        fs::create_dir(dir.join("mutations")).unwrap();
        let log = dir.join("mutations/a.stdout.log");
        fs::write(&log, b"abcd").unwrap();
        let checksum = digest(
            format!(
                "{}  mutations/a.stdout.log\n{}  selected.txt\n",
                digest(b"abcd"),
                digest(b"test\n")
            )
            .as_bytes(),
        );
        assert_eq!(inventory(dir, &checksum).unwrap().len(), 2);
        fs::write(&log, b"dcba").unwrap();
        assert!(inventory(dir, &checksum).is_err());
        fs::write(&log, b"abcd").unwrap();
        let renamed = dir.join("mutations/b.stdout.log");
        fs::rename(&log, &renamed).unwrap();
        assert!(inventory(dir, &checksum).is_err());
        std::os::unix::fs::symlink(&renamed, &log).unwrap();
        assert!(
            inventory(dir, &checksum)
                .unwrap_err()
                .to_string()
                .contains("trace input alias")
        );
        fs::remove_file(log).unwrap();
        fs::rename(renamed, dir.join("mutations/a.stdout.log")).unwrap();
        fs::write(dir.join("extra"), []).unwrap();
        assert!(inventory(dir, &checksum).is_err());
    }

    #[test]
    fn pin_reader_bounds_growth_and_preserves_read_errors() {
        use std::io::{self, Read};
        let mut bytes = br#"{"a":"pin"}"#.to_vec();
        bytes.resize(MAX_PIN_BYTES as usize, b' ');
        let pin = digest(&bytes);
        assert_eq!(read_pins(&bytes[..], &pin).unwrap()["a"], "pin");
        let mut growing = (&bytes[..])
            .chain(io::repeat(b' '))
            .take(MAX_PIN_BYTES + 128);
        let error = read_pins(&mut growing, &pin).unwrap_err();
        assert_eq!(error.to_string(), "pins file grew beyond limit");
        assert_eq!(growing.limit(), 127);

        struct Fault;
        impl Read for Fault {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::from_raw_os_error(libc::EIO))
            }
        }
        let valid = b"{}";
        let error = read_pins(valid.as_slice().chain(Fault), &digest(valid)).unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().raw_os_error(),
            Some(libc::EIO)
        );
    }

    #[test]
    fn pin_index_preserves_metadata_decode_and_directory_failures() {
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-errors").unwrap();
        let root = tmp.path();
        let file = root.join("pins.json");
        let error = inputs(root, "").unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
        fs::File::create(&file)
            .unwrap()
            .set_len(MAX_PIN_BYTES + 1)
            .unwrap();
        assert_eq!(
            inputs(root, "").unwrap_err().to_string(),
            "invalid pins file"
        );
        for bytes in [b"{".as_slice(), br#"{"a":1}"#] {
            fs::write(&file, bytes).unwrap();
            assert!(
                inputs(root, &digest(bytes))
                    .unwrap_err()
                    .is::<serde_json::Error>()
            );
        }
        let pins = br#"{"a":"pin"}"#;
        fs::write(&file, pins).unwrap();
        fs::write(root.join("a"), []).unwrap();
        assert_eq!(
            inputs(root, &digest(pins)).unwrap_err().to_string(),
            "unexpected artifact a"
        );
        fs::remove_file(root.join("a")).unwrap();
        let entries = fs::read_dir(root)
            .unwrap()
            .chain([Err(std::io::Error::from_raw_os_error(libc::EIO))]);
        let error = check_entries(entries, &BTreeMap::new()).unwrap_err();
        assert_eq!(
            error
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error(),
            Some(libc::EIO)
        );
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            fs::create_dir(root.join(std::ffi::OsStr::from_bytes(b"\xff"))).unwrap();
            assert_eq!(
                inputs(root, &digest(pins)).unwrap_err().to_string(),
                "invalid artifact name"
            );
        }
    }

    #[test]
    fn input_index_rejects_unpinned_directories_duplicate_keys_and_changed_pins() {
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-index").unwrap();
        let root = tmp.path();
        let path = root.join("pins.json");
        let bytes = br#"{"a":"pin"}"#;
        fs::write(&path, bytes).unwrap();
        fs::create_dir(root.join("a")).unwrap();
        assert_eq!(inputs(root, &digest(bytes)).unwrap()["a"], "pin");
        assert!(inputs(root, &digest(b"")).is_err());
        let extra = root.join("other");
        fs::create_dir(&extra).unwrap();
        assert!(inputs(root, &digest(bytes)).is_err());
        fs::remove_dir(extra).unwrap();
        let bad = br#"{"a":"first","a":"pin"}"#;
        fs::write(&path, bad).unwrap();
        assert!(inputs(root, &digest(bad)).is_err());
    }
}
