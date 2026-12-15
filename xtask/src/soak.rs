//! Bounded native lifecycle workload backed by an independent round oracle.
use crate::{
    artifact_trace::inventory,
    assurance::{self, Campaign},
    delivery,
    resource_oracle::latency_samples,
    serialization_scale,
    supervise::{self, Report, Request},
    support::{Run, cmd, path, sha},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::{CString, OsString},
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

const CAP: u64 = 16 * 1024 * 1024;
const IMAGE_CAP: u64 = 32 * 1024 * 1024;
const MAX_ROUNDS: u64 = 100_000;
const MAX_ROW: u64 = 4096;
const HARNESS: &str = "tools/soak";
const BINARY: &str = "build/release/weekend-native-soak";
const LOG_LIMIT: u64 = 64 * 1024 * 1024;
const GRACE: u64 = 120;
const ARTIFACT_EXCLUSIONS: &[&str] = &["evidence.json", "source", "build"];
const TIMING_FIELDS: [&str; 6] = [
    "round",
    "concurrent",
    "compact",
    "reopen",
    "backup",
    "restore",
];

#[derive(Args)]
pub struct Options {
    #[arg(long, default_value = "HEAD")]
    revision: String,
    #[arg(long)]
    output: PathBuf,
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u64).range(1..=86400))]
    seconds: u64,
    #[arg(long, default_value_t = MAX_ROUNDS, value_parser = clap::value_parser!(u64).range(1..=100000))]
    rounds: u64,
    /// Rotate each writer through this many pairs (four records per slot).
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u64).range(1..=256))]
    pairs_per_writer: u64,
    /// Store a map with two references to a shared 128-byte counter payload.
    #[arg(long)]
    nested: bool,
}

fn integer(row: &Value, name: &str) -> Result<u64> {
    row[name]
        .as_u64()
        .with_context(|| format!("invalid soak record {name}"))
}

// Earlier four-key receipts have neither the optional driver argument nor
// record counts. Never interpret an invalid explicit count as that profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Workload {
    pairs: u64,
    nested: bool,
    refusal_bytes: u64,
}
// Historical nested receipts used a staged 8 MiB refusal. Bind that exception
// to the driver in the verified source inventory.
const STAGED_DRIVER: &str = "429126671ca10d6b8e05a6a69c6f4787ba331e559381c1922ce870b2be4eaf24";
const REFUSAL_BYTES: u64 = 4224 * 1024;
fn workload(evidence: &Value) -> Result<Option<Workload>> {
    let nested = match evidence.get("nested") {
        None => false,
        Some(v) => v.as_bool().context("invalid soak nested setting")?,
    };
    ensure!(
        !nested || evidence.get("pairs_per_writer").is_some(),
        "nested soak requires pair count"
    );
    evidence
        .get("pairs_per_writer")
        .map(|n| {
            n.as_u64()
                .filter(|v| (1..=256).contains(v))
                .map(|pairs| Workload {
                    pairs,
                    nested,
                    refusal_bytes: if evidence["engine_source_sha256"]["tools/soak/src/main.rs"]
                        == STAGED_DRIVER
                    {
                        8 * 1024 * 1024
                    } else {
                        REFUSAL_BYTES
                    },
                })
                .context("invalid soak pair count")
        })
        .transpose()
}

fn summary(
    mut reader: impl BufRead,
    round_limit: u64,
    profile: Option<Workload>,
) -> Result<(Value, Value)> {
    let expected_records = profile.map(|p| json!(4 * p.pairs));
    let payload = profile.filter(|p| p.nested).map(|_| json!(128));
    let (mut rounds, mut reads, mut elapsed) = (0_u64, 0, 0);
    let mut cumulative_ns = 0_u128;
    let mut timing_samples: [Vec<u64>; TIMING_FIELDS.len()] = Default::default();
    let mut line = Vec::new();
    loop {
        line.clear();
        let size = (&mut reader)
            .take(MAX_ROW + 1)
            .read_until(b'\n', &mut line)?;
        ensure!(size > 0, "missing soak completion");
        ensure!(size as u64 <= MAX_ROW, "oversized soak record");
        let row = delivery::json(&line)?;
        ensure!(
            row.get("records") == expected_records.as_ref(),
            "soak record count differs from workload"
        );
        ensure!(
            row.get("nested_bytes") == payload.as_ref(),
            "soak payload differs from workload"
        );
        let refusal = profile
            .filter(|p| p.nested && p.pairs == 256 && rounds == 8 && row["complete"] != true)
            .map(|p| json!(p.refusal_bytes));
        ensure!(
            row.get("refused_compaction_bytes") == refusal.as_ref(),
            "soak compaction refusal differs from workload"
        );
        if row["complete"] == true {
            ensure!(
                rounds > 0 && integer(&row, "rounds")? == rounds,
                "invalid completion count"
            );
            ensure!(
                integer(&row, "reads")? == reads && integer(&row, "elapsed_ms")? >= elapsed,
                "completion differs from observed rounds"
            );
            ensure!(
                reader.fill_buf()?.is_empty(),
                "extra data after soak completion"
            );
            let timings = TIMING_FIELDS
                .into_iter()
                .zip(timing_samples.map(latency_samples))
                .collect::<BTreeMap<_, _>>();
            return Ok((row, json!(timings)));
        }
        rounds += 1;
        ensure!(
            rounds <= round_limit && row["complete"].is_null() && integer(&row, "round")? == rounds,
            "nonconsecutive round records or exceeded round limit"
        );
        ensure!(
            integer(&row, "revision")? == 2 + 65 * rounds + rounds.saturating_sub(8),
            "unexpected round revision"
        );
        ensure!(
            integer(&row, "retained")? == rounds.min(8),
            "unexpected retained count"
        );
        let (new_reads, new_elapsed) = (integer(&row, "reads")?, integer(&row, "elapsed_ms")?);
        ensure!(
            new_reads > reads && new_elapsed >= elapsed,
            "nonmonotonic progress"
        );
        (reads, elapsed) = (new_reads, new_elapsed);
        let timing = &row["timing_ns"];
        let round_ns = integer(timing, "round")?;
        cumulative_ns += u128::from(round_ns);
        timing_samples[0].push(round_ns);
        let mut phase_ns = 0_u128;
        for (samples, field) in timing_samples.iter_mut().zip(TIMING_FIELDS).skip(1) {
            let measured = integer(timing, field)?;
            samples.push(measured);
            phase_ns += u128::from(measured);
        }
        ensure!(
            round_ns > 0
                && phase_ns <= u128::from(round_ns)
                && cumulative_ns < (u128::from(elapsed) + 1) * 1_000_000,
            "inconsistent soak stage timings"
        );
        let (live, peak) = (integer(&row, "live_bytes")?, integer(&row, "peak_bytes")?);
        ensure!(
            live > 0 && live <= peak && peak <= CAP,
            "core accounting outside declared bound"
        );
        let (before, after) = (
            integer(&row, "append_bytes")?,
            integer(&row, "compacted_bytes")?,
        );
        ensure!(
            after > 0 && after <= before && before < IMAGE_CAP,
            "invalid maintenance file lengths"
        );
    }
}

fn observe(
    c: &mut Campaign<'_>,
    request: &Request,
    round_limit: u64,
    seconds: u64,
    execute: impl FnOnce(&Request) -> Result<Report>,
) -> Result<()> {
    ensure!(!c.cancelled(), "campaign cancelled before soak");
    c.evidence["command"] = json!(request.argv);
    c.evidence["timeout_seconds"] = json!(request.timeout_seconds);
    c.evidence["maximum_bytes"] = json!(request.maximum_bytes);
    c.save()?;
    let result = execute(request)?;
    c.evidence["supervision"] = serde_json::to_value(&result)?;
    c.evidence["elapsed_seconds"] = json!(result.elapsed_seconds);
    c.evidence["sampled_peak_rss_kib"] = json!(result.sampled_peak_rss_kib);
    c.evidence["rss_sample_count"] = json!(result.rss_sample_count);
    c.save()?;
    let hash = |file: &Path| -> Result<(String, String)> {
        Ok((
            file.file_name()
                .context("soak log name")?
                .to_string_lossy()
                .into_owned(),
            sha(file)?,
        ))
    };
    c.evidence["logs_sha256"] = json!(BTreeMap::from([
        hash(&request.stdout)?,
        hash(&request.stderr)?
    ]));
    ensure!(
        result.success(),
        "soak child or process cleanup failed: {:?} / {:?}",
        result.failure,
        result.cleanup_failure
    );
    let (last, timings) = summary(
        BufReader::new(File::open(&request.stdout)?),
        round_limit,
        workload(&c.evidence)?,
    )?;
    verify_duration(&last, round_limit, seconds, result.elapsed_seconds)?;
    c.evidence["last_record"] = last;
    c.evidence["round_timing_ns"] = timings;
    Ok(())
}

fn verify_duration(
    last: &Value,
    round_limit: u64,
    seconds: u64,
    observed_seconds: f64,
) -> Result<()> {
    let elapsed = integer(last, "elapsed_ms")?;
    ensure!(
        elapsed as f64 / 1000. <= observed_seconds,
        "soak child clock exceeds observed process duration"
    );
    if integer(last, "rounds")? < round_limit {
        ensure!(
            elapsed >= seconds * 1000 && observed_seconds >= seconds as f64,
            "soak ended before reaching its round or duration limit"
        );
    }
    Ok(())
}

fn build_command(output: &Path) -> Vec<OsString> {
    let mut build = cmd([
        "cargo",
        "build",
        "--offline",
        "--locked",
        "--release",
        "--manifest-path",
    ]);
    build.extend([
        path(output.join("source").join(HARNESS).join("Cargo.toml")),
        "--target-dir".into(),
        path(output.join("build")),
    ]);
    build
}

fn driver_command(
    output: &Path,
    seconds: u64,
    rounds: u64,
    profile: Option<Workload>,
) -> Vec<OsString> {
    let mut args = vec![
        path(output.join(BINARY)),
        path(output.join("data")),
        seconds.to_string().into(),
        rounds.to_string().into(),
    ];
    if let Some(p) = profile {
        args.push(p.pairs.to_string().into());
        if p.nested {
            args.push("--nested".into());
        }
    }
    args
}

fn verify_invocation(evidence: &Value, seconds: u64, rounds: u64) -> Result<()> {
    let mut builds = evidence["commands"]
        .as_array()
        .context("soak build commands")?
        .iter()
        .filter(|row| row["name"] == "build");
    let build = builds.next().context("missing soak build")?;
    // The archive may have moved. Reconstruct paths from the recorded build,
    // without opening anything at its original location.
    let source = Path::new(build["cwd"].as_str().context("soak build directory")?);
    let output = source.parent().context("soak build root")?;
    let matches = |argv: &Value, args: Vec<OsString>| {
        argv.as_array().is_some_and(|v| {
            v.iter()
                .map(Value::as_str)
                .eq(args.iter().map(|s| s.to_str()))
        })
    };
    ensure!(
        builds.next().is_none()
            && build["passed"] == true
            && build["exit_code"] == 0
            && output.is_absolute()
            && source == output.join("source")
            && matches(&build["argv"], build_command(output)),
        "soak build differs from expected release command"
    );
    ensure!(
        matches(
            &evidence["command"],
            driver_command(output, seconds, rounds, workload(evidence)?)
        ) && evidence["timeout_seconds"].as_f64() == Some((seconds + GRACE) as f64)
            && evidence["maximum_bytes"] == LOG_LIMIT,
        "soak invocation differs from declared limits or build"
    );
    Ok(())
}

fn verify_evidence(root: &Path) -> Result<Value> {
    Ok(replay(root, None)?.0)
}

pub(crate) fn replay(root: &Path, pin: Option<&str>) -> Result<(Value, Value)> {
    let evidence_path = root.join("evidence.json");
    let meta = fs::symlink_metadata(&evidence_path)?;
    ensure!(
        meta.is_file() && meta.len() <= 16 * 1024 * 1024,
        "regular soak evidence within size budget required"
    );
    let bytes = fs::read(evidence_path)?;
    if let Some(expected) = pin {
        use sha2::{Digest, Sha256};
        ensure!(
            format!("{:x}", Sha256::digest(&bytes)) == expected,
            "soak evidence pin mismatch"
        );
    }
    let evidence = delivery::json(&bytes)?;
    ensure!(
        evidence["passed"] == true
            && evidence["verified"] == true
            && evidence["cancelled"] == false,
        "soak did not finish with verified evidence"
    );
    let seconds = integer(&evidence, "seconds")?;
    let limit = integer(&evidence, "round_limit")?;
    verify_bounds(seconds, limit)?;
    verify_invocation(&evidence, seconds, limit)?;
    let report: Report = serde_json::from_value(evidence["supervision"].clone())?;
    let (process, hash) = delivery::read_json_hashed(&root.join("observe.process.json"))?;
    ensure!(
        process == evidence["supervision"]
            && evidence["artifacts"]["observe.process.json"] == hash
            && report.pid.is_some_and(|pid| pid > 0)
            && report.stdout_bytes <= LOG_LIMIT
            && report.stderr_bytes <= LOG_LIMIT,
        "soak process receipt differs from controller or limits"
    );
    ensure!(
        report.success() && !report.timed_out && !report.cancelled && !report.stopped,
        "soak child or process cleanup failed"
    );
    ensure!(
        evidence["elapsed_seconds"].as_f64() == Some(report.elapsed_seconds)
            && evidence["rss_sample_count"].as_u64() == Some(report.rss_sample_count)
            && evidence["sampled_peak_rss_kib"].as_u64() == Some(report.sampled_peak_rss_kib),
        "soak process summary differs from supervision receipt"
    );
    let artifacts = inventory(root, ARTIFACT_EXCLUSIONS)?;
    ensure!(
        json!(artifacts) == evidence["artifacts"],
        "soak artifacts differ from manifest"
    );
    ensure!(
        artifacts.get("source.tar").map(String::as_str) == evidence["archive_sha256"].as_str()
            && artifacts.contains_key("source.tar"),
        "soak source archive differs from manifest"
    );
    ensure!(
        json!(inventory(&root.join("source"), &[])?) == evidence["engine_source_sha256"],
        "soak source differs from manifest"
    );
    for directory in ["build", "build/release"] {
        ensure!(
            fs::symlink_metadata(root.join(directory))?.is_dir(),
            "soak executable directory must be regular"
        );
    }
    let binary = root.join(BINARY);
    let meta = fs::symlink_metadata(&binary)?;
    ensure!(
        meta.is_file() && meta.len() <= 64 * 1024 * 1024,
        "regular soak executable within size budget required"
    );
    ensure!(
        evidence["binary_sha256"].as_str() == Some(sha(&binary)?.as_str()),
        "soak executable differs from manifest"
    );
    for (log, bytes) in [
        ("rounds.jsonl", report.stdout_bytes),
        ("stderr.log", report.stderr_bytes),
    ] {
        ensure!(
            artifacts.contains_key(log)
                && evidence["logs_sha256"][log].as_str() == artifacts.get(log).map(String::as_str)
                && fs::metadata(root.join(log))?.len() == bytes,
            "soak log differs from receipt: {log}"
        );
    }
    let (last, timings) = summary(
        BufReader::new(File::open(root.join("rounds.jsonl"))?),
        limit,
        workload(&evidence)?,
    )?;
    verify_duration(&last, limit, seconds, report.elapsed_seconds)?;
    ensure!(
        last == evidence["last_record"] && timings == evidence["round_timing_ns"],
        "soak summaries differ from round records"
    );
    Ok((
        json!({
            "verified":true,
            "engine_revision":evidence["engine_revision"],
            "last_record":last,
            "round_timing_ns":timings,
        }),
        evidence,
    ))
}

pub fn verify(root: &Path) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&verify_evidence(root)?)?);
    Ok(())
}

fn verify_bounds(seconds: u64, rounds: u64) -> Result<()> {
    ensure!(
        (1..=86_400).contains(&seconds) && (1..=MAX_ROUNDS).contains(&rounds),
        "invalid soak bounds"
    );
    Ok(())
}

fn block_size(output: &Path) -> Result<u128> {
    let pathname = CString::new(output.as_os_str().as_bytes())?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // Pass a valid C path and writable struct. Read only on success.
    let status = unsafe { libc::statvfs(pathname.as_ptr(), info.as_mut_ptr()) };
    if status != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(u128::from(unsafe { info.assume_init() }.f_frsize))
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    verify_bounds(opts.seconds, opts.rounds)?;
    let output = assurance::fresh_output(&run.root, &opts.output)?;
    let mut c = Campaign::new(run, &output, "bounded tiny-record native lifecycle soak")?;
    c.evidence["verified"] = json!(false);
    c.evidence["seconds"] = json!(opts.seconds);
    c.evidence["round_limit"] = json!(opts.rounds);
    c.evidence["nested"] = json!(opts.nested);
    c.evidence["pairs_per_writer"] = json!(opts.pairs_per_writer);
    c.evidence["rss_scope"] = json!("main child sampled about every 200 ms; workload observation");
    c.limits(8 * 1024 * 1024, None)?;
    c.save()?;
    let result = (|| -> Result<()> {
        let (revision, source) = assurance::archive_source(&mut c, &opts.revision)?;
        let mut overlay = BTreeMap::new();
        for file in ["Cargo.toml", "Cargo.lock", "src/main.rs"] {
            let name = Path::new(HARNESS).join(file);
            let dest = source.join(&name);
            fs::create_dir_all(dest.parent().unwrap())?;
            fs::copy(run.root.join(&name), &dest)?;
            overlay.insert(name, sha(&dest)?);
        }
        c.evidence["driver_overlay"] = json!(overlay);
        let source_hashes = inventory(&source, &[])?;
        c.evidence["engine_source_sha256"] = json!(source_hashes);
        c.env = serialization_scale::clean_env(&c.env);
        c.env.insert("WEEKEND_DB_SOURCE_ID".into(), revision.into());
        c.evidence["rustc"] = json!(c.command(cmd(["rustc", "-Vv"]), "rustc", None, 30.)?);
        c.evidence["cargo"] = json!(c.command(cmd(["cargo", "-V"]), "cargo", None, 30.)?);
        c.evidence["platform"] = json!(c.command(cmd(["uname", "-a"]), "platform", None, 30.)?);
        c.evidence["filesystem_df"] = json!(c.command(
            vec!["df".into(), "-P".into(), path(&output)],
            "filesystem",
            None,
            30.
        )?);
        c.evidence["filesystem_block_size"] = json!(block_size(&output)?);
        c.command_at(build_command(&output), "build", None, 300., &source)?;
        ensure!(
            inventory(&source, &[])? == source_hashes,
            "frozen soak source changed during build"
        );
        let binary = output.join(BINARY);
        let binary_hash = sha(&binary)?;
        c.evidence["binary_sha256"] = json!(binary_hash);
        c.limits(LOG_LIMIT, None)?;
        c.sample_rss = true;
        let mut request = c.request(
            driver_command(
                &output,
                opts.seconds,
                opts.rounds,
                Some(Workload {
                    pairs: opts.pairs_per_writer,
                    nested: opts.nested,
                    refusal_bytes: REFUSAL_BYTES,
                }),
            ),
            "observe",
            (opts.seconds + GRACE) as f64,
            &source,
        )?;
        request.stdout = output.join("rounds.jsonl");
        request.stderr = output.join("stderr.log");
        observe(
            &mut c,
            &request,
            opts.rounds,
            opts.seconds,
            supervise::run_peak_rss,
        )?;
        ensure!(
            sha(&binary)? == binary_hash && inventory(&source, &[])? == source_hashes,
            "frozen soak source or binary changed during execution"
        );
        c.evidence["artifacts"] = json!(inventory(&output, ARTIFACT_EXCLUSIONS)?);
        Ok(())
    })();
    c.evidence["verified"] = json!(result.is_ok());
    c.finish(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn records(count: u64) -> Vec<Value> {
        let mut rows = (1..=count)
            .map(|n| {
                json!({
                    "round":n,"elapsed_ms":n*10,"revision":2+65*n+n.saturating_sub(8),
                    "reads":n*2,"retained":n.min(8),"live_bytes":1,"peak_bytes":2,
                    "append_bytes":16384,"compacted_bytes":8192,
                    "timing_ns":{"round":1000,"concurrent":10,"compact":20,"reopen":n,"backup":15,"restore":25},
                })
            })
            .collect::<Vec<_>>();
        rows.push(json!({"complete":true,"rounds":count,"elapsed_ms":count*10,"reads":count*2}));
        rows
    }
    fn jsonl(rows: &[Value]) -> String {
        rows.iter().map(|row| format!("{row}\n")).collect()
    }
    #[test]
    fn nested_payload_binds_every_round_and_completion() {
        assert!(workload(&json!({"nested":true})).is_err());
        for bad in [Value::Null, json!("true"), json!(1)] {
            assert!(workload(&json!({"pairs_per_writer":1,"nested":bad})).is_err());
        }
        let profile = workload(&json!({"pairs_per_writer":1,"nested":true})).unwrap();
        let scalar = workload(&json!({"pairs_per_writer":1})).unwrap();
        let mut rows = records(9);
        for row in &mut rows {
            row["records"] = json!(4);
            row["nested_bytes"] = json!(128);
        }
        summary(jsonl(&rows).as_bytes(), 9, profile).unwrap();
        assert!(summary(jsonl(&rows).as_bytes(), 9, scalar).is_err());
        for index in 0..rows.len() {
            let mut bad = rows.clone();
            bad[index]["nested_bytes"] = json!(127);
            assert!(summary(jsonl(&bad).as_bytes(), 9, profile).is_err());
            bad[index].as_object_mut().unwrap().remove("nested_bytes");
            assert!(summary(jsonl(&bad).as_bytes(), 9, profile).is_err());
        }
    }
    #[test]
    fn wide_nested_requires_exactly_one_refusal_at_first_eviction() {
        let mut evidence = json!({"pairs_per_writer":256,"nested":true});
        let profile = workload(&evidence).unwrap();
        evidence["engine_source_sha256"]["tools/soak/src/main.rs"] = json!(STAGED_DRIVER);
        let legacy = workload(&evidence).unwrap();
        for count in [8, 9, 10] {
            let mut rows = records(count);
            for row in &mut rows {
                row["records"] = json!(1024);
                row["nested_bytes"] = json!(128);
            }
            if count >= 9 {
                assert!(summary(jsonl(&rows).as_bytes(), count, profile).is_err());
                rows[8]["refused_compaction_bytes"] = json!(8388608);
                summary(jsonl(&rows).as_bytes(), count, legacy).unwrap();
                assert!(summary(jsonl(&rows).as_bytes(), count, profile).is_err());
                rows[8]["refused_compaction_bytes"] = json!(REFUSAL_BYTES);
                assert!(summary(jsonl(&rows).as_bytes(), count, legacy).is_err());
            }
            summary(jsonl(&rows).as_bytes(), count, profile).unwrap();
            for i in 0..rows.len() {
                let mut bad = rows.clone();
                bad[i]["refused_compaction_bytes"] = json!(8388607);
                assert!(summary(jsonl(&bad).as_bytes(), count, profile).is_err());
            }
        }
    }
    #[test]
    fn workload_width_binds_every_round_and_completion() {
        assert_eq!(workload(&json!({})).unwrap(), None);
        for bad in [json!(0), json!(257), json!("1"), Value::Null] {
            assert!(workload(&json!({"pairs_per_writer":bad})).is_err());
        }
        for width in [1, 33, 256] {
            let requested = workload(&json!({"pairs_per_writer":width})).unwrap();
            let mut rows = records(10);
            assert!(summary(jsonl(&rows).as_bytes(), 10, requested).is_err());
            for row in &mut rows {
                row["records"] = json!(width * 4);
            }
            summary(jsonl(&rows).as_bytes(), 10, requested).unwrap();
            assert!(summary(jsonl(&rows).as_bytes(), 10, None).is_err());
            for index in 0..rows.len() {
                let mut bad = rows.clone();
                bad[index]["records"] = json!(width * 4 - 1);
                assert!(summary(jsonl(&bad).as_bytes(), 10, requested).is_err());
            }
        }
    }

    #[test]
    fn round_oracle_accepts_short_and_release_transition() {
        for count in [1, 8, 9] {
            let rows = records(count);
            assert_eq!(
                summary(jsonl(&rows).as_bytes(), count, None).unwrap().0,
                *rows.last().unwrap()
            );
        }
    }

    #[test]
    fn timing_summary_requires_measured_phases_and_checks_the_round_clock() {
        let rows = records(100);
        let (_, timing) = summary(jsonl(&rows).as_bytes(), 100, None).unwrap();
        assert_eq!(
            timing["reopen"],
            json!({"count":100,"zero_ticks":0,"p50_ns":50,"p95_ns":95,"p99_ns":99,"max_ns":100})
        );
        for (stage, value) in [
            ("backup", Value::Null),
            ("restore", json!(-1)),
            ("compact", json!(1001)),
            ("round", json!(0)),
            ("round", json!(11_000_000)),
        ] {
            let mut broken = rows.clone();
            broken[0]["timing_ns"][stage] = value;
            assert!(
                summary(jsonl(&broken).as_bytes(), 100, None).is_err(),
                "{stage}"
            );
        }
    }

    #[test]
    fn incomplete_inconsistent_and_forged_round_records_reject() {
        let complete = records(9);
        for slice in [&[][..], &complete[..9], &complete[1..]] {
            assert!(summary(jsonl(slice).as_bytes(), 9, None).is_err());
        }
        assert!(summary(jsonl(&complete).as_bytes(), 8, None).is_err());
        let mut extra = complete.clone();
        extra.push(complete[0].clone());
        assert!(summary(jsonl(&extra).as_bytes(), 9, None).is_err());
        assert!(summary("a".repeat(MAX_ROW as usize + 1).as_bytes(), 9, None).is_err());
        for (name, value) in [
            ("round", json!(3)),
            ("elapsed_ms", json!(-1)),
            ("revision", json!(1)),
            ("reads", json!(0)),
            ("retained", json!(0)),
            ("live_bytes", json!(0)),
            ("peak_bytes", json!(CAP + 1)),
            ("append_bytes", json!(IMAGE_CAP)),
            ("compacted_bytes", json!(16_385)),
        ] {
            for replacement in [value, json!(true), json!("1")] {
                let mut bad = complete.clone();
                bad[0][name] = replacement;
                assert!(summary(jsonl(&bad).as_bytes(), 9, None).is_err(), "{name}");
            }
        }
        for (name, value) in [
            ("rounds", json!(1)),
            ("reads", json!(1)),
            ("elapsed_ms", json!(-1)),
            ("rounds", json!(true)),
            ("complete", json!(1)),
        ] {
            let mut bad = complete.clone();
            bad.last_mut().unwrap()[name] = value;
            assert!(summary(jsonl(&bad).as_bytes(), 9, None).is_err(), "{name}");
        }
    }

    #[test]
    fn restored_evidence_checks_payloads_completion_and_timing_summary() {
        let dir = Scratch::new(&std::env::temp_dir(), "timed-soak-proof").unwrap();
        let root = dir.path();
        fs::create_dir(root.join("source")).unwrap();
        fs::create_dir_all(root.join("build/release")).unwrap();
        let rows = records(9);
        let log = jsonl(&rows);
        for (file, body) in [
            ("source.tar", "source archive"),
            ("source/driver.rs", "driver"),
            (BINARY, "executable"),
            ("rounds.jsonl", &log),
            ("stderr.log", ""),
        ] {
            fs::write(root.join(file), body).unwrap();
        }
        let (last, timings) = summary(log.as_bytes(), 9, None).unwrap();
        let report = Report {
            pid: Some(42),
            returncode: Some(0),
            cleanup_verified: true,
            elapsed_seconds: 0.1,
            stdout_bytes: log.len() as u64,
            rss_sample_count: 1,
            sampled_peak_rss_kib: 100,
            ..Default::default()
        };
        fs::write(
            root.join("observe.process.json"),
            serde_json::to_vec(&report).unwrap(),
        )
        .unwrap();
        let artifacts = inventory(root, ARTIFACT_EXCLUSIONS).unwrap();
        let good = json!({
            "verified":true, "passed":true, "cancelled":false, "engine_revision":"fixture",
            "seconds":1, "round_limit":9,
            "commands":[{"name":"build","cwd":"/original/source","passed":true,"exit_code":0,
              "argv":["cargo","build","--offline","--locked","--release","--manifest-path",
              "/original/source/tools/soak/Cargo.toml","--target-dir","/original/build"]}],
            "command":["/original/build/release/weekend-native-soak","/original/data","1","9"],
            "timeout_seconds":121.0,"maximum_bytes":67108864,
            "supervision":report, "elapsed_seconds":0.1, "rss_sample_count":1, "sampled_peak_rss_kib":100,
            "archive_sha256":artifacts["source.tar"],
            "engine_source_sha256":inventory(&root.join("source"), &[]).unwrap(),
            "logs_sha256":{"rounds.jsonl":artifacts["rounds.jsonl"],"stderr.log":artifacts["stderr.log"]},
            "binary_sha256":sha(&root.join(BINARY)).unwrap(),
            "artifacts":artifacts,"last_record":last,"round_timing_ns":timings
        });
        let write_evidence = |value: &Value| {
            fs::write(
                root.join("evidence.json"),
                serde_json::to_vec(value).unwrap(),
            )
            .unwrap();
        };
        write_evidence(&good);
        assert_eq!(verify_evidence(root).unwrap()["round_timing_ns"], timings);
        let mut wide = good.clone();
        wide["pairs_per_writer"] = json!(256);
        assert!(verify_invocation(&wide, 1, 9).is_err());
        wide["command"].as_array_mut().unwrap().push(json!("256"));
        verify_invocation(&wide, 1, 9).unwrap();
        let mut nested = wide.clone();
        nested["nested"] = json!(true);
        assert!(verify_invocation(&nested, 1, 9).is_err());
        nested["command"]
            .as_array_mut()
            .unwrap()
            .push(json!("--nested"));
        verify_invocation(&nested, 1, 9).unwrap();
        write_evidence(&wide);
        assert!(
            verify_evidence(root)
                .unwrap_err()
                .to_string()
                .contains("record count")
        );
        for (field, value, message) in [
            ("round_limit", json!(10), "soak invocation"),
            ("seconds", json!(2), "soak invocation"),
            ("timeout_seconds", json!(120), "soak invocation"),
            ("maximum_bytes", json!(1024), "soak invocation"),
            ("command", json!([]), "soak invocation"),
            ("commands", json!([]), "soak build"),
            ("cancelled", json!(true), "did not finish"),
            ("round_timing_ns", json!({}), "summaries differ"),
            ("binary_sha256", json!("changed"), "executable differs"),
        ] {
            let mut bad = good.clone();
            bad[field] = value;
            write_evidence(&bad);
            assert!(
                verify_evidence(root)
                    .unwrap_err()
                    .to_string()
                    .contains(message),
                "{field}"
            );
        }
        for (pointer, replacement, message) in [
            ("/commands/0/argv/3", json!("--other"), "soak build"),
            ("/commands/0/cwd", json!("/other/source"), "soak build"),
            (
                "/command/0",
                json!("/other/build/release/weekend-native-soak"),
                "soak invocation",
            ),
            ("/command/1", json!("/other/data"), "soak invocation"),
            ("/supervision/pid", json!(43), "soak process receipt"),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(pointer).unwrap() = replacement;
            write_evidence(&bad);
            assert!(
                verify_evidence(root)
                    .unwrap_err()
                    .to_string()
                    .contains(message),
                "{pointer}"
            );
        }
        write_evidence(&good);
        fs::write(root.join("source/driver.rs"), "different source").unwrap();
        assert!(
            verify_evidence(root)
                .unwrap_err()
                .to_string()
                .contains("source differs")
        );
        fs::write(root.join("source/driver.rs"), "driver").unwrap();
        fs::write(root.join("rounds.jsonl"), b"").unwrap();
        assert!(
            verify_evidence(root)
                .unwrap_err()
                .to_string()
                .contains("artifacts differ")
        );
    }

    fn options(output: PathBuf) -> Options {
        Options {
            pairs_per_writer: 1,
            nested: false,
            revision: "unused".into(),
            output,
            seconds: 1,
            rounds: 9,
        }
    }

    #[test]
    fn existing_and_dangling_output_reject_before_external_work() {
        let tmp = Scratch::new(&std::env::temp_dir(), "soak-control").unwrap();
        let dir = tmp.path();
        let file = dir.join("existing");
        let dangling = dir.join("dangling");
        let missing = dir.join("missing");
        fs::write(&file, b"preserve").unwrap();
        symlink(&missing, &dangling).unwrap();
        let run = Run::new(dir.to_owned());
        for candidate in [file.as_path(), dir, dangling.as_path()] {
            assert!(
                super::run(&run, options(candidate.to_owned()))
                    .unwrap_err()
                    .to_string()
                    .contains("fresh output")
            );
        }
        assert_eq!(fs::read(file).unwrap(), b"preserve");
        assert!(!missing.exists());
    }

    #[test]
    fn failed_source_setup_keeps_terminal_evidence() {
        let tmp = Scratch::new(&std::env::temp_dir(), "soak-control").unwrap();
        let git = tmp.path().join("git");
        fs::write(&git, "#!/bin/sh\ncase \"$1 $2\" in\n'rev-parse HEAD') echo fake-source ;;\n'status --porcelain') exit 0 ;;\n*) exit 9 ;;\nesac\n").unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
        let mut run = Run::new(tmp.path().to_owned());
        run.env.insert("PATH".into(), path(tmp.path()));
        let output = tmp.path().join("output");
        assert!(super::run(&run, options(output.clone())).is_err());
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], false);
        assert!(
            proof["error"]
                .as_str()
                .unwrap()
                .contains("engine-revision failed")
        );
        assert_eq!(
            proof["commands"].as_array().unwrap().last().unwrap()["exit_code"],
            9
        );
    }

    #[test]
    fn both_stop_conditions_require_elapsed_time_inside_the_process_clock() {
        let last = json!({"rounds":9, "elapsed_ms":1000});
        for limit in [9, 10] {
            verify_duration(&last, limit, 1, 1.).unwrap();
            assert!(verify_duration(&last, limit, 1, 0.999).is_err());
        }
        verify_duration(&last, 9, 2, 1.).unwrap();
        assert!(verify_duration(&last, 10, 2, 2.).is_err());
    }

    #[test]
    fn real_children_need_complete_rounds_and_successful_exit() {
        let tmp = Scratch::new(&std::env::temp_dir(), "soak-control").unwrap();
        let mut rows = records(9);
        // A shell fixture only prints the supplied rows, so don't claim 90 ms of work.
        for row in &mut rows {
            row["elapsed_ms"] = json!(0);
        }
        let full = jsonl(&rows);
        let early = jsonl(&records(1));
        let mut claimed = records(1);
        claimed.last_mut().unwrap()["elapsed_ms"] = json!(60_000);
        let claimed = jsonl(&claimed);
        let run = Run::new(tmp.path().to_owned());
        for (name, contents, code, pass) in [
            ("full", full.as_str(), "0", true),
            ("early", early.as_str(), "0", false),
            ("claimed-duration", claimed.as_str(), "0", false),
            ("incomplete", "{\"complete\":true}", "0", false),
            ("malformed", "invalid-json", "0", false),
            ("nonzero", full.as_str(), "1", false),
        ] {
            let output = tmp.path().join(name);
            let mut c = Campaign::detached(&run, &output, "soak observer control").unwrap();
            let process = c
                .request(
                    cmd([
                        "sh",
                        "-c",
                        "printf '%s' \"$1\"; exit \"$2\"",
                        "sh",
                        contents,
                        code,
                    ]),
                    "observer",
                    5.,
                    tmp.path(),
                )
                .unwrap();
            let result = observe(&mut c, &process, 9, 60, supervise::run_peak_rss);
            assert_eq!(c.finish(result).is_ok(), pass);
            let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["passed"], pass);
            assert_eq!(proof["supervision"]["cleanup_verified"], true);
            assert_eq!(
                proof["supervision"]["returncode"],
                code.parse::<u64>().unwrap()
            );
            assert_eq!(proof["logs_sha256"].as_object().unwrap().len(), 2);
            if pass {
                assert_eq!(proof["last_record"]["rounds"], 9);
            }
        }
    }
}
