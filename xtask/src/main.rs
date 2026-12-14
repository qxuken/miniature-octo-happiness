mod abi;
#[cfg(unix)]
mod artifact_trace;
#[cfg(unix)]
mod assurance;
#[cfg(unix)]
mod atomic_model;
#[cfg(any(unix, windows))]
mod benchmark;
#[cfg(unix)]
mod c_sanitizers;
mod check;
mod clean;
#[cfg(any(unix, windows))]
mod compatibility;
#[cfg(any(unix, windows))]
mod coordinator_recovery;
#[cfg(unix)]
mod coverage;
#[cfg(unix)]
mod coverage_executables;
#[cfg(unix)]
mod coverage_verify;
#[cfg(unix)]
mod delivered_faults;
mod delivery;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod delivery_matrix;
#[cfg(unix)]
mod faults;
#[cfg(unix)]
mod follower_backup;
#[cfg(any(unix, windows))]
mod fuzz;
#[cfg(unix)]
mod helper_controls;
#[cfg(any(unix, windows))]
mod incident_recovery;
#[cfg(any(unix, windows, test))]
mod instrumentation;
#[cfg(unix)]
mod interactive;
#[cfg(target_os = "macos")]
mod macos_volume;
#[cfg(any(target_os = "macos", windows, test))]
mod maintenance_space;
mod migration;
#[cfg(unix)]
mod monthly_workload;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod msrv;
#[cfg(any(unix, windows))]
mod mutations;
mod notices;
mod odin;
mod package;
#[cfg(unix)]
mod probe;
#[cfg(unix)]
mod proof_set;
#[cfg(any(unix, windows))]
mod qualification_net;
#[cfg(any(target_os = "linux", windows, test))]
mod quota_append;
#[cfg(unix)]
mod quota_enospc;
#[cfg(target_os = "linux")]
mod quota_guest;
#[cfg(target_os = "linux")]
mod quota_host;
#[cfg(target_os = "linux")]
mod quota_oracle;
#[cfg(unix)]
mod r1_plan;
#[cfg(any(unix, windows))]
mod replica_progress;
#[cfg(unix)]
mod resource_campaign;
#[cfg(any(unix, windows))]
mod resource_oracle;
#[cfg(unix)]
mod resource_probe;
mod rust_source;
#[cfg(unix)]
mod sanitizers;
#[cfg(unix)]
mod serialization_scale;
#[cfg(unix)]
mod snapshot_month;
#[cfg(any(unix, windows))]
mod snapshot_proof;
#[cfg(any(unix, windows))]
mod snapshot_upgrade;
#[cfg(unix)]
mod soak;
#[cfg(any(unix, windows))]
mod source_archive;
#[cfg(any(unix, windows))]
mod source_inventory;
#[cfg(unix)]
mod sqlite_baseline;
#[cfg(unix)]
mod study_soak;
#[cfg(any(unix, windows))]
mod study_upgrade;
#[cfg(unix)]
mod supervise;
mod support;
mod toolchain;
mod trace_model;
#[cfg(any(target_os = "macos", windows, test))]
mod trace_process;
#[cfg(windows)]
mod windows_compatibility;
#[cfg(windows)]
mod windows_process;
#[cfg(windows)]
mod windows_quota;
#[cfg(any(windows, test))]
mod windows_trace;
#[cfg(windows)]
mod windows_volume;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};
use std::{env, ffi::OsString, path::PathBuf};
use support::{Platform, Run, cmd, path};

#[derive(Parser)]
#[command(
    name = "xtask",
    version,
    about = "Private repository automation; never publishes crates",
    after_help = "The runner cache lives in target/xtask. All crates remain unpublished."
)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Run authenticated offline/sync rounds on macOS and Docker Linux.
    #[cfg(unix)]
    StudyPeerSoak(study_soak::Options),
    /// Rehearse a captured snapshot month with a macOS primary and Linux follower.
    #[cfg(unix)]
    SnapshotMonth(snapshot_month::Options),
    /// Run and audit the private debug and release helper test suites.
    #[cfg(unix)]
    HelperControls(helper_controls::Options),
    /// Run the coordinated pre-ALPN StudyProgress upgrade qualification.
    #[cfg(any(unix, windows))]
    StudyCliUpgrade(study_upgrade::Options),
    /// Execute the accelerated 30-day two-peer storage workload.
    #[cfg(unix)]
    MonthlyWorkload(monthly_workload::Options),
    /// Observe local, captured and follower progress through the native replication CLI.
    #[cfg(any(unix, windows))]
    ReplicaProgress(Box<replica_progress::Options>),
    /// Qualify the actual authenticated snapshot CLIs across two frozen revisions.
    #[cfg(any(unix, windows))]
    SnapshotCliUpgrade(snapshot_upgrade::Options),
    /// Verify native follower backup, restore and fresh-stream reseeding.
    #[cfg(unix)]
    FollowerBackupRestore(follower_backup::Options),
    /// Exercise a bounded native lifecycle workload on a frozen engine.
    #[cfg(unix)]
    Soak(soak::Options),
    /// Verify extracted evidence from a completed timed native soak.
    #[cfg(unix)]
    SoakVerify { directory: std::path::PathBuf },
    /// Qualify storage, typed schema, or core snapshot compatibility across archives.
    #[cfg(any(unix, windows))]
    Compatibility(compatibility::Options),
    /// Compare an archived engine with SQLite using a bounded history workload.
    #[cfg(unix)]
    SqliteBaseline(sqlite_baseline::Options),
    /// Qualify bounded resource and compound workloads on a frozen engine.
    #[cfg(unix)]
    Resource(resource_campaign::Options),
    /// Replay an extracted resource campaign against an independently saved digest.
    #[cfg(unix)]
    ResourceVerify {
        profile: resource_campaign::Profile,
        directory: PathBuf,
        #[arg(long)]
        evidence_sha256: String,
    },
    /// Measure disposable allocation and cache work against a clean reference.
    #[cfg(unix)]
    ResourceProbe(resource_probe::Options),
    /// Exercise near-cap maintenance on a private Docker Linux tmpfs.
    #[cfg(unix)]
    QuotaEnospc(quota_enospc::Options),
    /// Qualify actual EDQUOT and fresh recovery on an owned Linux ext4 mount.
    #[cfg(target_os = "linux")]
    Quota(quota_host::Options),
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    QuotaGuest(quota_guest::Options),
    /// Compare clean and instrumented serialization on an archived engine.
    #[cfg(unix)]
    SerializationScale(serialization_scale::Options),
    /// Capture samples of the release benchmark and summarize median/range.
    #[cfg(unix)]
    Benchmark(benchmark::Options),
    /// Verify native x64 Windows C/C++ traces against a manifest-pinned DLL.
    #[cfg(windows)]
    WindowsTrace(windows_trace::Options),
    /// Qualify the declared minimum Rust compiler and exact Windows artifacts.
    #[cfg(windows)]
    WindowsMsrv(msrv::Options),
    /// Qualify the declared minimum Rust compiler and exact Linux artifacts on ext4.
    #[cfg(target_os = "linux")]
    LinuxMsrv(msrv::Options),
    /// Qualify the declared minimum Rust compiler and exact macOS artifacts on APFS.
    #[cfg(target_os = "macos")]
    MacosMsrv(msrv::Options),
    /// Stage, verify or restore a directory of manifest-pinned proof archives.
    #[cfg(unix)]
    ProofSet(proof_set::Options),
    /// Verify one exact-source minimum-Rust private delivery matrix.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    VerifyDelivery(delivery_matrix::Options),
    /// Verify one pinned combined and isolated delivery lane independently.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    VerifyDeliveryLane(delivery_matrix::LaneOptions),
    /// Verify publication errors and fresh recovery using the exact Windows DLL.
    #[cfg(windows)]
    WindowsFaults(windows_trace::FaultOptions),
    /// Verify real NTFS exhaustion and fresh recovery using the exact Windows DLL.
    #[cfg(windows)]
    WindowsDiskFull(windows_trace::FaultOptions),
    /// Verify an actual NTFS owner quota and append recovery on a private VHD.
    #[cfg(windows)]
    WindowsQuota(windows_quota::Options),
    /// Verify near-cap backup, restore and compact-copy exhaustion on NTFS.
    #[cfg(windows)]
    WindowsMaintenanceSpace(maintenance_space::Options),
    /// Verify near-cap backup, restore and in-place compaction exhaustion on APFS.
    #[cfg(target_os = "macos")]
    MacosMaintenanceSpace(maintenance_space::Options),
    /// Compare delivered Rust/C/Odin consumers with the independent operation model.
    #[cfg(unix)]
    ArtifactTrace(artifact_trace::Options),
    /// Reproduce the macOS C/Rust/Odin packaging experiment with explicit skips.
    #[cfg(unix)]
    Probe(probe::Options),
    /// Detect reviewed safe guard mutants in an isolated source checkout.
    #[cfg(any(unix, windows))]
    Mutations(mutations::Options),
    /// Quickly try an existing prefix or a local TOML draft (no qualification credit).
    #[cfg(unix)]
    TryMutations(mutations::preview::Options),
    /// Plan exact native R1 case lists for a Git comparison or a full campaign.
    #[cfg(unix)]
    R1Plan(r1_plan::Options),
    /// Freeze or verify the qualification schedule for a committed revision.
    #[cfg(unix)]
    #[command(subcommand)]
    Qualify(r1_plan::qualify::Command),
    /// Produce independent reports for exact parent test executables.
    #[cfg(unix)]
    CoverageExecutables(coverage_executables::Options),
    /// Replay pinned parent coverage reports without rerunning the tests.
    #[cfg(unix)]
    VerifyCoverage(coverage_verify::Options),
    /// Measure direct compiler invocations or replay their pinned evidence.
    #[cfg(unix)]
    CoverageMacros(coverage_verify::macros::Options),
    /// Measure source coverage; reject unavailable metrics or LLVM warnings.
    #[cfg(unix)]
    Coverage(coverage::Options),
    /// Calibrate shared-runtime ASan across C and Rust, then run C consumers.
    #[cfg(unix)]
    CSanitizers(c_sanitizers::Options),
    /// Run ASan or TSan over the workspace with instrumented std.
    #[cfg(unix)]
    Sanitizers(sanitizers::Options),
    /// Run the bounded ownership and budget models and fail-required mutants.
    #[cfg(unix)]
    AtomicModel(atomic_model::Options),
    /// Run discovered fuzz targets with bounded ASan execution and evidence.
    #[cfg(unix)]
    Fuzz(fuzz::Options),
    /// Verify an extracted complete fuzz campaign against the exact Git commit.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    VerifyFuzz {
        #[arg(long)]
        source: String,
        #[arg(long)]
        evidence: std::path::PathBuf,
    },
    /// Rehearse offline administrative restore and isolated journal reconciliation.
    #[cfg(any(unix, windows))]
    IncidentRecovery(incident_recovery::Options),
    /// Replay a pinned operator drill without executing archived binaries.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    VerifyIncident(incident_recovery::verify::Options),
    /// Run pending-journal recovery against a verified private Rust-source package.
    #[cfg(any(unix, windows))]
    CoordinatorRecovery(coordinator_recovery::Options),
    /// Replay pinned coordinator recovery before and after package download.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    VerifyCoordinator(coordinator_recovery::verify::Options),
    /// Dynamically load the exact shared library and verify its C ABI.
    AbiSmoke(abi::Options),
    /// Generate raw Odin bindings, or verify them against the C header.
    OdinBindings {
        #[arg(long)]
        check: bool,
    },
    /// Compile C/C++ consumers against an exact Windows DLL/import library.
    WindowsConsumers(toolchain::WindowsConsumers),
    /// Run bounded native or exact-delivery fault qualifications; never publishes.
    #[cfg(unix)]
    Faults {
        #[command(subcommand)]
        task: faults::Task,
    },
    /// Execute one JSON request with bounded POSIX supervision (private protocol).
    #[cfg(unix)]
    Supervise,
    #[command(hide = true)]
    #[cfg(unix)]
    ProcessTable,
    #[command(hide = true)]
    #[cfg(unix)]
    RunnerSeed {
        #[arg(long)]
        output: PathBuf,
    },
    /// Run the existing debug/release, CLI, renamed consumer and native ABI checks.
    Check {
        #[arg(long)]
        skip_odin: bool,
        #[arg(short = 'n', long)]
        dry_run: bool,
    },
    /// Build the workspace offline with its lockfile; honors CARGO_TARGET_DIR.
    Build(Build),
    /// Build and qualify a private exact-artifact package; never publishes it.
    Package(package::Options),
    /// Remove normal/nested Cargo caches; keeps saved proofs and target/xtask.
    Clean {
        /// Also remove saved root-target qualification outputs; keeps target/xtask.
        #[arg(long)]
        proofs: bool,
        #[arg(short = 'n', long)]
        dry_run: bool,
    },
}

#[derive(Args, Debug)]
struct Build {
    #[arg(short = 'r', long)]
    release: bool,
    #[arg(
        short = 'F',
        long,
        value_name = "LIST",
        conflicts_with = "all_features"
    )]
    features: Option<String>,
    #[arg(long)]
    all_features: bool,
    #[arg(long, value_name = "TRIPLE")]
    target: Option<String>,
}
impl Build {
    fn command(self) -> Vec<OsString> {
        let mut out = cmd(["cargo", "build", "--offline", "--locked", "--workspace"]);
        if self.release {
            out.push(path("--release"));
        }
        if let Some(features) = self.features {
            out.extend([path("--features"), path(features)]);
        }
        if self.all_features {
            out.push(path("--all-features"));
        }
        if let Some(target) = self.target {
            out.extend([path("--target"), path(target)]);
        }
        out
    }
}

fn main() {
    let cli = Cli::parse();
    if let Err(error) = execute(cli) {
        eprintln!("xtask: {error:#}");
        std::process::exit(1);
    }
}

fn execute(cli: Cli) -> Result<()> {
    #[cfg(target_os = "linux")]
    if let Task::QuotaGuest(options) = cli.task {
        return quota_guest::run(options);
    }
    let root = dunce::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap())?;
    let mut run = Run::new(root.clone());
    match cli.task {
        #[cfg(unix)]
        Task::ProofSet(options) => proof_set::run(&run.root, options),
        #[cfg(unix)]
        Task::Resource(options) => resource_campaign::run(&run, options),
        #[cfg(unix)]
        Task::ResourceVerify {
            profile,
            directory,
            evidence_sha256,
        } => resource_campaign::run_verify(&directory, &evidence_sha256, profile),
        #[cfg(unix)]
        Task::StudyPeerSoak(options) => study_soak::run(&run, options),
        #[cfg(unix)]
        Task::SnapshotMonth(options) => snapshot_month::run(&run, options),
        #[cfg(unix)]
        Task::HelperControls(options) => helper_controls::run(&run, options),
        #[cfg(any(unix, windows))]
        Task::StudyCliUpgrade(options) => study_upgrade::run(&run, options),
        #[cfg(unix)]
        Task::MonthlyWorkload(options) => monthly_workload::run(&run, options),
        #[cfg(any(unix, windows))]
        Task::ReplicaProgress(options) => replica_progress::run(*options),
        #[cfg(any(unix, windows))]
        Task::SnapshotCliUpgrade(options) => snapshot_upgrade::run(&run, options),
        #[cfg(unix)]
        Task::FollowerBackupRestore(options) => follower_backup::run(&run, options),
        #[cfg(unix)]
        Task::Soak(options) => soak::run(&run, options),
        #[cfg(unix)]
        Task::SoakVerify { directory } => soak::verify(&assurance::absolute(&run.root, &directory)),
        #[cfg(any(unix, windows))]
        Task::Compatibility(options) => compatibility::run(&run, options),
        #[cfg(unix)]
        Task::SqliteBaseline(options) => sqlite_baseline::run(&run, options),
        #[cfg(unix)]
        Task::ResourceProbe(options) => resource_probe::run(&run, options),
        #[cfg(unix)]
        Task::QuotaEnospc(options) => quota_enospc::run(&run, options),
        #[cfg(target_os = "linux")]
        Task::Quota(options) => quota_host::run(&run, options),
        #[cfg(target_os = "linux")]
        Task::QuotaGuest(_) => unreachable!(),
        #[cfg(unix)]
        Task::ArtifactTrace(options) => artifact_trace::run(&run, options),
        #[cfg(unix)]
        Task::Benchmark(options) => benchmark::run(&run, options),
        #[cfg(unix)]
        Task::SerializationScale(options) => serialization_scale::run(&run, options),
        #[cfg(unix)]
        Task::Probe(options) => probe::run(&run, options),
        #[cfg(any(unix, windows))]
        Task::Mutations(options) => mutations::run(&run, options),
        #[cfg(unix)]
        Task::TryMutations(options) => mutations::preview::run(&run, options),
        #[cfg(unix)]
        Task::R1Plan(options) => r1_plan::run(&run, options),
        #[cfg(unix)]
        Task::Qualify(command) => command.run(&run),
        #[cfg(unix)]
        Task::CoverageExecutables(options) => coverage_executables::run(&run, options),
        #[cfg(unix)]
        Task::VerifyCoverage(options) => coverage_verify::run(&run, options),
        #[cfg(unix)]
        Task::CoverageMacros(options) => coverage_verify::macros::run(&run, options),
        #[cfg(unix)]
        Task::Coverage(options) => coverage::run(&run, options),
        #[cfg(unix)]
        Task::CSanitizers(options) => c_sanitizers::run(&run, options),
        #[cfg(unix)]
        Task::Sanitizers(options) => sanitizers::run(&run, options),
        #[cfg(unix)]
        Task::AtomicModel(options) => atomic_model::run(&run, options),
        #[cfg(unix)]
        Task::Fuzz(options) => fuzz::run(&run, options),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        Task::VerifyFuzz { source, evidence } => {
            fuzz::verify_campaign(&mut run, &source, &evidence)
        }
        #[cfg(any(unix, windows))]
        Task::IncidentRecovery(options) => incident_recovery::run(&run, options),
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        Task::VerifyIncident(options) => incident_recovery::verify::run(options),
        #[cfg(any(unix, windows))]
        Task::CoordinatorRecovery(options) => coordinator_recovery::run(&run, options),
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        Task::VerifyCoordinator(options) => coordinator_recovery::verify::run(options),
        Task::AbiSmoke(options) => abi::run(options),
        Task::OdinBindings { check } => odin::run(&root, check),
        Task::WindowsConsumers(options) => toolchain::windows_consumers(&mut run, options),
        #[cfg(windows)]
        Task::WindowsTrace(options) => windows_trace::run(&mut run, options),
        #[cfg(windows)]
        Task::WindowsMsrv(options) => msrv::run(&run, options),
        #[cfg(target_os = "linux")]
        Task::LinuxMsrv(options) => msrv::run(&run, options),
        #[cfg(target_os = "macos")]
        Task::MacosMsrv(options) => msrv::run(&run, options),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        Task::VerifyDelivery(options) => delivery_matrix::run(&mut run, options),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        Task::VerifyDeliveryLane(options) => delivery_matrix::run_lane(&mut run, options),
        #[cfg(windows)]
        Task::WindowsFaults(options) => windows_trace::run_faults(&mut run, options),
        #[cfg(windows)]
        Task::WindowsDiskFull(options) => windows_trace::run_disk_full(&mut run, options),
        #[cfg(windows)]
        Task::WindowsQuota(options) => windows_quota::run(&run, options),
        #[cfg(windows)]
        Task::WindowsMaintenanceSpace(options) => maintenance_space::run(&run, options),
        #[cfg(target_os = "macos")]
        Task::MacosMaintenanceSpace(options) => maintenance_space::run(&run, options),
        #[cfg(unix)]
        Task::Faults { task } => faults::run(&run, task),
        #[cfg(unix)]
        Task::Supervise => supervise::cli(),
        #[cfg(unix)]
        Task::ProcessTable => supervise::table_cli(),
        #[cfg(unix)]
        Task::RunnerSeed { output } => faults::stage_runner(&root, &output),
        Task::Check { skip_odin, dry_run } => {
            check::run(&mut run, Platform::host()?, skip_odin, dry_run)
        }
        Task::Build(build) => run.status(&build.command()),
        Task::Package(options) => package::run(&mut run, options),
        Task::Clean { proofs, dry_run } => {
            let tracked = run.capture(&cmd(["git", "ls-files", "-z"]))?;
            clean::run(
                &root,
                &tracked,
                proofs,
                dry_run,
                &dunce::canonicalize(env::current_exe()?)?,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_rejects_ambiguous_or_extra_commands() {
        for args in [
            vec!["--features"],
            vec!["--release", "--release"],
            vec!["--features", "x", "--all-features"],
            vec!["publish"],
            vec!["--target", "--release"],
        ] {
            assert!(Cli::try_parse_from(["xtask", "build"].into_iter().chain(args)).is_err());
        }
        let cli = Cli::try_parse_from([
            "xtask",
            "build",
            "--release",
            "--features",
            "crdt,replication",
        ])
        .unwrap();
        let Task::Build(build) = cli.task else {
            panic!("build task")
        };
        assert_eq!(
            build.command(),
            cmd([
                "cargo",
                "build",
                "--offline",
                "--locked",
                "--workspace",
                "--release",
                "--features",
                "crdt,replication"
            ])
        );
    }
    #[test]
    fn command_help_and_constraints_are_generated_by_clap() {
        use clap::{CommandFactory, error::ErrorKind};
        Cli::command().debug_assert();
        for task in ["check", "build", "package", "clean"] {
            assert_eq!(
                Cli::try_parse_from(["xtask", task, "--help"])
                    .err()
                    .unwrap()
                    .kind(),
                ErrorKind::DisplayHelp
            );
        }
        assert!(Cli::try_parse_from(["xtask", "publish"]).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn native_fault_cli_preserves_source_output_and_help() {
        let cli = Cli::try_parse_from([
            "xtask", "faults", "native", "--source", "HEAD", "--output", "new",
        ])
        .unwrap();
        let Task::Faults {
            task: faults::Task::Native(_),
        } = cli.task
        else {
            panic!("native task")
        };
        use clap::error::ErrorKind;
        assert_eq!(
            Cli::try_parse_from(["xtask", "faults", "native", "--help"])
                .err()
                .unwrap()
                .kind(),
            ErrorKind::DisplayHelp
        );
    }
}
