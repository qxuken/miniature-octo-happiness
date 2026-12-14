//! Frozen resource workloads and independent observation using the POSIX supervisor.
use crate::{
    artifact_trace::{docker_retire, inventory, nonce},
    assurance::{self, Campaign},
    delivery, faults,
    resource_oracle::{self, BreadthSchedule},
    serialization_scale,
    supervise::{self, GroupRssSample, Report, Request},
    support::{Run, cmd, path, sha},
    toolchain,
};
use anyhow::{Context, Result, ensure};
use clap::{Args, ValueEnum};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
const DRIVER: &str = "tools/resource-envelope";
const BASE: &[&str] = &["Cargo.toml", "Cargo.lock", "build.rs", "src/main.rs"];
const COMPOUND: &[&str] = &[
    "src/compound.rs",
    "src/breadth.rs",
    "src/breadth_sustained.rs",
    "src/resilience.rs",
    "src/space.rs",
    "namespace_fault.c",
];
const LEADER_RSS: &str = "main child sampled about every 50ms, with separate stack-child telemetry";
const GROUP_RSS: &str =
    "leader and sum of RSS in its owned process group, sampled together about every 50ms";
const MAX_STREAM: u64 = 8 * 1024 * 1024;
const RESILIENCE_PROFILES: [&str; 8] = [
    "maintenance-copy",
    "maintenance-publish",
    "recovery-0",
    "recovery-1",
    "recovery-2",
    "recovery-3",
    "recovery-4",
    "recovery-5",
];
#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
pub enum Profile {
    Envelope,
    Compound,
    CompoundCycles,
    CompoundIsolation,
    CompoundBreadth,
    CompoundBreadthSustained,
    CompoundBreadthArrivals,
    Resilience,
    NamespaceFailures,
}
impl Profile {
    fn name(self) -> &'static str {
        match self {
            Self::Envelope => "envelope",
            Self::Compound => "compound",
            Self::CompoundCycles => "compound-cycles",
            Self::CompoundIsolation => "compound-isolation",
            Self::CompoundBreadth => "compound-breadth",
            Self::CompoundBreadthSustained => "compound-breadth-sustained",
            Self::CompoundBreadthArrivals => "compound-breadth-arrivals",
            Self::Resilience => "resilience",
            Self::NamespaceFailures => "namespace-failures",
        }
    }
    fn binary(self) -> &'static str {
        match self {
            Self::Envelope => "weekend-resource-envelope",
            Self::Compound
            | Self::CompoundCycles
            | Self::CompoundIsolation
            | Self::CompoundBreadth
            | Self::CompoundBreadthSustained
            | Self::CompoundBreadthArrivals
            | Self::Resilience
            | Self::NamespaceFailures => "weekend-compound-resource",
        }
    }
    fn cycles(self) -> &'static [&'static str] {
        match self {
            Self::CompoundCycles => &["cycles"],
            Self::CompoundIsolation => &["cycles", "cycles-isolated"],
            _ => &[],
        }
    }
    fn breadth_mode(self) -> Option<&'static str> {
        match self {
            Self::CompoundBreadth => Some("breadth"),
            Self::CompoundBreadthSustained => Some("breadth-sustained"),
            Self::CompoundBreadthArrivals => Some("breadth-arrivals"),
            _ => None,
        }
    }
}
#[derive(Args)]
pub struct Options {
    pub profile: Profile,
    #[arg(long)]
    pub revision: String,
    #[arg(long)]
    pub output: PathBuf,
    #[arg(long)]
    pub docker_image: Option<String>,
    /// Fixed-arrival reader interval in microseconds. Defaults to 500.
    #[arg(long)]
    pub arrival_period_us: Option<u64>,
    /// Optional writer arrival interval in microseconds for the same profile.
    #[arg(long)]
    pub writer_period_us: Option<u64>,
    /// Scheduled writer cycles (8..=32, at most 24,576 reads per lane).
    #[arg(long)]
    pub cycles: Option<u64>,
    #[arg(long, hide = true)]
    pub worker: Option<PathBuf>,
}
fn write_json(output: &Path, value: &Value) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    fs::write(output, bytes)?;
    Ok(())
}
fn rows(path: &Path) -> Result<Vec<Value>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_STREAM)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() < MAX_STREAM as usize, "resource output limit");
    std::str::from_utf8(&bytes)?
        .lines()
        .map(|line| delivery::json(line.as_bytes()).context("invalid resource JSON row"))
        .collect()
}
fn process_evidence(value: &mut Value, result: &Report) -> Result<()> {
    let fields = serde_json::to_value(result)?;
    for (key, entry) in fields.as_object().unwrap() {
        value[key] = entry.clone();
    }
    value["rss_scope"] = json!(LEADER_RSS);
    value["process_group"] = json!(result.pid);
    value["process_group_killed"] = json!(result.cleanup_verified);
    value["rss_sample_count"] = json!(result.rss_samples_kib.len());
    value["sampled_peak_rss_kib"] =
        json!(result.rss_samples_kib.iter().copied().max().unwrap_or(0));
    if !result.group_rss_samples.is_empty() {
        value["rss_scope"] = json!(GROUP_RSS);
        value["group_rss"] = group_rss_summary(&result.group_rss_samples, &result.rss_samples_kib)?;
    }
    Ok(())
}

fn group_rss_summary(samples: &[GroupRssSample], leaders: &[u64]) -> Result<Value> {
    ensure!(
        !samples.is_empty() && samples.len() == leaders.len(),
        "missing paired process group RSS samples"
    );
    let mut peak = 0;
    let mut overlap = 0;
    let mut largest_non_leader = 0;
    for (sample, &leader) in samples.iter().zip(leaders) {
        ensure!(
            leader > 0
                && sample.leader_kib == leader
                && sample.group_kib >= leader
                && sample.members > 0
                && (sample.members > 1 || sample.group_kib == leader),
            "invalid process group RSS sample"
        );
        peak = peak.max(sample.group_kib);
        overlap += usize::from(sample.group_kib > leader);
        largest_non_leader = largest_non_leader.max(sample.group_kib - leader);
    }
    Ok(
        json!({"samples":samples.len(),"sampled_peak_kib":peak,"overlap_samples":overlap,
        "sampled_peak_non_leader_kib":largest_non_leader}),
    )
}
struct Observation<'a> {
    binary: &'a Path,
    data: &'a Path,
    report: &'a Path,
    args: &'a [OsString],
    context: &'a Run,
    deadline: f64,
    inspect_group: bool,
}
fn observe(request: Observation<'_>, check: impl FnOnce(&[Value]) -> Result<()>) -> Result<Value> {
    observe_with(request, supervise::run, check)
}
fn observe_with(
    request: Observation<'_>,
    execute: impl FnOnce(&Request) -> Result<Report>,
    check: impl FnOnce(&[Value]) -> Result<()>,
) -> Result<Value> {
    let stdout = request.report.with_extension("jsonl");
    let stderr = request.report.with_extension("stderr");
    for p in [request.data, request.report, &stdout, &stderr] {
        ensure!(
            fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
            "observer outputs must be new"
        );
    }
    let mut report = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(request.report)?;
    let mut evidence = json!({"passed":false,"failure":null,"cleanup_failure":null,"returncode":null,"rss_samples_kib":[],"rss_sample_count":0,"sampled_peak_rss_kib":0,"rss_scope":LEADER_RSS});
    serde_json::to_writer(&mut report, &evidence)?;
    report.write_all(b"\n")?;
    drop(report);
    let start = Instant::now();
    let result = (|| -> Result<()> {
        let argv = [request.binary.as_os_str(), request.data.as_os_str()]
            .into_iter()
            .chain(request.args.iter().map(OsString::as_os_str))
            .map(|s| Ok(s.to_str().context("UTF-8 resource argument")?.to_owned()))
            .collect::<Result<Vec<_>>>()?;
        let env = request
            .context
            .env
            .iter()
            .map(|(k, v)| {
                Ok((
                    k.to_str()
                        .context("UTF-8 resource environment key")?
                        .to_owned(),
                    v.to_str()
                        .context("UTF-8 resource environment value")?
                        .to_owned(),
                ))
            })
            .collect::<Result<_>>()?;
        let result = execute(&Request {
            argv,
            cwd: Some(request.context.root.clone()),
            env: Some(env),
            stdout: stdout.clone(),
            stderr,
            report: None,
            timeout_seconds: request.deadline,
            maximum_bytes: MAX_STREAM,
            exclusive_limit: true,
            file_limit: None,
            journal: None,
            sample_rss: true,
        })?;
        process_evidence(&mut evidence, &result)?;
        ensure!(
            result.success(),
            "resource execution failed: {}; cleanup {:?}",
            result
                .failure
                .as_deref()
                .unwrap_or("unverified process retirement"),
            result.cleanup_failure
        );
        let rows = rows(&stdout)?;
        check(&rows)?;
        ensure!(!result.rss_samples_kib.is_empty(), "no RSS samples");
        evidence["rows"] = json!(rows);
        if request.inspect_group {
            let pid = i32::try_from(result.pid.context("missing resource PID")?)?;
            let live = supervise::process_table()?
                .values()
                .any(|p| p.group == pid && !p.state.starts_with('Z'));
            evidence["owned_live_processes_absent"] = json!(!live);
            ensure!(!live, "owned process group still live");
        }
        Ok(())
    })();
    evidence["elapsed_seconds"] = json!(start.elapsed().as_secs_f64());
    if let Err(e) = &result
        && evidence["failure"].is_null()
    {
        evidence["failure"] = json!(format!("{e:#}"));
    }
    evidence["passed"] = json!(result.is_ok());
    write_json(request.report, &evidence)?;
    result?;
    Ok(evidence)
}
fn clean_env(
    inherited: &BTreeMap<OsString, OsString>,
    source: &str,
) -> BTreeMap<OsString, OsString> {
    let mut env = serialization_scale::clean_env(inherited);
    env.remove(OsStr::new("WEEKEND_RESOURCE_STACK_CHILD"));
    env.insert("WEEKEND_DB_SOURCE_ID".into(), source.into());
    env
}
pub(crate) fn worker(
    run: &Run,
    source: &Path,
    output: &Path,
    revision: &str,
    profile: Profile,
    schedule: BreadthSchedule,
) -> Result<()> {
    let source = dunce::canonicalize(source)?;
    let output = assurance::fresh_output(&run.root, output)?;
    ensure!(
        !output.starts_with(&source) && !source.starts_with(&output),
        "resource source/output overlap"
    );
    let mut run = Run::new(run.root.clone());
    run.env = clean_env(&run.env, revision);
    let mut c = Campaign::detached(
        &run,
        &output,
        "resource driver with independent byte and state oracle",
    )?;
    c.evidence["verified"] = json!(false);
    c.evidence["revision"] = json!(revision);
    c.evidence["runs"] = json!({});
    c.evidence["profile"] = json!(profile.name());
    c.evidence["arrival_period_us"] = json!(schedule.reader_period_us);
    c.evidence["writer_period_us"] = json!(schedule.writer_period_us);
    c.evidence["cycles"] = json!(schedule.cycles);
    c.save()?;
    let result = (|| -> Result<()> {
        let source_hashes = inventory(&source, &[])?;
        let version = c.command(cmd(["rustc", "-vV"]), "rustc", None, 30.)?;
        c.evidence["source_hashes"] = json!(source_hashes);
        c.evidence["rustc"] = json!(version);
        c.evidence["cargo_configuration"] = toolchain::configuration(&source, &run.env)?;
        let filesystem = if cfg!(target_os = "linux") {
            vec![
                "findmnt".into(),
                "-T".into(),
                path(&output),
                "-n".into(),
                "-o".into(),
                "FSTYPE,SOURCE,TARGET".into(),
            ]
        } else {
            vec!["df".into(), "-P".into(), path(&output)]
        };
        c.evidence["filesystem"] = json!(c.command(filesystem, "filesystem", None, 30.)?);
        let target = output.join("cargo-target");
        let mut build = vec![
            "cargo".into(),
            "build".into(),
            "--offline".into(),
            "--locked".into(),
            "--release".into(),
            "--manifest-path".into(),
            path(source.join(DRIVER).join("Cargo.toml")),
            "--bin".into(),
            profile.binary().into(),
            "--target-dir".into(),
            path(&target),
        ];
        if profile != Profile::Envelope {
            build.extend(cmd(["--features", "compound"]));
        }
        c.command_at(build, "fixture-build", None, 180., &source)?;
        let binary = output.join("driver");
        fs::copy(target.join("release").join(profile.binary()), &binary)?;
        let binary_hash = sha(&binary)?;
        c.evidence["binary_sha256"] = json!(binary_hash);
        if profile == Profile::Envelope {
            let report = output.join("run.json");
            let data = output.join("data");
            let value = observe(
                Observation {
                    binary: &binary,
                    data: &data,
                    report: &report,
                    args: &[],
                    context: &run,
                    deadline: 180.,
                    inspect_group: false,
                },
                resource_oracle::envelope,
            )?;
            c.evidence["run"] = value;
        } else if let Some(mode) = profile.breadth_mode() {
            let sustained = mode != "breadth";
            let mut args = vec!["--".into(), mode.into()];
            if let Some(period_us) = schedule.reader_period_us {
                args.push(period_us.to_string().into());
            }
            if let Some(period_us) = schedule.writer_period_us {
                args.push(period_us.to_string().into());
            }
            if let Some(count) = schedule.cycles {
                args.push(count.to_string().into());
            }
            let mut value = observe(
                Observation {
                    binary: &binary,
                    data: &output.join("data"),
                    report: &output.join("run.json"),
                    args: &args,
                    context: &run,
                    deadline: 240.,
                    inspect_group: true,
                },
                |rows| {
                    if sustained {
                        resource_oracle::sustained_breadth(rows, revision, schedule).map(drop)
                    } else {
                        resource_oracle::compound_breadth(rows, revision)
                    }
                },
            )?;
            if sustained {
                value.as_object_mut().unwrap().remove("rows");
                value["sample_log_sha256"] = json!(sha(&output.join("run.jsonl"))?);
                c.evidence["summary"] =
                    check_sustained_breadth(&value, &output, revision, schedule)?;
                write_json(&output.join("run.json"), &value)?;
            } else {
                check_breadth(&value, &output.join("data"), revision)?;
            }
            c.evidence["run"] = value;
        } else {
            let source_image = output.join("native-data/source.wdb");
            for (label, args) in [
                ("native", vec![]),
                ("inspect", vec![path(&source_image), "inspect".into()]),
                ("faults", vec![path(&source_image)]),
            ] {
                let report = output.join(format!("{label}.json"));
                let data = output.join(format!("{label}-data"));
                let value = observe(
                    Observation {
                        binary: &binary,
                        data: &data,
                        report: &report,
                        args: &args,
                        context: &run,
                        deadline: 180.,
                        inspect_group: true,
                    },
                    |rows| resource_oracle::compound(rows, label, revision),
                )?;
                c.evidence["runs"][label] = value;
                c.save()?;
            }
            for &mode in profile.cycles() {
                let seed = output.join("native-data/compact.wdb");
                let seed_hash = sha(&seed)?;
                let seed_bytes = fs::metadata(&seed)?.len();
                let report = output.join(format!("{mode}.json"));
                let data = output.join(format!("{mode}-data"));
                let execute: fn(&Request) -> Result<Report> =
                    if profile == Profile::CompoundIsolation {
                        supervise::run_group_rss
                    } else {
                        supervise::run
                    };
                let value = observe_with(
                    Observation {
                        binary: &binary,
                        data: &data,
                        report: &report,
                        args: &[path(&seed), mode.into()],
                        context: &run,
                        deadline: 480.,
                        inspect_group: true,
                    },
                    execute,
                    |rows| {
                        resource_oracle::compound_cycles(
                            rows,
                            revision,
                            mode == "cycles-isolated",
                            seed_bytes,
                        )
                    },
                )?;
                ensure!(sha(&seed)? == seed_hash, "cycle seed changed");
                ensure!(
                    fs::read_dir(&data)?.count() == 1 && data.join("cycles.wdb").is_file(),
                    "cycle maintenance artifacts remain"
                );
                c.evidence["runs"][mode] = value;
                c.evidence["cycle_seed_sha256"] = json!(seed_hash);
                c.save()?;
            }
            if profile == Profile::Resilience {
                let image_hash = sha(&source_image)?;
                c.evidence["resilience_runs"] = json!({});
                for label in RESILIENCE_PROFILES {
                    let mut args = vec![path(&source_image)];
                    match label.strip_prefix("recovery-") {
                        Some(mode) => args.extend(cmd(["resilience-recovery", mode])),
                        None => args.push(label.into()),
                    }
                    let report = output.join(format!("{label}.json"));
                    let data = output.join(format!("{label}-data"));
                    let value = observe(
                        Observation {
                            binary: &binary,
                            data: &data,
                            report: &report,
                            args: &args,
                            context: &run,
                            deadline: 180.,
                            inspect_group: true,
                        },
                        |rows| resource_oracle::resilience(rows, label, revision),
                    )?;
                    c.evidence["resilience_runs"][label] = value;
                    c.save()?;
                }
                ensure!(
                    sha(&source_image)? == image_hash,
                    "resilience source image changed"
                );
                c.evidence["image_sha256"] = json!(image_hash);
            }
            if profile == Profile::NamespaceFailures {
                let shim = output.join("namespace-shim");
                let mut build = cmd(["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2"]);
                if cfg!(target_os = "macos") {
                    build.push("-dynamiclib".into());
                } else {
                    build.extend(cmd(["-shared", "-fPIC"]));
                }
                build.extend([
                    path(source.join(DRIVER).join("namespace_fault.c")),
                    "-o".into(),
                    path(&shim),
                ]);
                if cfg!(target_os = "linux") {
                    build.push("-ldl".into());
                }
                c.command_at(build, "namespace-build", None, 30., &source)?;
                let shim_hash = sha(&shim)?;
                let image_hash = sha(&source_image)?;
                let value = observe(
                    Observation {
                        binary: &binary,
                        data: &output.join("namespace-data"),
                        report: &output.join("namespace.json"),
                        args: &[path(&source_image), profile.name().into(), path(&shim)],
                        context: &run,
                        deadline: 240.,
                        inspect_group: true,
                    },
                    |rows| {
                        resource_oracle::namespace_failures(
                            rows,
                            revision,
                            cfg!(target_os = "macos"),
                        )
                    },
                )?;
                ensure!(
                    sha(&shim)? == shim_hash && sha(&source_image)? == image_hash,
                    "namespace shim or source image changed"
                );
                c.evidence["namespace_run"] = value;
                c.evidence["namespace_shim_sha256"] = json!(shim_hash);
                c.evidence["image_sha256"] = json!(image_hash);
            }
        }
        ensure!(
            sha(&binary)? == binary_hash && inventory(&source, &[])? == source_hashes,
            "resource source or binary changed"
        );
        Ok(())
    })();
    c.evidence["artifacts"] = json!(inventory(&output, &["evidence.json", "cargo-target"])?);
    c.evidence["verified"] = json!(result.is_ok());
    c.finish(result)
}
fn archive(c: &mut Campaign<'_>, reference: &str) -> Result<(String, PathBuf)> {
    let (revision, source) = assurance::archive_source(c, reference)?;
    let mut overlay = BTreeMap::new();
    let driver_files = BASE
        .iter()
        .chain(COMPOUND)
        .map(|file| Path::new(DRIVER).join(file));
    for name in driver_files.chain([PathBuf::from("tests/support/allocator.rs")]) {
        let dest = source.join(&name);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(c.run.root.join(&name), &dest)?;
        overlay.insert(name, sha(&dest)?);
    }
    c.evidence["driver_overlay"] = json!(overlay);
    Ok((revision, source))
}
fn docker(
    c: &mut Campaign<'_>,
    source: &Path,
    revision: &str,
    image: &str,
    profile: Profile,
    schedule: BreadthSchedule,
) -> Result<()> {
    let image = c.command(
        cmd(["docker", "image", "inspect", "--format={{.Id}}", image]),
        "image",
        None,
        30.,
    )?;
    ensure!(
        image.len() == 71
            && image.starts_with("sha256:")
            && image[7..].bytes().all(|b| b.is_ascii_hexdigit()),
        "immutable local Docker image required"
    );
    let runner = c.output.join("runner");
    faults::stage_runner(&c.run.root, &runner)?;
    let hashes = inventory(&runner, &[])?;
    let registry = toolchain::cargo_home(&c.run.root, &c.env)?.join("registry");
    let container = format!("weekend-resource-{}", nonce()?);
    let volume = format!("{container}-data");
    c.evidence["docker"] = json!({"image":image,"container":container,"volume":volume,"cleanup_verified":false,"runner_source_sha256":hashes});
    c.save()?;
    let result = (|| -> Result<()> {
        c.command(
            cmd(["docker", "volume", "create", &volume]),
            "volume",
            None,
            30.,
        )?;
        let worker_output = if profile == Profile::Envelope {
            "/work/result"
        } else {
            "/owned/result"
        };
        let script = "set -eu; profile=$1; revision=$2; output=$3; shift 3; mkdir -p \"$(dirname \"$output\")\"; cargo build --offline --locked --manifest-path /runner/Cargo.toml -p xtask --target-dir /owned/runner-target; exec /owned/runner-target/debug/xtask resource \"$profile\" --revision \"$revision\" --worker /source --output \"$output\" \"$@\"";
        let mut args: Vec<OsString> = vec![
            "docker".into(),
            "run".into(),
            "--pull=never".into(),
            "--network=none".into(),
            "--memory=2g".into(),
            "--cpus=2".into(),
            "--pids-limit=256".into(),
            "--ulimit=core=0".into(),
        ];
        if profile == Profile::NamespaceFailures {
            // The worker owns the case directories. Capabilities would allow
            // root to bypass the mode change under test.
            args.push("--cap-drop=ALL".into());
        }
        args.extend([
            "--name".into(),
            container.clone().into(),
            "--mount".into(),
            format!("type=volume,source={volume},target=/owned").into(),
            "--mount".into(),
            format!(
                "type=bind,source={},target=/runner,readonly",
                runner.display()
            )
            .into(),
            "--mount".into(),
            format!(
                "type=bind,source={},target=/source,readonly",
                source.display()
            )
            .into(),
            "--mount".into(),
            format!(
                "type=bind,source={},target=/usr/local/cargo/registry,readonly",
                registry.display()
            )
            .into(),
            image.into(),
            "sh".into(),
            "-c".into(),
            script.into(),
            "resource".into(),
            profile.name().into(),
            revision.into(),
            worker_output.into(),
        ]);
        for (flag, period) in [
            ("--arrival-period-us", schedule.reader_period_us),
            ("--writer-period-us", schedule.writer_period_us),
            ("--cycles", schedule.cycles),
        ] {
            if let Some(period) = period {
                args.extend([flag.into(), period.to_string().into()]);
            }
        }
        let executed = c.command(
            args,
            "docker-run",
            None,
            match profile {
                Profile::Envelope => 300.,
                Profile::Compound | Profile::NamespaceFailures => 600.,
                Profile::CompoundCycles => 900.,
                Profile::CompoundIsolation => 1400.,
                Profile::CompoundBreadth
                | Profile::CompoundBreadthSustained
                | Profile::CompoundBreadthArrivals => 600.,
                Profile::Resilience => 1200.,
            },
        );
        let copied = c.command(
            vec![
                "docker".into(),
                "cp".into(),
                format!("{container}:{worker_output}").into(),
                path(c.output.join("run")),
            ],
            "copyback",
            None,
            180.,
        );
        executed?;
        copied?;
        ensure!(
            inventory(&runner, &[])? == hashes,
            "frozen worker sources changed"
        );
        Ok(())
    })();
    let retired = docker_retire(
        c,
        &container,
        &volume,
        [
            cmd(["docker", "rm", "-f", &container]),
            cmd(["docker", "volume", "rm", &volume]),
        ],
    );
    c.evidence["docker"]["cleanup_verified"] = json!(retired.is_ok());
    retired?;
    result
}
fn check_breadth(run: &Value, data: &Path, revision: &str) -> Result<()> {
    ensure!(
        run["passed"] == true && run["owned_live_processes_absent"] == true,
        "unverified breadth run"
    );
    let rows = run["rows"].as_array().context("breadth rows missing")?;
    resource_oracle::compound_breadth(rows, revision)?;
    ensure!(
        fs::read_dir(data)?.count() == 5,
        "unexpected breadth outputs"
    );
    let source = data.join("source.wdb");
    ensure!(
        fs::metadata(source)?.len() == resource_oracle::number(&rows[0], "file_bytes")?,
        "breadth source size differs from report"
    );
    let backup_hash = sha(&data.join("backup.wdb"))?;
    for (name, row) in [
        ("backup.wdb", &rows[3]),
        ("restored.wdb", &rows[4]),
        ("compact.wdb", &rows[5]),
    ] {
        let path = data.join(name);
        ensure!(
            sha(&path)? == backup_hash
                && fs::metadata(&path)?.len() == resource_oracle::number(row, "file_bytes")?,
            "breadth copy bytes differ from report or backup: {name}"
        );
    }
    let reopened = rows
        .iter()
        .find(|row| row["phase"] == "concurrent_reopen")
        .context("missing concurrent reopen evidence")?;
    ensure!(
        fs::metadata(data.join("concurrent.wdb"))?.len()
            == resource_oracle::number(reopened, "file_bytes")?,
        "breadth concurrent image size differs from report"
    );
    Ok(())
}

fn check_sustained_breadth(
    run: &Value,
    output: &Path,
    revision: &str,
    schedule: BreadthSchedule,
) -> Result<Value> {
    ensure!(
        run["passed"] == true && run["owned_live_processes_absent"] == true,
        "unverified sustained breadth run"
    );
    let raw = output.join("run.jsonl");
    ensure!(
        run["sample_log_sha256"] == sha(&raw)?,
        "sustained sample log changed"
    );
    let rows = rows(&raw)?;
    let (summary, serial_ns) = resource_oracle::sustained_breadth(&rows, revision, schedule)?;
    let elapsed = run["elapsed_seconds"]
        .as_f64()
        .context("missing elapsed time")?;
    ensure!(
        serial_ns <= std::time::Duration::try_from_secs_f64(elapsed)?.as_nanos(),
        "sustained phases exceed observed process time"
    );
    let data = output.join("data");
    ensure!(
        fs::read_dir(&data)?.count() == 2
            && fs::metadata(data.join("seed.wdb"))?.len()
                == resource_oracle::number(&rows[0], "file_bytes")?
            && fs::metadata(data.join("sustained.wdb"))?.len()
                == resource_oracle::number(&rows[schedule.cycle_count()], "compact_bytes")?,
        "unexpected sustained breadth images"
    );
    Ok(summary)
}

/// The artifact inventory can be internally consistent even when the worker
/// summary describes a different observation. Replay the copied files too.
fn check_observation(output: &Path, label: &str, run: &Value, profile: Profile) -> Result<()> {
    let report = output.join(format!("{label}.json"));
    let recorded = delivery::read_json(&report)?;
    ensure!(&recorded == run, "standalone report differs: {label}");
    let process: Report = serde_json::from_value(recorded)?;
    ensure!(
        run["passed"] == true
            && process.success()
            && process.elapsed_seconds > 0.0
            && !process.timed_out
            && !process.cancelled
            && !process.stopped
            && process.pid.is_some_and(|pid| pid > 0)
            && run["process_group"] == run["pid"]
            && run["process_group_killed"] == true,
        "unsuccessful process or incomplete cleanup: {label}"
    );
    if profile != Profile::Envelope {
        ensure!(
            run["owned_live_processes_absent"] == true,
            "unverified process group: {label}"
        );
    }
    let samples = &process.rss_samples_kib;
    ensure!(
        run["rss_sample_count"] == samples.len()
            && samples.iter().max() == Some(&process.sampled_peak_rss_kib)
            && run["sampled_peak_rss_kib"] == process.sampled_peak_rss_kib,
        "inconsistent RSS samples: {label}"
    );
    if profile == Profile::CompoundIsolation && profile.cycles().contains(&label) {
        let summary = group_rss_summary(&process.group_rss_samples, samples)?;
        ensure!(
            run["rss_scope"] == GROUP_RSS
                && run["group_rss"] == summary
                && (label != "cycles-isolated"
                    || summary["overlap_samples"].as_u64().is_some_and(|n| n > 0)),
            "missing or inconsistent process group RSS evidence"
        );
    } else {
        ensure!(
            run["rss_scope"] == LEADER_RSS
                && run.get("group_rss_samples").is_none()
                && run.get("group_rss").is_none(),
            "unexpected process group evidence: {label}"
        );
    }
    for (extension, size) in [
        ("jsonl", process.stdout_bytes),
        ("stderr", process.stderr_bytes),
    ] {
        let actual = fs::metadata(report.with_extension(extension))?;
        ensure!(
            actual.is_file() && actual.len() == size && size < MAX_STREAM,
            "wrong {extension} size: {label}"
        );
    }
    if matches!(
        profile,
        Profile::CompoundBreadthSustained | Profile::CompoundBreadthArrivals
    ) {
        // check_sustained_breadth verifies the digest and replays the raw log.
        ensure!(
            run.get("rows").is_none(),
            "unexpected inline sustained rows"
        );
    } else {
        let raw = rows(&report.with_extension("jsonl"))?;
        ensure!(
            run["rows"].as_array() == Some(&raw),
            "raw rows differ: {label}"
        );
    }
    Ok(())
}

fn check_proof(
    output: &Path,
    source: &BTreeMap<String, String>,
    revision: &str,
    profile: Profile,
    schedule: BreadthSchedule,
    macos: bool,
    proof: &Value,
) -> Result<()> {
    ensure!(
        proof["verified"] == true
            && proof["passed"] == true
            && proof["revision"] == revision
            && proof["profile"] == profile.name()
            && proof["arrival_period_us"] == json!(schedule.reader_period_us)
            && proof["writer_period_us"] == json!(schedule.writer_period_us)
            && proof["cycles"] == json!(schedule.cycles),
        "resource worker did not qualify"
    );
    ensure!(
        proof["source_hashes"] == json!(source),
        "resource worker used unexpected source"
    );
    ensure!(
        proof["artifacts"] == json!(inventory(output, &["evidence.json", "cargo-target"])?),
        "resource worker copyback mismatch"
    );
    ensure!(
        proof["binary_sha256"] == sha(&output.join("driver"))?,
        "resource worker binary mismatch"
    );
    if profile == Profile::Envelope || profile.breadth_mode().is_some() {
        check_observation(output, "run", &proof["run"], profile)?;
    }
    if profile == Profile::Envelope {
        resource_oracle::envelope(
            proof["run"]["rows"]
                .as_array()
                .context("resource rows missing")?,
        )?;
        check_envelope_images(output, proof)?;
    } else if profile == Profile::CompoundBreadth {
        check_breadth(&proof["run"], &output.join("data"), revision)?;
    } else if profile.breadth_mode().is_some() {
        ensure!(
            proof["summary"] == check_sustained_breadth(&proof["run"], output, revision, schedule)?,
            "sustained breadth summary differs from raw samples"
        );
    } else {
        check_compound_runs(output, revision, profile, macos, proof)?;
        check_compound_images(output, proof)?;
    }
    Ok(())
}

// Final observation for each file retained by the envelope worker.
const ENVELOPE_IMAGES: [(usize, &str); 6] = [
    (9, "nested.wdb"),
    (11, "zero-tail.wdb"),
    (16, "reachable.backup.wdb"),
    (17, "reachable.restored.wdb"),
    (18, "reachable.wdb"),
    (19, "stack-worker/depth.wdb"),
];

fn check_envelope_images(output: &Path, proof: &Value) -> Result<()> {
    let data = output.join("data");
    for (index, name) in ENVELOPE_IMAGES {
        let path = data.join(name);
        let image = fs::metadata(path)?;
        ensure!(
            image.is_file() && proof["run"]["rows"][index]["file_bytes"] == image.len(),
            "envelope image differs from report: {name}"
        );
    }
    ensure!(
        fs::read_dir(&data)?.count() == 6 && fs::read_dir(data.join("stack-worker"))?.count() == 1,
        "unexpected envelope artifacts"
    );
    let hashes = &proof["artifacts"];
    let backup = &hashes["data/reachable.backup.wdb"];
    ensure!(
        backup.is_string()
            && hashes["data/reachable.restored.wdb"] == *backup
            && hashes["data/reachable.wdb"] == *backup,
        "envelope restore or compaction differs from backup"
    );
    Ok(())
}

fn check_control_image(proof: &Value, name: &str) -> Result<()> {
    let hashes = &proof["artifacts"];
    let backup = &hashes["native-data/backup.wdb"];
    ensure!(
        backup.is_string() && hashes[name] == *backup,
        "compaction control differs from native backup: {name}"
    );
    Ok(())
}

/// The inventory already binds each path to its actual SHA-256. Reuse those
/// hashes to compare copies without reading the near-cap images a second time.
fn check_compound_images(output: &Path, proof: &Value) -> Result<()> {
    let native = &proof["runs"]["native"]["rows"];
    let data = output.join("native-data");
    let source = fs::metadata(data.join("source.wdb"))?;
    ensure!(
        source.is_file()
            && native[6]["file_bytes"] == source.len()
            && proof["runs"]["inspect"]["rows"][0]["file_bytes"] == source.len(),
        "source and fresh reopen lengths disagree"
    );
    let rejected = fs::metadata(data.join("rejected-backup.wdb"))?;
    ensure!(
        rejected.is_file() && rejected.len() == 0,
        "rejected backup contains data"
    );
    let hashes = &proof["artifacts"];
    let backup = &hashes["native-data/backup.wdb"];
    for (index, name) in [(8, "backup.wdb"), (9, "restored.wdb"), (10, "compact.wdb")] {
        let size = fs::metadata(data.join(name))?.len();
        ensure!(
            native[index]["file_bytes"] == size
                && backup.is_string()
                && hashes[format!("native-data/{name}")] == *backup,
            "copy differs from report or backup: {name}"
        );
    }
    ensure!(
        fs::read_dir(data)?.count() == 5,
        "unexpected native artifacts"
    );
    Ok(())
}

fn check_compound_runs(
    output: &Path,
    revision: &str,
    profile: Profile,
    macos: bool,
    proof: &Value,
) -> Result<()> {
    ensure!(
        proof["runs"]
            .as_object()
            .is_some_and(|m| { m.len() == 3 + profile.cycles().len() }),
        "incomplete compound profiles"
    );
    for label in ["native", "inspect", "faults"] {
        let run = &proof["runs"][label];
        check_observation(output, label, run, profile)?;
        resource_oracle::compound(
            run["rows"].as_array().context("compound rows missing")?,
            label,
            revision,
        )?;
    }
    for &mode in profile.cycles() {
        let run = &proof["runs"][mode];
        check_observation(output, mode, run, profile)?;
        let rows = run["rows"]
            .as_array()
            .context("compound cycle rows missing")?;
        let seed_bytes = fs::metadata(output.join("native-data/compact.wdb"))?.len();
        resource_oracle::compound_cycles(rows, revision, mode == "cycles-isolated", seed_bytes)?;
        let data = output.join(format!("{mode}-data"));
        ensure!(
            proof["cycle_seed_sha256"] == sha(&output.join("native-data/compact.wdb"))?
                && fs::read_dir(&data)?.count() == 1
                && fs::metadata(data.join("cycles.wdb"))?.len()
                    == resource_oracle::number(&rows[rows.len() - 2], "file_bytes")?,
            "compound cycle seed or compacted file changed"
        );
    }
    if profile == Profile::Resilience {
        ensure!(
            proof["resilience_runs"]
                .as_object()
                .is_some_and(|m| m.len() == RESILIENCE_PROFILES.len()),
            "incomplete resilience profiles"
        );
        for label in RESILIENCE_PROFILES {
            let data = output.join(format!("{label}-data"));
            if label.starts_with("maintenance-") {
                check_control_image(proof, &format!("{label}-data/control.wdb"))?;
                ensure!(
                    fs::read_dir(data)?.count() == 1,
                    "unexpected maintenance artifacts"
                );
            } else {
                ensure!(
                    fs::read_dir(data)?.count() == 0,
                    "unexpected recovery artifacts"
                );
            }
            let run = &proof["resilience_runs"][label];
            check_observation(output, label, run, profile)?;
            resource_oracle::resilience(
                run["rows"].as_array().context("resilience rows missing")?,
                label,
                revision,
            )?;
        }
        ensure!(
            proof["image_sha256"] == sha(&output.join("native-data/source.wdb"))?,
            "resilience image changed after copyback"
        );
    }
    if profile == Profile::NamespaceFailures {
        let run = &proof["namespace_run"];
        check_observation(output, "namespace", run, profile)?;
        resource_oracle::namespace_failures(
            run["rows"].as_array().context("namespace rows missing")?,
            revision,
            macos,
        )?;
        let data = output.join("namespace-data");
        let control = data.join("control");
        check_control_image(proof, "namespace-data/control/store.wdb")?;
        ensure!(
            proof["namespace_shim_sha256"] == sha(&output.join("namespace-shim"))?
                && proof["image_sha256"] == sha(&output.join("native-data/source.wdb"))?
                && fs::read_dir(&data)?.count() == 1
                && fs::read_dir(&control)?.count() == 1
                && fs::metadata(control.join("store.wdb"))?.len() == 63_074_304,
            "namespace shim, seed or compacted control changed"
        );
    }
    Ok(())
}
/// Replay an extracted resource campaign without executing its driver. A
/// separately retained controller digest binds the archive and worker receipt.
pub fn verify(
    directory: &Path,
    expected: &str,
    profile: Profile,
    checked: impl FnOnce(&Value, &str) -> Result<()>,
) -> Result<()> {
    let (controller, digest) = delivery::read_json_hashed(&directory.join("evidence.json"))?;
    ensure!(digest == expected, "controller evidence digest mismatch");
    ensure!(
        controller["scope"] == "frozen resource qualification"
            && controller["passed"] == true
            && controller["verified"] == true
            && controller["cancelled"] == false
            && controller["dirty"] == false,
        "unqualified resource controller"
    );
    if let Some(docker) = controller.get("docker") {
        ensure!(
            docker["cleanup_verified"] == true,
            "unverified Docker cleanup"
        );
    }
    let revision = controller["engine_revision"]
        .as_str()
        .context("missing engine revision")?;
    let archive = sha(&directory.join("source.tar"))?;
    ensure!(
        controller["archive_sha256"] == archive,
        "source archive changed"
    );
    let source = serde_json::from_value(controller["source_sha256"].clone())?;
    let schedule = BreadthSchedule {
        reader_period_us: serde_json::from_value(controller["arrival_period_us"].clone())?,
        writer_period_us: serde_json::from_value(controller["writer_period_us"].clone())?,
        cycles: serde_json::from_value(controller["cycles"].clone())?,
    };
    schedule.validate()?;
    ensure!(
        schedule.reader_period_us.is_some() == (profile == Profile::CompoundBreadthArrivals),
        "profile and reader schedule disagree"
    );
    let worker = directory.join("run");
    let (proof, hash) = delivery::read_json_hashed(&worker.join("evidence.json"))?;
    ensure!(
        controller["worker_sha256"] == hash && controller["filesystem"] == proof["filesystem"],
        "worker receipt differs from controller"
    );
    let macos = proof["rustc"]
        .as_str()
        .context("missing worker toolchain")?
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .context("missing worker host")?
        .ends_with("-apple-darwin");
    check_proof(&worker, &source, revision, profile, schedule, macos, &proof)?;
    checked(&controller, revision)
}

pub fn run_verify(directory: &Path, expected: &str, profile: Profile) -> Result<()> {
    verify(directory, expected, profile, |_, revision| {
        println!(
            "Verified {} resource evidence for {revision}",
            profile.name()
        );
        Ok(())
    })
}

pub fn run(run: &Run, options: Options) -> Result<()> {
    let schedule = if options.profile == Profile::CompoundBreadthArrivals {
        BreadthSchedule {
            reader_period_us: Some(
                options
                    .arrival_period_us
                    .unwrap_or(resource_oracle::DEFAULT_ARRIVAL_PERIOD_US),
            ),
            writer_period_us: options.writer_period_us,
            cycles: options.cycles,
        }
    } else {
        ensure!(
            options.arrival_period_us.is_none()
                && options.writer_period_us.is_none()
                && options.cycles.is_none(),
            "arrival period requires compound-breadth-arrivals"
        );
        BreadthSchedule::default()
    };
    schedule.validate()?;
    if let Some(source) = options.worker {
        return worker(
            run,
            &source,
            &options.output,
            &options.revision,
            options.profile,
            schedule,
        );
    }
    let output = assurance::fresh_output(&run.root, &options.output)?;
    let mut c = Campaign::new(run, &output, "frozen resource qualification")?;
    c.evidence["verified"] = json!(false);
    c.evidence["arrival_period_us"] = json!(schedule.reader_period_us);
    c.evidence["writer_period_us"] = json!(schedule.writer_period_us);
    c.evidence["cycles"] = json!(schedule.cycles);
    c.save()?;
    let result = (|| -> Result<()> {
        let (revision, source) = archive(&mut c, &options.revision)?;
        let hashes = inventory(&source, &[])?;
        c.evidence["source_sha256"] = json!(hashes);
        let run_path = output.join("run");
        if let Some(image) = options.docker_image.as_deref() {
            docker(&mut c, &source, &revision, image, options.profile, schedule)?;
        } else {
            worker(
                run,
                &source,
                &run_path,
                &revision,
                options.profile,
                schedule,
            )?;
        }
        let (proof, hash) = delivery::read_json_hashed(&run_path.join("evidence.json"))?;
        check_proof(
            &run_path,
            &hashes,
            &revision,
            options.profile,
            schedule,
            options.docker_image.is_none() && cfg!(target_os = "macos"),
            &proof,
        )?;
        ensure!(
            inventory(&source, &[])? == hashes,
            "archived resource source changed"
        );
        c.evidence["worker_sha256"] = json!(hash);
        c.evidence["filesystem"] = proof["filesystem"].clone();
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

    fn observation_fixture(output: &Path) -> Value {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/resource-envelope-rows.json")).unwrap();
        write_observation(output, "run", &rows)
    }

    fn envelope_files(output: &Path, run: &Value) {
        let data = output.join("data");
        fs::create_dir_all(data.join("stack-worker")).unwrap();
        for (index, name) in ENVELOPE_IMAGES {
            fs::File::create(data.join(name))
                .unwrap()
                .set_len(run["rows"][index]["file_bytes"].as_u64().unwrap())
                .unwrap();
        }
    }

    #[test]
    fn envelope_images_require_each_final_length_and_identical_copies() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-envelope-images").unwrap();
        let dir = scratch.path();
        let mut rows = vec![Value::Null; 20];
        for (index, size) in [(9, 1), (11, 2), (16, 3), (17, 3), (18, 3), (19, 4)] {
            rows[index] = json!({"file_bytes":size});
        }
        let run = json!({"rows":rows});
        envelope_files(dir, &run);
        let check = || {
            check_envelope_images(
                dir,
                &json!({"run":run,"artifacts":inventory(dir, &[]).unwrap()}),
            )
        };
        check().unwrap();
        let data = dir.join("data");
        for (_, name) in ENVELOPE_IMAGES {
            let path = data.join(name);
            fs::remove_file(&path).unwrap();
            assert!(check().is_err(), "missing {name}");
            fs::write(&path, []).unwrap();
            assert!(check().is_err(), "length {name}");
            envelope_files(dir, &run);
        }
        for name in [
            "reachable.backup.wdb",
            "reachable.restored.wdb",
            "reachable.wdb",
        ] {
            fs::write(data.join(name), b"bad").unwrap();
            assert!(check().is_err(), "same-size change {name}");
            envelope_files(dir, &run);
        }
        for name in ["leftover", "stack-worker/leftover"] {
            fs::write(data.join(name), []).unwrap();
            assert!(check().is_err(), "extra {name}");
            fs::remove_file(data.join(name)).unwrap();
        }
        check().unwrap();
    }

    #[test]
    fn control_images_require_a_native_backup_and_matching_digest() {
        let mut proof = json!({"artifacts":{}});
        let key = "namespace-data/control/store.wdb";
        assert!(check_control_image(&proof, key).is_err());
        proof["artifacts"]["native-data/backup.wdb"] = json!("copy");
        assert!(check_control_image(&proof, key).is_err());
        proof["artifacts"][key] = json!("edit");
        assert!(check_control_image(&proof, key).is_err());
        proof["artifacts"][key] = json!("copy");
        check_control_image(&proof, key).unwrap();
    }

    fn write_observation(output: &Path, label: &str, rows: &[Value]) -> Value {
        let mut raw = Vec::new();
        for row in rows {
            serde_json::to_writer(&mut raw, row).unwrap();
            raw.push(b'\n');
        }
        fs::write(output.join(format!("{label}.jsonl")), &raw).unwrap();
        fs::write(output.join(format!("{label}.stderr")), []).unwrap();
        let mut run = json!({"passed":true,"rows":rows});
        if label != "run" {
            run["owned_live_processes_absent"] = json!(true);
        }
        process_evidence(
            &mut run,
            &Report {
                pid: Some(22),
                elapsed_seconds: 1.,
                returncode: Some(0),
                stdout_bytes: raw.len() as u64,
                rss_samples_kib: vec![100, 400, 200],
                cleanup_verified: true,
                ..Report::default()
            },
        )
        .unwrap();
        write_json(&output.join(format!("{label}.json")), &run).unwrap();
        run
    }

    #[test]
    fn compound_images_bind_the_source_rejection_and_all_copies() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-images").unwrap();
        let dir = scratch.path();
        let data = dir.join("native-data");
        fs::create_dir(&data).unwrap();
        let mut native = vec![Value::Null; 11];
        native[6] = json!({"file_bytes":6});
        for row in &mut native[8..] {
            *row = json!({"file_bytes":4});
        }
        let proof = json!({"runs":{
            "native":{"rows":native},"inspect":{"rows":[{"file_bytes":6}]}
        }});
        let check = |mut value: Value| {
            value["artifacts"] = json!(inventory(dir, &[]).unwrap());
            check_compound_images(dir, &value)
        };
        let files = [
            ("source.wdb", "source"),
            ("rejected-backup.wdb", ""),
            ("backup.wdb", "copy"),
            ("restored.wdb", "copy"),
            ("compact.wdb", "copy"),
        ];
        for (name, bytes) in files {
            assert!(check(proof.clone()).is_err(), "missing {name}");
            fs::write(data.join(name), bytes).unwrap();
        }
        check(proof.clone()).unwrap();
        for (name, bytes) in files {
            fs::write(data.join(name), "edit").unwrap();
            assert!(check(proof.clone()).is_err(), "changed {name}");
            fs::write(data.join(name), bytes).unwrap();
        }
        for i in [6, 8, 9, 10] {
            let mut bad = proof.clone();
            bad["runs"]["native"]["rows"][i]["file_bytes"] = json!(3);
            assert!(check(bad).is_err(), "native row {i}");
        }
        let mut bad = proof.clone();
        bad["runs"]["inspect"]["rows"][0]["file_bytes"] = json!(5);
        assert!(check(bad).is_err());
        fs::write(data.join("scratch.wdb"), []).unwrap();
        assert!(check(proof).is_err());
    }

    #[test]
    fn namespace_copyback_requires_the_report_and_exact_compacted_control() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-namespace").unwrap();
        let dir = scratch.path();
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        let revision = fixture["source"].as_str().unwrap();
        let native = dir.join("native-data");
        let control = dir.join("namespace-data/control/store.wdb");
        fs::create_dir_all(control.parent().unwrap()).unwrap();
        fs::create_dir(&native).unwrap();
        let source = native.join("source.wdb");
        let shim = dir.join("namespace-shim");
        fs::write(&source, b"source").unwrap();
        fs::write(&shim, b"shim").unwrap();
        for path in [&control, &native.join("backup.wdb")] {
            fs::File::create(path).unwrap().set_len(63_074_304).unwrap();
        }
        let rows = resource_oracle::tests::namespace_rows();
        let mut proof = json!({
            "image_sha256":sha(&source).unwrap(),
            "namespace_shim_sha256":sha(&shim).unwrap(),
            "namespace_run":write_observation(dir, "namespace", &rows),
        });
        for (label, child) in fixture["compound"].as_object().unwrap() {
            proof["runs"][label] = write_observation(dir, label, child.as_array().unwrap());
        }
        let check = |proof: &Value| {
            check_compound_runs(dir, revision, Profile::NamespaceFailures, true, proof)
        };
        proof["artifacts"] = json!(inventory(dir, &[]).unwrap());
        check(&proof).unwrap();
        write_json(&dir.join("namespace.json"), &json!({"passed":false})).unwrap();
        assert!(check(&proof).is_err());
        let mut wrong = rows.clone();
        wrong[29]["cleanup"] = json!(false);
        proof["namespace_run"] = write_observation(dir, "namespace", &wrong);
        assert!(check(&proof).is_err());
        proof["namespace_run"] = write_observation(dir, "namespace", &rows);
        check(&proof).unwrap();
        OpenOptions::new()
            .write(true)
            .open(&control)
            .unwrap()
            .write_all(b"edit")
            .unwrap();
        proof["artifacts"] = json!(inventory(dir, &[]).unwrap());
        assert!(
            check(&proof).is_err(),
            "same-size namespace control replacement"
        );
    }

    #[test]
    fn compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-compound").unwrap();
        let dir = scratch.path();
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        let revision = fixture["source"].as_str().unwrap();
        fs::write(dir.join("driver"), b"fixture").unwrap();
        fs::create_dir(dir.join("native-data")).unwrap();
        let source = dir.join("native-data/source.wdb");
        fs::write(&source, b"source").unwrap();
        fs::write(dir.join("native-data/backup.wdb"), b"copy").unwrap();
        for label in RESILIENCE_PROFILES {
            let data = dir.join(format!("{label}-data"));
            fs::create_dir(&data).unwrap();
            if label.starts_with("maintenance-") {
                fs::write(data.join("control.wdb"), b"copy").unwrap();
            }
        }
        let mut proof = json!({
            "verified":true, "passed":true, "revision":revision, "source_hashes":{},
            "binary_sha256":sha(&dir.join("driver")).unwrap(),"image_sha256":sha(&source).unwrap()
        });
        let check = |proof: &mut Value, profile: Profile| {
            proof["profile"] = json!(profile.name());
            proof["artifacts"] = json!(inventory(dir, &[]).unwrap());
            check_compound_runs(dir, revision, profile, true, proof)
        };
        for (group, key, profile, last) in [
            ("runs", "compound", Profile::Compound, "faults"),
            (
                "resilience_runs",
                "resilience",
                Profile::Resilience,
                "recovery-5",
            ),
        ] {
            for (label, rows) in fixture[key].as_object().unwrap() {
                proof[group][label] = write_observation(dir, label, rows.as_array().unwrap());
            }
            check(&mut proof, profile).unwrap();
            let report = dir.join(format!("{last}.json"));
            write_json(&report, &json!({"passed": false})).unwrap();
            assert!(check(&mut proof, profile).is_err());
            let rows = fixture[key][last].as_array().unwrap();
            let mut wrong = rows.clone();
            wrong.last_mut().unwrap()["source_id"] = json!("other");
            proof[group][last] = write_observation(dir, last, &wrong);
            assert!(check(&mut proof, profile).is_err());
            proof[group][last] = write_observation(dir, last, rows);
        }
        for label in RESILIENCE_PROFILES {
            let data = dir.join(format!("{label}-data"));
            fs::write(data.join("extra"), []).unwrap();
            assert!(
                check(&mut proof, Profile::Resilience).is_err(),
                "extra {label}"
            );
            fs::remove_file(data.join("extra")).unwrap();
            if label.starts_with("maintenance-") {
                fs::write(data.join("control.wdb"), b"edit").unwrap();
                assert!(
                    check(&mut proof, Profile::Resilience).is_err(),
                    "changed {label}"
                );
                fs::write(data.join("control.wdb"), b"copy").unwrap();
            }
        }
        check(&mut proof, Profile::Resilience).unwrap();
        assert!(
            check_proof(
                dir,
                &BTreeMap::new(),
                revision,
                Profile::Resilience,
                BreadthSchedule::default(),
                true,
                &proof
            )
            .is_err(),
            "accepted a compound proof with no backup, restore or compacted image"
        );
        fs::write(source, b"changed").unwrap();
        assert!(check(&mut proof, Profile::Resilience).is_err());
    }

    #[test]
    fn copied_proof_requires_the_report_and_original_sample_rows() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-replay").unwrap();
        let output = scratch.path();
        let run = observation_fixture(output);
        envelope_files(output, &run);
        let driver = output.join("driver");
        fs::write(&driver, b"fixture").unwrap();
        let mut proof = json!({
            "verified":true,"passed":true,"revision":"fixture","profile":"envelope",
            "source_hashes":{},"binary_sha256":sha(&driver).unwrap(),"run":run,
        });
        let mut check = || {
            proof["artifacts"] =
                json!(inventory(output, &["evidence.json", "cargo-target"]).unwrap());
            write_json(&output.join("evidence.json"), &proof).unwrap();
            check_proof(
                output,
                &BTreeMap::new(),
                "fixture",
                Profile::Envelope,
                BreadthSchedule::default(),
                true,
                &proof,
            )
        };
        check().unwrap();
        fs::remove_dir_all(output.join("data")).unwrap();
        assert!(check().is_err(), "accepted missing envelope images");
        envelope_files(output, &run);
        let raw = fs::read_to_string(output.join("run.jsonl")).unwrap();
        let changed = raw.replacen("\"revision\":129", "\"revision\":130", 1);
        assert_ne!(changed, raw);
        fs::write(output.join("run.jsonl"), changed).unwrap();
        assert!(check().is_err(), "accepted a changed raw revision");
        fs::write(output.join("run.jsonl"), raw).unwrap();
        write_json(&output.join("run.json"), &json!({"passed":false})).unwrap();
        assert!(check().is_err(), "accepted a failed standalone report");
        let mut other = run;
        other["elapsed_seconds"] = json!(1.25);
        write_json(&output.join("run.json"), &other).unwrap();
        assert!(check().is_err(), "accepted conflicting elapsed times");
    }

    #[test]
    fn process_evidence_preserves_scope_and_rejects_inconsistent_samples() {
        let mut report = Report {
            pid: Some(22),
            rss_samples_kib: vec![10, 20],
            ..Report::default()
        };
        let mut leader = json!({});
        process_evidence(&mut leader, &report).unwrap();
        assert_eq!(leader["rss_scope"], LEADER_RSS);
        assert_eq!(leader["rss_samples_kib"], json!([10, 20]));
        assert!(leader.get("group_rss").is_none());
        report.group_rss_samples.push(GroupRssSample {
            leader_kib: 10,
            group_kib: 30,
            members: 2,
        });
        assert!(process_evidence(&mut json!({}), &report).is_err());
        report.group_rss_samples.push(GroupRssSample {
            leader_kib: 20,
            group_kib: 60,
            members: 3,
        });
        let mut group = json!({});
        process_evidence(&mut group, &report).unwrap();
        assert_eq!(group["rss_scope"], GROUP_RSS);
        assert_eq!(group["group_rss_samples"], json!(report.group_rss_samples));
        assert_eq!(
            group["group_rss"],
            json!({"samples":2,"sampled_peak_kib":60,
            "overlap_samples":2,"sampled_peak_non_leader_kib":40})
        );
        for (leader, group, members) in [(0, 10, 2), (1, 1, 0), (1, 10, 1), (2, 1, 2)] {
            let sample = GroupRssSample {
                leader_kib: leader,
                group_kib: group,
                members,
            };
            assert!(group_rss_summary(&[sample], &[leader]).is_err());
        }
        assert!(group_rss_summary(&[], &[]).is_err());
        assert!(group_rss_summary(&report.group_rss_samples, &[10, 19]).is_err());
    }

    #[test]
    fn group_sampling_is_bound_to_the_isolation_cycles() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-group").unwrap();
        let dir = scratch.path();
        let check = |label: &str, profile, evidence: &Value| {
            write_json(&dir.join(format!("{label}.json")), evidence).unwrap();
            check_observation(dir, label, evidence, profile)
        };
        let isolation = Profile::CompoundIsolation;
        let mut grouped = write_observation(dir, "cycles", &[]);
        let leader = grouped.clone();
        write_observation(dir, "cycles-isolated", &[]);
        write_observation(dir, "native", &[]);
        check("cycles", Profile::CompoundCycles, &leader).unwrap();
        check("native", isolation, &leader).unwrap();
        assert!(check("cycles", isolation, &leader).is_err());
        grouped["rss_scope"] = json!(GROUP_RSS);
        grouped["group_rss_samples"] = json!([
            {"leader_kib":100,"group_kib":600,"members":2},
            {"leader_kib":400,"group_kib":700,"members":3},
            {"leader_kib":200,"group_kib":200,"members":1}
        ]);
        grouped["group_rss"] = json!({"samples":3,"sampled_peak_kib":700,
            "overlap_samples":2,"sampled_peak_non_leader_kib":500});
        check("cycles", isolation, &grouped).unwrap();
        check("cycles-isolated", isolation, &grouped).unwrap();
        assert!(check("cycles", Profile::CompoundCycles, &grouped).is_err());
        assert!(check("native", isolation, &grouped).is_err());
        for key in ["rss_scope", "group_rss_samples", "group_rss"] {
            let mut bad = leader.clone();
            bad[key] = grouped[key].clone();
            assert!(
                check("cycles", Profile::CompoundCycles, &bad).is_err(),
                "{key}"
            );
            let mut bad = grouped.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(check("cycles", isolation, &bad).is_err(), "{key}");
        }
        for key in [
            "samples",
            "sampled_peak_kib",
            "overlap_samples",
            "sampled_peak_non_leader_kib",
        ] {
            let mut bad = grouped.clone();
            bad["group_rss"][key] = json!(0);
            assert!(check("cycles", isolation, &bad).is_err(), "{key}");
        }
        for (key, value) in [
            ("members", 0),
            ("members", 1),
            ("leader_kib", 99),
            ("group_kib", 99),
        ] {
            let mut bad = grouped.clone();
            bad["group_rss_samples"][0][key] = json!(value);
            assert!(check("cycles", isolation, &bad).is_err(), "{key}");
        }
        for sample in grouped["group_rss_samples"].as_array_mut().unwrap() {
            sample["members"] = json!(1);
            sample["group_kib"] = sample["leader_kib"].clone();
        }
        grouped["group_rss"] = json!({"samples":3,"sampled_peak_kib":400,
            "overlap_samples":0,"sampled_peak_non_leader_kib":0});
        check("cycles", isolation, &grouped).unwrap();
        assert!(check("cycles-isolated", isolation, &grouped).is_err());
    }

    #[test]
    fn sustained_replay_requires_raw_log_and_matching_images() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-replay-clock").unwrap();
        let dir = scratch.path();
        let data = dir.join("data");
        fs::create_dir(&data).unwrap();
        let rows = resource_oracle::tests::sustained_fixture();
        let log = dir.join("run.jsonl");
        let mut run = write_observation(dir, "run", &rows);
        run["owned_live_processes_absent"] = json!(true);
        run["sample_log_sha256"] = json!(sha(&log).unwrap());
        let check =
            |run: &Value| check_sustained_breadth(run, dir, "sample", BreadthSchedule::default());
        let images = [("seed.wdb", 58_523_648), ("sustained.wdb", 58_654_720)];
        for (name, size) in images {
            assert!(check(&run).is_err());
            fs::File::create(data.join(name))
                .unwrap()
                .set_len(size)
                .unwrap();
        }
        check(&run).unwrap();
        for (name, size) in images {
            let file = OpenOptions::new()
                .write(true)
                .open(data.join(name))
                .unwrap();
            file.set_len(size - 1).unwrap();
            assert!(check(&run).is_err(), "{name}");
            file.set_len(size).unwrap();
        }
        for field in [
            "elapsed_seconds",
            "sample_log_sha256",
            "owned_live_processes_absent",
            "passed",
        ] {
            let mut bad = run.clone();
            bad.as_object_mut().unwrap().remove(field);
            assert!(check(&bad).is_err(), "{field}");
        }
        for bad in [-1., f64::MAX] {
            let mut bad_run = run.clone();
            bad_run["elapsed_seconds"] = json!(bad);
            assert!(check(&bad_run).is_err());
        }
        for bytes in [b"{".as_slice(), b"{}\n"] {
            fs::write(&log, bytes).unwrap();
            run["sample_log_sha256"] = json!(sha(&log).unwrap());
            assert!(check(&run).is_err());
        }
    }

    #[test]
    fn sustained_replay_bounds_serial_phases_by_process_time() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-clock").unwrap();
        let dir = scratch.path();
        let data = dir.join("data");
        fs::create_dir(&data).unwrap();
        for (name, size) in [("seed.wdb", 58_523_648), ("sustained.wdb", 58_654_720)] {
            fs::File::create(data.join(name))
                .unwrap()
                .set_len(size)
                .unwrap();
        }
        let mut rows = resource_oracle::tests::sustained_fixture();
        let check = |rows: &[Value], elapsed: f64| {
            let mut run = write_observation(dir, "run", rows);
            run["elapsed_seconds"] = json!(elapsed);
            run["owned_live_processes_absent"] = json!(true);
            run["sample_log_sha256"] = json!(sha(&dir.join("run.jsonl")).unwrap());
            check_sustained_breadth(&run, dir, "sample", BreadthSchedule::default())
        };
        // The eight cycles each take at least 176 + 19 + 16 ns.
        check(&rows, 0.000001688).unwrap();
        assert!(check(&rows, 0.000001687).is_err());
        for field in ["workload_ns", "maintenance_ns", "reopen_ns"] {
            let saved = rows[8][field].take();
            rows[8][field] = json!(u64::MAX);
            assert!(check(&rows, 1.).is_err(), "{field}");
            rows[8][field] = saved;
        }
    }

    #[test]
    fn observation_rechecks_exit_cleanup_samples_and_stream_lengths() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-observation").unwrap();
        let output = scratch.path();
        let run = observation_fixture(output);
        let check = |value: &Value, profile| {
            write_json(&output.join("run.json"), value).unwrap();
            check_observation(output, "run", value, profile)
        };
        check(&run, Profile::Envelope).unwrap();
        for (field, value) in [
            ("passed", json!(false)),
            ("returncode", json!(1)),
            ("elapsed_seconds", json!(0)),
            ("elapsed_seconds", json!(-1.)),
            ("failure", json!("failed")),
            ("cleanup_failure", json!("cleanup")),
            ("cleanup_verified", json!(false)),
            ("process_group_killed", json!(false)),
            ("process_group", json!(23)),
            ("pid", Value::Null),
            ("cancelled", json!(true)),
            ("stopped", json!(true)),
            ("timed_out", json!(true)),
            ("rss_sample_count", json!(1)),
            ("sampled_peak_rss_kib", json!(200)),
            ("rss_samples_kib", json!([100, 500, 200])),
            ("stdout_bytes", json!(0)),
            ("stderr_bytes", json!(1)),
        ] {
            let mut bad = run.clone();
            bad[field] = value;
            assert!(check(&bad, Profile::Envelope).is_err(), "{field}");
        }
        let mut empty = run.clone();
        empty["rss_samples_kib"] = json!([]);
        empty["rss_sample_count"] = json!(0);
        empty["sampled_peak_rss_kib"] = json!(0);
        assert!(check(&empty, Profile::Envelope).is_err());

        let mut malformed = run.clone();
        malformed["pid"] = json!("22");
        assert!(check(&malformed, Profile::Envelope).is_err());
        let mut grouped = run;
        assert!(check(&grouped, Profile::Compound).is_err());
        grouped["owned_live_processes_absent"] = json!(true);
        check(&grouped, Profile::Compound).unwrap();
        for profile in [
            Profile::CompoundBreadthArrivals,
            Profile::CompoundBreadthSustained,
        ] {
            assert!(check(&grouped, profile).is_err());
            let mut detached = grouped.clone();
            detached.as_object_mut().unwrap().remove("rows");
            check(&detached, profile).unwrap();
            assert!(check(&detached, Profile::Compound).is_err());
        }
        let raw = output.join("run.jsonl");
        let mut bytes = fs::read(&raw).unwrap();
        bytes[0] = b'!';
        fs::write(&raw, bytes).unwrap();
        assert!(check(&grouped, Profile::Compound).is_err());
        fs::remove_file(output.join("run.stderr")).unwrap();
        grouped.as_object_mut().unwrap().remove("rows");
        assert!(check(&grouped, Profile::CompoundBreadthSustained).is_err());
        fs::remove_file(output.join("run.json")).unwrap();
        assert!(check_observation(output, "run", &grouped, Profile::Compound).is_err());
    }

    #[test]
    fn restored_resource_evidence_requires_separate_controller_pin_and_worker_identity() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-restored").unwrap();
        let dir = scratch.path();
        let worker = dir.join("run");
        fs::create_dir(&worker).unwrap();
        let run = observation_fixture(&worker);
        envelope_files(&worker, &run);
        let driver = worker.join("driver");
        fs::write(&driver, b"fixture").unwrap();
        let manifest = worker.join("evidence.json");
        let proof = json!({
            "verified":true,"passed":true,"revision":"fixture","profile":"envelope",
            "source_hashes":{},"binary_sha256":sha(&driver).unwrap(),"run":run,
            "rustc":"host: aarch64-apple-darwin","filesystem":"APFS",
            "artifacts":inventory(&worker, &["evidence.json","cargo-target"]).unwrap()
        });
        write_json(&manifest, &proof).unwrap();
        let archive = dir.join("source.tar");
        fs::write(&archive, b"archive").unwrap();
        let controller = json!({
            "scope":"frozen resource qualification","verified":true,"passed":true,
            "dirty":false,"cancelled":false,"archive_sha256":sha(&archive).unwrap(),
            "engine_revision":"fixture","worker_sha256":sha(&manifest).unwrap(),
            "filesystem":"APFS","source_sha256":{}
        });
        let path = dir.join("evidence.json");
        let check = |receipt: &Value| {
            write_json(&path, receipt).unwrap();
            run_verify(dir, &sha(&path).unwrap(), Profile::Envelope)
        };
        check(&controller).unwrap();
        assert!(run_verify(dir, "wrong", Profile::Envelope).is_err());
        assert!(run_verify(dir, &sha(&path).unwrap(), Profile::Compound).is_err());
        for (field, value) in [
            ("verified", json!(false)),
            ("dirty", json!(true)),
            ("cancelled", json!(true)),
            ("archive_sha256", json!("other")),
            ("engine_revision", json!("other")),
            ("engine_revision", Value::Null),
            ("source_sha256", json!(42)),
            ("arrival_period_us", json!("500")),
            ("writer_period_us", json!("4000")),
            ("cycles", json!("16")),
            ("worker_sha256", json!("other")),
            ("filesystem", json!("ext4")),
            ("source_sha256", json!({"other":"other"})),
            ("arrival_period_us", json!(500)),
            ("writer_period_us", json!(4000)),
            ("cycles", json!(16)),
            ("docker", json!({"cleanup_verified":false})),
        ] {
            let mut bad = controller.clone();
            bad[field] = value;
            assert!(check(&bad).is_err(), "{field}");
        }
        let mut docker = controller.clone();
        docker["docker"] = json!({"cleanup_verified":true});
        check(&docker).unwrap();
        for rustc in [Value::Null, json!("rustc without host")] {
            let mut malformed = proof.clone();
            malformed["rustc"] = rustc;
            write_json(&manifest, &malformed).unwrap();
            let mut updated = controller.clone();
            updated["worker_sha256"] = json!(sha(&manifest).unwrap());
            assert!(check(&updated).is_err());
        }
        fs::remove_file(&manifest).unwrap();
        assert!(check(&controller).is_err());
        write_json(&manifest, &proof).unwrap();
        fs::write(&archive, b"changed").unwrap();
        assert!(check(&controller).is_err());
        fs::remove_file(&archive).unwrap();
        assert!(check(&controller).is_err());
        fs::remove_file(&path).unwrap();
        assert!(run_verify(dir, "missing", Profile::Envelope).is_err());
    }

    #[test]
    fn invalid_arrival_options_reject_before_creating_output() {
        let scratch = Scratch::new(&std::env::temp_dir(), "resource-arrivals").unwrap();
        let runtime = Run::new(scratch.path().to_owned());
        let output = scratch.path().join("output");
        for (profile, reader, writer, detail) in [
            (
                Profile::Envelope,
                Some(500),
                None,
                "arrival period requires compound-breadth-arrivals",
            ),
            (
                Profile::CompoundBreadthArrivals,
                Some(251),
                None,
                "arrival period must divide 768000 us",
            ),
            (
                Profile::CompoundBreadthSustained,
                None,
                Some(8_000),
                "arrival period requires compound-breadth-arrivals",
            ),
            (
                Profile::CompoundBreadthArrivals,
                None,
                Some(48_001),
                "writer period requires fixed reader arrivals",
            ),
        ] {
            let error = run(
                &runtime,
                Options {
                    profile,
                    revision: "unused".into(),
                    output: output.clone(),
                    docker_image: None,
                    arrival_period_us: reader,
                    writer_period_us: writer,
                    cycles: None,
                    worker: None,
                },
            )
            .unwrap_err();
            assert!(error.to_string().contains(detail));
            assert!(!output.exists());
        }
    }

    fn script_request(request: &Request) -> Request {
        // A parallel test can fork while fs::write holds the script open. Its
        // inherited writable descriptor can cause ETXTBSY after our close.
        // Execute the stable interpreter and read the fixture as data, keeping
        // the script's arguments and every supervision limit unchanged.
        let mut request = request.clone();
        request.argv.insert(0, "/bin/sh".to_owned());
        request
    }
    fn observe_script(
        request: Observation<'_>,
        check: impl FnOnce(&[Value]) -> Result<()>,
    ) -> Result<Value> {
        observe_with(request, |r| supervise::run(&script_request(r)), check)
    }
    struct Fixture {
        dir: Scratch,
        run: Run,
        path: PathBuf,
        report: PathBuf,
        data: PathBuf,
    }
    impl Fixture {
        fn new(body: &str) -> Self {
            let dir = Scratch::new(&std::env::temp_dir(), "resource-observer").unwrap();
            let root = dir.path();
            let path = root.join("child.sh");
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            Self {
                run: Run::new(root.to_owned()),
                report: root.join("report.json"),
                data: root.join("data"),
                dir,
                path,
            }
        }
        fn request<'a>(&'a self, seconds: f64, args: &'a [OsString]) -> Observation<'a> {
            Observation {
                binary: &self.path,
                data: &self.data,
                report: &self.report,
                args,
                context: &self.run,
                deadline: seconds,
                inspect_group: true,
            }
        }
        fn evidence(&self) -> Value {
            delivery::read_json(&self.report).unwrap()
        }
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn observer_runs_script_while_another_process_inherits_its_writer() {
        use std::os::fd::AsRawFd;
        const WORKER: &str = "WEEKEND_TEST_RESOURCE_INHERITED_WRITER";
        if std::env::var_os(WORKER).is_none() {
            // Exec into one selected test before retaining descriptors: a raw
            // fork in the parallel suite could retain unrelated fixture writers.
            let scratch = Scratch::new(&std::env::temp_dir(), "inherited-writer-test").unwrap();
            let mut run = Run::new(scratch.path().to_owned());
            run.env.insert(WORKER.into(), "1".into());
            let output = run
                .bounded_capture(
                    &cmd([
                        std::env::current_exe().unwrap().into_os_string(),
                        "--exact".into(),
                        "resource_campaign::tests::observer_runs_script_while_another_process_inherits_its_writer".into(),
                        "--nocapture".into(),
                    ]),
                    15.,
                )
                .unwrap();
            assert!(output.contains("test result: ok. 1 passed; 0 failed;"));
            return;
        }
        struct InheritedWriter(libc::pid_t);
        impl Drop for InheritedWriter {
            fn drop(&mut self) {
                // SAFETY: the child remains blocked on our pipe until killed;
                // reap it even if an assertion or the observer fails.
                unsafe {
                    libc::kill(self.0, libc::SIGKILL);
                    while libc::waitpid(self.0, std::ptr::null_mut(), 0) < 0
                        && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR)
                    {
                    }
                }
            }
        }
        let fixture = Fixture::new("printf '{\"argument\":\"%s\"}\\n' \"$2\"; sleep 0.2");
        let writer = OpenOptions::new().write(true).open(&fixture.path).unwrap();
        let (gate, _release) = std::io::pipe().unwrap();
        // Reproduce a sibling fork between fs::write's open and close. CLOEXEC
        // does not close its inherited writable descriptor until exec occurs.
        // SAFETY: the child only calls async-signal-safe read and _exit; no Rust
        // allocation, locks or destructors run in the forked test process.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0, "fork: {}", std::io::Error::last_os_error());
        if pid == 0 {
            unsafe {
                let mut byte = 0_u8;
                libc::read(gate.as_raw_fd(), (&mut byte as *mut u8).cast(), 1);
                libc::_exit(0);
            }
        }
        let _inherited = InheritedWriter(pid);
        drop(writer);
        let error = std::process::Command::new(&fixture.path)
            .output()
            .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::ETXTBSY));
        let evidence = observe_script(fixture.request(8., &cmd(["sentinel"])), |rows| {
            assert_eq!(rows, &[json!({"argument":"sentinel"})]);
            Ok(())
        })
        .unwrap();
        assert_eq!(evidence["owned_live_processes_absent"], true);
    }
    #[test]
    fn group_rss_accounts_for_a_live_child_and_rejects_impossible_samples() {
        let fixture = Fixture::new("sleep 0.8 & wait; printf '{}\\n'");
        let evidence = observe_with(
            fixture.request(4., &[]),
            |r| supervise::run_group_rss(&script_request(r)),
            |rows| {
                ensure!(rows == [json!({})], "missing worker completion");
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(evidence["owned_live_processes_absent"], true);
        assert!(evidence["group_rss"]["overlap_samples"].as_u64().unwrap() > 0);
        let mut sample = GroupRssSample {
            leader_kib: 8,
            group_kib: 19,
            members: 2,
        };
        let summary = group_rss_summary(&[sample], &[8]).unwrap();
        assert_eq!(summary["sampled_peak_kib"], 19);
        assert_eq!(summary["sampled_peak_non_leader_kib"], 11);
        assert!(group_rss_summary(&[sample], &[]).is_err());
        assert!(group_rss_summary(&[sample], &[9]).is_err());
        sample.members = 1;
        assert!(group_rss_summary(&[sample], &[8]).is_err());
    }

    #[test]
    fn existing_and_dangling_outputs_reject_before_creating_logs() {
        let fixture = Fixture::new("exit 42");
        fs::create_dir(&fixture.data).unwrap();
        assert!(observe_script(fixture.request(3., &[]), |_| panic!("unexpected oracle")).is_err());
        assert!(!fixture.report.exists());
        fs::remove_dir(&fixture.data).unwrap();
        fs::write(&fixture.report, b"preserve").unwrap();
        assert!(observe_script(fixture.request(3., &[]), |_| panic!("unexpected oracle")).is_err());
        assert_eq!(fs::read(&fixture.report).unwrap(), b"preserve");
        fs::remove_file(&fixture.report).unwrap();
        let target = fixture.dir.path().join("absent");
        symlink(&target, &fixture.report).unwrap();
        assert!(assurance::fresh_output(&fixture.run.root, &fixture.report).is_err());
        assert!(observe_script(fixture.request(3., &[]), |_| panic!("unexpected oracle")).is_err());
        assert!(!target.exists());
        assert!(!fixture.report.with_extension("jsonl").exists());
    }
    #[test]
    fn malformed_json_and_spawn_errors_save_terminal_evidence() {
        let malformed = Fixture::new("printf 'broken\\n'");
        assert!(
            observe_script(malformed.request(4., &[]), |_| panic!("unexpected oracle")).is_err()
        );
        let evidence = malformed.evidence();
        assert_eq!(evidence["passed"], false);
        assert_eq!(evidence["returncode"], 0);
        assert!(
            evidence["failure"]
                .as_str()
                .unwrap()
                .contains("invalid resource JSON")
        );
        let absent = Fixture::new("exit 0");
        fs::remove_file(&absent.path).unwrap();
        assert!(observe(absent.request(4., &[]), |_| panic!("unexpected oracle")).is_err());
        let evidence = absent.evidence();
        assert_eq!(evidence["passed"], false);
        assert_eq!(evidence["returncode"], Value::Null);
        assert!(
            evidence["failure"]
                .as_str()
                .unwrap()
                .contains("spawn child")
        );
    }
    #[test]
    fn observer_preserves_observation_cleanup_and_cancellation_failures() {
        let errors = [
            (Some("sampler timeout"), None, false),
            (Some("supervisor cancelled"), None, true),
            (None, Some("wait failed after reap"), false),
            (
                Some("observation failed"),
                Some("cleanup probe failed"),
                false,
            ),
            (None, Some("process probe timeout"), false),
            (None, Some("process probe malformed"), false),
            (None, Some("process probe sees live child"), false),
        ];
        for (failure, cleanup, cancelled) in errors {
            let fixture = Fixture::new("exit 0");
            assert!(
                observe_with(
                    fixture.request(4., &[]),
                    |_| Ok(Report {
                        pid: Some(123),
                        returncode: Some(if cancelled { -9 } else { 0 }),
                        failure: failure.map(str::to_owned),
                        cleanup_failure: cleanup.map(str::to_owned),
                        cleanup_verified: cleanup.is_none(),
                        cancelled,
                        ..Default::default()
                    }),
                    |_| panic!("failed process reached oracle")
                )
                .is_err()
            );
            let evidence = fixture.evidence();
            assert_eq!(evidence["passed"], false);
            assert_eq!(evidence["cancelled"], cancelled);
            assert_eq!(evidence["cleanup_failure"], json!(cleanup));
            if let Some(failure) = failure {
                assert_eq!(evidence["failure"], failure);
            } else {
                assert!(!evidence["failure"].is_null());
            }
            assert_eq!(evidence["process_group_killed"], cleanup.is_none());
        }
        let fixture = Fixture::new("exit 0");
        assert!(
            observe_with(
                fixture.request(4., &[]),
                |_| anyhow::bail!("supervisor unavailable"),
                |_| panic!("failed launch reached oracle")
            )
            .is_err()
        );
        let evidence = fixture.evidence();
        assert_eq!(evidence["failure"], "supervisor unavailable");
        assert_eq!(evidence["returncode"], Value::Null);
        assert_eq!(evidence["rss_sample_count"], 0);
    }
    #[test]
    fn real_output_cap_and_deadline_retire_child_groups() {
        use crate::support::cmd;
        for size in [8, 9] {
            let body = format!("exec /bin/dd if=/dev/zero bs=1048576 count={size}");
            let fixture = Fixture::new(&body);
            assert!(
                observe_script(fixture.request(10., &[]), |_| panic!(
                    "overflow reached parser"
                ))
                .is_err()
            );
            let evidence = fixture.evidence();
            assert!(
                evidence["failure"]
                    .as_str()
                    .unwrap()
                    .contains("output limit")
            );
            assert_eq!(evidence["cleanup_failure"], Value::Null);
        }
        let fixture = Fixture::new("sleep 30 &\nprintf '%s\\n' \"$!\" > \"$2\"\nwait");
        let pid_file = fixture.dir.path().join("spawned");
        assert!(
            observe_script(
                fixture.request(0.6, &cmd([pid_file.as_os_str()])),
                |_| panic!("timeout reached parser")
            )
            .is_err()
        );
        let evidence = fixture.evidence();
        assert!(pid_file.is_file(), "fixture actually spawned a child");
        assert_eq!(evidence["timed_out"], true);
        assert_eq!(evidence["process_group_killed"], true);
        let pid = fs::read_to_string(pid_file)
            .unwrap()
            .trim()
            .parse::<i32>()
            .unwrap();
        assert!(
            supervise::process_table()
                .unwrap()
                .get(&pid)
                .is_none_or(|row| row.state.starts_with('Z'))
        );
    }
    #[test]
    fn observer_preserves_arguments_and_retires_descendants_after_leader_exit() {
        let fixture = Fixture::new("sleep 30 &\nsleep 1\nprintf '{\"argument\":\"%s\"}\\n' \"$2\"");
        let evidence = observe_script(fixture.request(8., &cmd(["sentinel"])), |rows| {
            assert_eq!(rows, &[json!({"argument":"sentinel"})]);
            Ok(())
        })
        .unwrap();
        assert_eq!(evidence["process_group_killed"], true);
        assert_eq!(evidence["owned_live_processes_absent"], true);
    }
}
