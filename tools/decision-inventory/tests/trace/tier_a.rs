//! Replay individual changes against exact unit tests in a disposable checkout.
//! This is separate from source observations and the ordinary mutation registry.
use super::scope::{Scope, host, quota_module, scope};
use super::{Edits, TARGETS, copy_replay_sources, span};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use syn::visit::Visit;

#[path = "arm_value.rs"]
mod arm_value;
#[path = "changed.rs"]
mod changed;
#[path = "costs.rs"]
mod costs;
#[path = "diagnostics.rs"]
mod diagnostics;
#[path = "flow_binding.rs"]
pub(super) mod flow_binding;
#[path = "loop_binding.rs"]
pub(super) mod loop_binding;
#[path = "loops.rs"]
mod loops;
#[path = "probe_guards.rs"]
mod probe_guards;
#[path = "propagation.rs"]
mod propagation;
#[path = "redirect.rs"]
mod redirect;
#[path = "supervisor_clock.rs"]
mod supervisor_clock;

fn profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

const LEDGER: &str = "docs/decisions/tooling-observed-tier-a.md";

// A reviewed binding fixes the exact witnesses. A different first thread in
// the next parallel trace must never replace the reviewed assertion.
fn required(r: &Value) -> Option<Vec<(&str, &str)>> {
    bindings(r, LEDGER)
}
fn bindings<'a>(r: &'a Value, ledger: &str) -> Option<Vec<(&'a str, &'a str)>> {
    if !scope().includes(r) {
        return None;
    }
    let mut rows = r["historical_rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["reference"] == ledger);
    let row = rows.next()?;
    assert!(rows.next().is_none());
    assert_eq!(row["status"], "E");
    let text = row["row"].as_str().unwrap().strip_suffix(" |").unwrap();
    let evidence = text.rsplit_once(" | ").unwrap().1;
    let controls = evidence
        .split(", ")
        .map(|field| field.split_once('=').unwrap())
        .collect();
    Some(controls)
}

// Stay inside unit fixtures. No operational drivers, native administration,
// supervisor lifecycle, database FFI, or live deployment commands.
fn local_fixture(name: &str) -> bool {
    name.split("::").any(|s| {
        matches!(
            s,
            "tests_planning" | "tests_workloads" | "tests_artifacts" | "tests_local"
        )
    })
}

// Prefer the small deterministic fixtures. Preserve all original leads,
// then add a bounded sample of other witnesses for the same decision.
fn leads(obs: &Value, id: &str, code: Option<&str>) -> Vec<String> {
    let mut tests = BTreeSet::new();
    if let Some(groups) = obs["witnesses"][id].as_object() {
        for (key, items) in groups {
            if code.is_some_and(|c| c != key) {
                continue;
            }
            for t in items.as_array().unwrap() {
                let t = t.as_str().unwrap();
                tests.insert((!local_fixture(t), t));
            }
        }
    }
    tests.into_iter().map(|(_, s)| s.to_owned()).collect()
}

// Only discovery can choose another witness. Each attempt restarts the
// entire contract, including its baseline controls, in a fresh process per
// trial. Never assemble one passing row from parts of different attempts.
fn witness(
    case: &Case,
    complete: fn(&Value) -> bool,
    mut attempt: impl FnMut(&str) -> Value,
) -> Value {
    assert!(!case.tests.is_empty());
    if case.required {
        assert_eq!(case.tests.len(), 1);
    }
    let mut first = None;
    for test in &case.tests {
        let row = attempt(test);
        if complete(&row) {
            return row;
        }
        println!("incomplete witness {row}");
        first.get_or_insert(row);
    }
    first.unwrap()
}

#[test]
fn witness_search_keeps_one_contract_and_stops_at_the_first_full_result() {
    let mut c = Case {
        site: 0,
        slot: 0,
        tests: vec!["a".into(), "b".into(), "c".into()],
        change: "loop",
        required: false,
    };
    let ok = |r: &Value| r["outcomes"] == json!([true, true]);
    let mut calls = vec![];
    let chosen = witness(&c, ok, |t| {
        calls.push(t.to_owned());
        json!({"test": t, "outcomes":[t=="b",true]})
    });
    assert_eq!(calls, ["a", "b"]);
    assert_eq!(chosen["test"], "b");
    let incomplete = witness(&c, ok, |t| json!({"test": t,"outcomes":[t=="a", t!="a"]}));
    assert_eq!(incomplete["test"], "a");
    assert!(!ok(&incomplete));
    c.required = true;
    assert!(
        std::panic::catch_unwind(|| witness(&c, ok, |_| json!({"outcomes":[true,true]}))).is_err()
    );
}

const RESOURCE: &str = "tools/resource-envelope/src/";

// After writer.join() and stop.store(), the original error is either
// resumed or suppressed. No control changes a join, stop or barrier.
fn writer_error(d: &Value) -> bool {
    d["location"]["file"] == "tools/soak/src/main.rs"
        && d["location"]["line"] == 244
        && d["owner"] == "main"
        && matches!(
            (d["kind"].as_str(), d["conditions"][0]["source"].as_str()),
            (Some("if"), Some("let Err(panic) = result")) | (Some("pattern_test"), Some("result"))
        )
}

// Keep raw memory checks and worker synchronization intact in all families.
fn protected_region(d: &Value) -> bool {
    let loc = &d["location"];
    let line = loc["line"].as_u64().unwrap();
    match loc["file"].as_str().unwrap() {
        "probe/rust/src/lib.rs" => protected_probe_site(d),
        // Exercise the CLI switches without omitting a worker join.
        "tools/atomic-model/src/main.rs" => d["kind"] == "for_iteration",
        "tools/soak/src/main.rs" => (194..=251).contains(&line) && !writer_error(d),
        "tools/resource-envelope/src/compound.rs" => matches!(line,823..=846 | 884..=889),
        _ => false,
    }
}

fn eligible(target: &str, file: &str, owner: &str, test: &str) -> bool {
    // This test re-executes the test binary. A mutation in the child is
    // invisible in the parent transcript and cannot identify its assertion.
    if test == "assurance::tests::cancellation_between_commands_stays_latched_through_retirement" {
        return false;
    }
    if !test.contains("::") {
        return false;
    }
    if file == "fuzz/src/foreign.rs" {
        return target == super::FUZZ
            && owner == "ffi_ops"
            && test == "foreign::tests_local::owner_lifecycle_and_exact_operation_trace";
    }
    // A redirected collision arm can produce a guard without a directory.
    // Only fixtures that virtualize *both* acquisition and drop may run it.
    if file == "fuzz/src/snapshot.rs" && owner == "new" {
        return target == super::FUZZ
            && matches!(
                test,
                "snapshot::tests_local::only_a_name_collision_allows_a_retry"
                    | "snapshot::tests_local::denied_creation_returns_no_directory_to_retire"
            );
    }
    if file == "tests/support/mod.rs" {
        return target == super::FUZZ
            && owner == "read"
            && test
                == "values::support::tests_local::logical_reader_returns_all_eight_exact_variants";
    }
    if file == super::REPLACEMENT {
        return target == super::FUZZ
            && owner == "publish"
            && test
                == "namespace::replacement::tests::namespace_publication_stops_at_each_failed_barrier";
    }
    if file == "tests/support/allocator.rs" {
        return target == "weekend-resource-envelope::weekend-compound-resource"
            && owner == "check"
            && test == "allocator::tests_local::safe_request_table";
    }
    if file == "tools/quota/windows_identity.rs" {
        return cfg!(unix)
            && matches!(
                (target, test),
                (
                    "xtask::xtask",
                    "windows_quota::identity::tests_local::offline_identity"
                ) | (
                    "weekend-resource-envelope::weekend-compound-resource",
                    "space::quota_token::identity::tests_local::offline_identity"
                )
            );
    }
    if file == "tools/sqlite-baseline/src/arrivals.rs" && owner == "begin" {
        match target {
            "xtask::xtask"
                if test
                    == "sqlite_baseline::arrivals::tests_local::delays_only_before_the_deadline" =>
            {
                return true;
            }
            "weekend-sqlite-baseline::sqlite-comparator"
            | "weekend-sqlite-baseline::weekend-sqlite-baseline"
                if test == "arrivals::tests_local::delays_only_before_the_deadline" =>
            {
                return true;
            }
            _ => {}
        }
    }
    match target {
        "weekend-atomic-model::weekend-atomic-model" => {
            if owner == "main" {
                return file == "tools/atomic-model/src/main.rs"
                    && matches!(
                        test,
                        "tests_local::shared_release"
                            | "tests_local::dispatch_rollback_control"
                            | "tests_local::dispatch_handle_mode"
                            | "tests_local::dispatch_reservation_control"
                            | "tests_local::dispatch_unknown_mode"
                            | "tests_local::relaxed_release_fails_visibility_check"
                    );
            }
            if owner == "check" {
                return file == "tools/atomic-model/src/ffi.rs"
                    && test == "ffi::tests_local::refund_and_release_after_quiescence";
            }
            test.split("::").any(|part| part == "tests_local")
                && matches!(
                    (file, owner),
                    ("tools/atomic-model/src/main.rs", "drop_owner")
                        | ("tools/atomic-model/src/ffi.rs", "reserve")
                )
        }
        "weekend-atomic-model::budget" => {
            test.starts_with("tests_local::")
                && file == "tools/atomic-model/src/budget.rs"
                && (matches!(owner, "admit" | "usage")
                    || (owner == "main" && test == "tests_local::competing_reservations"))
        }
        "weekend-replicate::live_month" => {
            (file == "apps/weekend-replicate/examples/live_month.rs"
                && owner == "main"
                && test == "tests_local::entry_records_the_native_error_and_only_then_exits")
                || file == "apps/weekend-replicate/examples/live_month/native.rs"
                    && test.starts_with("native::tests_local::")
        }
        "weekend-db::native_quota" => {
            file == "tools/quota/fixture.rs" && test.starts_with("p::tests_local::")
        }
        "weekend-db::native_faults" => {
            file == "examples/native_faults.rs"
                && matches!(owner, "fill" | "run")
                && test.starts_with("sim::tests_local::")
        }
        "weekend-db::storage_lifecycle" => {
            file == "examples/storage_lifecycle.rs"
                && owner == "main::verify"
                && test == "tests_local::current_and_retained_payloads"
        }
        "weekend-db::recovery_scale" => {
            file == "examples/recovery_scale.rs"
                && test == "tests_local::scaling_reopens_each_shape"
        }
        "private-rust-consumer::private-rust-consumer" => {
            file == "examples/rust_package/src/main.rs"
                && owner == "main"
                && test == "tests_local::consumer_round_trip"
        }
        "monthly-workload::monthly-workload" => {
            (file == "tools/monthly_workload.rs" && test.starts_with("tests_local::"))
                || (file == "examples/support/study.rs"
                    && owner == "resolve_goal"
                    && test == "tests_local::review_checks_the_goal_before_writing")
        }
        "weekend-serialization-scale::cache-forks" => {
            file == "tools/serialization-scale/examples/cache-forks.rs"
                && test.starts_with("tests_local::")
        }
        "weekend-native-soak::weekend-native-soak" => {
            if test.starts_with("tests_local::") {
                return file == "tools/soak/src/main.rs"
                    && matches!(
                        owner,
                        "payload"
                            | "read_record"
                            | "record"
                            | "verify"
                            | "verify_rows"
                            | "main"
                            | "check_refusal"
                    );
            }
            file == "tools/soak/src/main.rs"
                && test.starts_with("tests::")
                && matches!(
                    owner,
                    "expected" | "payload" | "record" | "read_record" | "pair" | "verify_rows"
                )
        }
        "weekend-serialization-scale::weekend-serialization-scale" => {
            file == "tools/serialization-scale/src/main.rs" && test.starts_with("tests_local::")
        }
        "weekend-db::typed" => {
            file == "examples/support/users.rs"
                && (test.starts_with("tests_local::") || test.starts_with("users::tests_local::"))
        }
        "weekend-probe::weekend_probe" => {
            // The read fixtures may only reject a successful handle or
            // type binding. The site filter below excludes every other
            // read operation, including buffer size and pointer checks.
            if owner == "wp_read_bytes" {
                return file == "probe/rust/src/lib.rs"
                    && matches!(
                        test,
                        "tests_local::read_sizes_busy_close_and_release_obey_the_handle_contract"
                            | "tests_local::empty_keys_and_empty_bytes_have_distinct_null_and_length_rules"
                    );
            }
            file == "probe/rust/src/lib.rs"
                && test.starts_with("tests_local::")
                && matches!(
                    owner,
                    "wp_clone"
                        | "wp_map_set"
                        | "wp_map_get"
                        | "wp_make"
                        | "wp_list_get"
                        | "wp_list_push"
                )
        }
        "weekend-db::study_progress" | "weekend-db::crdt_policy_migration" => {
            if target == "weekend-db::study_progress" && file == "examples/support/study.rs" {
                return test == "tests_local::review_rejects_stale_goal";
            }
            if target == "weekend-db::crdt_policy_migration" && test.starts_with("tests_handoff::")
            {
                return matches!(
                    file,
                    "examples/crdt_policy_migration.rs" | "examples/support/study.rs"
                ) && owner != "exchange";
            }
            file == format!(
                "examples/{}.rs",
                target.strip_prefix("weekend-db::").unwrap()
            ) && owner != "exchange"
                && test == "tests_local::convergence_scenario"
        }
        super::BUILD_DRIVER => {
            file == "tools/resource-envelope/build.rs"
                && owner == "main"
                && test == "archived::legacy_hook_only_for_the_archived_source"
        }
        "weekend-resource-envelope::weekend-compound-resource"
        | "weekend-resource-envelope::weekend-resource-envelope" => {
            file.starts_with(RESOURCE) && test.split("::").any(|part| part == "tests_local")
        }
        "weekend-decision-inventory::weekend-decision-inventory" => {
            file.starts_with("tools/decision-inventory/src/")
        }
        "weekend-db-fuzz::weekend_db_fuzz" => {
            (file.starts_with("fuzz/src/") && !file.ends_with("/foreign.rs"))
                || (file == super::PEER_PROTOCOL && test.starts_with("peer::tests_local::"))
                || (file.starts_with(super::DERIVES) && test.starts_with("derive::"))
                || (file.starts_with(super::COORD) && test.starts_with("coordinator::protocol::"))
                || (file == "apps/write-coordinator/src/native/sequenced.rs"
                    && test
                        == "coordinator::tests_local::an_older_command_retires_after_two_distinct_receipts")
                || (file == "examples/support/study.rs"
                    && owner == "resolve_goal"
                    && test == "peer::tests_local::review_checks_the_goal_before_writing")
        }
        "typed-renamed-consumer::typed-renamed-consumer" => {
            file == "crates/weekend-db-typed/tests/renamed/src/main.rs"
                && test == "tests_local::renamed_unique_lookup"
        }
        "incident-recovery-consumer::incident-recovery-consumer" => {
            file == "tools/incident-recovery/src/main.rs" && test.starts_with("tests_local::")
        }
        "replica-progress-fixture::replica-progress-fixture" => {
            file == "tools/replica-progress-fixture/src/main.rs"
                && matches!(
                    test,
                    "tests_local::current_and_retained_rows"
                        | "tests_local::all_commands_have_distinct_effects"
                )
        }
        "weekend-sqlite-baseline::weekend-sqlite-baseline" => {
            file == "tools/sqlite-baseline/src/main.rs"
                && test == "sim::exact_history_and_samples_with_and_without_pacing"
        }
        "weekend-sqlite-baseline::sqlite-comparator" => {
            // query_map borrows a temporary Statement through a chain of ? calls.
            owner != "items"
                && file.starts_with("tools/sqlite-baseline/src/")
                && (test.starts_with("tests::")
                    || (matches!(
                        file,
                        "tools/sqlite-baseline/src/sqlite.rs"
                            | "tools/sqlite-baseline/src/workload.rs"
                    ) && test.starts_with("tests_local::sqlite_"))
                    || (file != "tools/sqlite-baseline/src/arrivals.rs"
                        && test == "sim::exact_history_and_samples_with_and_without_pacing"))
        }
        "xtask::xtask" => {
            if cfg!(unix) && file == "xtask/src/main.rs" && matches!(owner, "main" | "execute") {
                return test == "tests_local::dry_run_dispatch_reports_only_failed_commands";
            }
            if file == "tools/sqlite-baseline/src/workload.rs" {
                return owner == "expected"
                    && test
                        == "sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values";
            }
            if file == "xtask/src/main.rs"
                && owner == "command"
                && test == "tests_local::build_command_keeps_requested_flags_and_order"
            {
                return true;
            }
            let Some(module) = file
                .strip_prefix("xtask/src/")
                .and_then(|n| n.split(['/', '.']).next())
            else {
                return false;
            };
            // A #[path] file can have a different module name in libtest.
            let fixture_module = match file {
                "xtask/src/snapshot_upgrade_linux.rs" => "snapshot_upgrade::linux",
                "xtask/src/mutations_windows.rs" => "mutations::windows",
                "xtask/src/windows_faults.rs" => "windows_trace::faults",
                "xtask/src/apfs_exhaustion.rs" => "faults::apfs_exhaustion",
                _ => module,
            };
            // Quota replays only call local fixtures and explicitly reviewed
            // unit tests. Never launch an administrative command or a guest.
            if let Some(name) = quota_module(file) {
                if owner == "enospc_worker" {
                    return file == "xtask/src/quota_host.rs"
                        && test
                            == "quota_host::tests_local::offline_tmpfs_worker_rechecks_source_and_guest_after_partial_writes";
                }
                if file == "xtask/src/quota_writeback.rs"
                    && test.starts_with("quota_host::tests_local::offline_mapped_")
                {
                    return true;
                }
                if owner == "run" {
                    return matches!(file, "xtask/src/quota_guest.rs" | "xtask/src/quota_host.rs")
                        && test.starts_with(&format!("{name}::tests_local::offline_"));
                }
                return test
                    != "quota_host::tests::existing_and_dangling_outputs_reject_before_external_admission"
                    && (test.starts_with(&format!("{name}::tests_local::"))
                        || test.starts_with(&format!("{name}::tests::")));
            }
            if file == "xtask/src/maintenance_space.rs"
                && matches!(
                    owner,
                    "bounded_fill" | "bounded_fill_with_sync" | "free_space"
                )
            {
                return owner == "bounded_fill_with_sync"
                    && test
                        .starts_with("maintenance_space::native::tests_local::offline_ballast_");
            }
            if file == "xtask/src/supervise.rs" {
                if matches!(owner, "exited" | "signal" | "new" | "drop") {
                    return test
                        == "supervise::unix::tests_local::offline_signal_registration_and_status";
                }
                if test.starts_with("supervise::tests_local::offline_cli_") {
                    return matches!(owner, "cli" | "table_cli" | "write_response");
                }
                if test.starts_with("supervise::unix::tests_local::") {
                    return matches!(
                        owner,
                        "run_controlled"
                            | "probe"
                            | "drain"
                            | "table"
                            | "add_group_member"
                            | "group_rss"
                            | "proc_stats"
                            | "proc_identity"
                            | "journal"
                            | "descendants"
                            | "retire"
                            | "execute_with"
                            | "rss"
                    );
                }
                if matches!(owner, "success" | "exited_with_error" | "stopped_cleanly") {
                    return test
                        == "supervise::tests_local::classification_requires_the_matching_exit_and_complete_retirement";
                }
                // Outside the transcript, only the in-memory ancestry fixture. Never change
                // process creation, signalling or cleanup under a live child.
                return owner == "descendants"
                    && test
                        == "supervise::unix::controls::discovery_walks_known_ancestors_and_never_reuses_a_reaped_root_pid";
            }
            if file == "xtask/src/macos_volume.rs"
                && test.starts_with("faults::apfs_exhaustion::tests_local::offline_")
            {
                return true;
            }
            if file == "xtask/src/windows_faults.rs"
                && test.starts_with("windows_trace::tests_artifacts::offline_")
            {
                return true;
            }
            if file == "xtask/src/probe.rs"
                && test
                    == "probe::tests_matrix::offline_probe_binds_both_profiles_and_requires_each_expected_failure"
            {
                return true;
            }
            if file == "xtask/src/check.rs"
                && test == "check::tests::baseline_python_command_plans_are_preserved"
            {
                return true;
            }
            if local_fixture(test)
                && (test.starts_with(&format!("{fixture_module}::"))
                    || (file == "xtask/src/mutations/receipt.rs"
                        && owner == "source"
                        && test.starts_with("r1_plan::qualify::"))
                    || (module == "delivered_faults"
                        && test.starts_with("faults::tests_workloads::")
                        && matches!(owner, "package" | "self_check" | "phase_controls"))
                    || (module == "mutations"
                        && test.contains("::tests_planning::")
                        && matches!(
                            owner,
                            "parse_inventory" | "test_verdict" | "replay" | "test" | "check"
                        ))
                    || (module == "mutations"
                        && test
                            == "r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning"
                        && matches!(owner, "run_worker" | "campaign")))
            {
                return true;
            }
            let scoped = matches!(
                (module, owner),
                ("artifact_trace", "clean_env" | "cleanup_commands")
                    | (
                        "assurance",
                        "record" | "request" | "finish" | "save" | "command_exit"
                    )
                    | ("clean", "plan" | "no_symlinks")
                    | ("coordinator_recovery", "regular" | "artifacts" | "validate")
                    | ("faults", "inventory" | "observes_library" | "cleanup_with")
                    | (
                        "package",
                        "library_feature_mask" | "identifiers" | "verify_exports"
                    )
                    | ("probe", "labels" | "duplicate_result")
                    | (
                        "resource_campaign",
                        "name"
                            | "breadth_mode"
                            | "check_proof"
                            | "check_compound_runs"
                            | "rows"
                            | "process_evidence"
                    )
                    | (
                        "helper_controls",
                        "bounded_text"
                            | "regular"
                            | "integration_registry"
                            | "test_list"
                            | "validate_with_filtered"
                    )
                    | ("macos_volume", "whole_disk" | "owned_disk" | "disk")
                    | ("snapshot_month", "number" | "observations")
                    | ("snapshot_upgrade", "from_build")
                    | ("study_upgrade", "verify_copy")
            );
            (scoped
                || matches!(
                    module,
                    "benchmark"
                        | "compatibility"
                        | "coverage"
                        | "coverage_executables"
                        | "coverage_verify"
                        | "delivery"
                        | "delivery_matrix"
                        | "fuzz"
                        | "instrumentation"
                        | "mutations"
                        | "mutations_windows"
                        | "notices"
                        | "proof_set"
                        | "r1_plan"
                        | "replica_progress"
                        | "resource_oracle"
                        | "resource_probe"
                        | "rust_source"
                        | "serialization_scale"
                        | "soak"
                        | "sqlite_baseline"
                        | "toolchain"
                        | "trace_model"
                        | "windows_trace"
                        | "windows_receipt"
                ))
                && test.starts_with(&format!("{fixture_module}::"))
        }
        _ => false,
    }
}

#[derive(Debug)]
struct Case {
    site: usize,
    slot: usize,
    tests: Vec<String>,
    change: &'static str,
    required: bool,
}

// One selector per process. Discovery may try alternative occurrences.
// A pin must name exactly one of the selectors allowed for its operand.
fn operators(first: &str, width: usize) -> impl Iterator<Item = &str> {
    let alternatives: &[&str] = match first {
        // Two-arm matches have the same successor and predecessor.
        "redirect" if width >= 3 => &["previous"],
        "invert" => &[
            "transition",
            "second",
            "third",
            "fourth",
            "fifth",
            "sixth",
            "seventh",
            "eighth",
            "ninth",
            "tenth",
            "eleventh",
            "twelfth",
        ],
        "gate" => &[
            "second-gate",
            "third-gate",
            "fourth-gate",
            "fifth-gate",
            "sixth-gate",
            "seventh-gate",
            "eighth-gate",
        ],
        _ => &[],
    };
    std::iter::once(first).chain(alternatives.iter().copied())
}

fn selector(change: &str, slot: usize) -> usize {
    let shift = usize::BITS - 4;
    assert!(slot < 1 << shift);
    let tag = match change {
        // Preserve the original two selectors in the high bits.
        "transition" => 8,
        "previous" => 9,
        "second" | "second-gate" => 4,
        "third" | "third-gate" => 5,
        "fourth" | "fourth-gate" => 6,
        "fifth" | "fifth-gate" => 1,
        "sixth" | "sixth-gate" => 2,
        "seventh" | "seventh-gate" => 3,
        "eighth" | "eighth-gate" => 7,
        "ninth" => 10,
        "tenth" => 11,
        "eleventh" => 12,
        "twelfth" => 13,
        _ => 0,
    };
    slot | (tag << shift)
}

const ASSERTION_WITNESSES: usize = 8;

// A test covering a decision can still short-circuit before the selected
// operand. Rank direct witnesses before masked ones, keeping the old leads
// as fallbacks for paths that returned before recording a complete row.
fn operand_tests(
    obs: &Value,
    id: &str,
    slot: usize,
    width: usize,
    gate: bool,
    original: &BTreeSet<String>,
    allowed: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut inputs = BTreeMap::<&str, u32>::new();
    for (code, names) in obs["witnesses"][id].as_object().unwrap() {
        let code = code.parse::<u32>().unwrap();
        let atom = if width == 1 {
            code + 1
        } else {
            (code >> (2 * slot + 1)) & 3
        };
        if atom == 0 || (gate && atom != 2) {
            continue;
        }
        for name in names.as_array().unwrap() {
            let name = name.as_str().unwrap();
            if allowed(name) {
                *inputs.entry(name).or_default() |= atom;
            }
        }
    }
    let mut ranked = inputs.into_iter().collect::<Vec<_>>();
    ranked.sort_by_key(|(name, mask)| (*mask != 3, !local_fixture(name)));
    let mut tests = ranked
        .into_iter()
        .take(ASSERTION_WITNESSES)
        .map(|(name, _)| name.to_owned())
        .collect::<Vec<_>>();
    for test in original {
        if !tests.contains(test) {
            tests.push(test.clone());
        }
    }
    tests
}

#[test]
fn prefer_evaluated_operands_without_dropping_earlier_leads() {
    let obs = json!({"witnesses":{"id":{"2":["a"],"12":["b","c","blocked"],"21":["c","blocked"]}}});
    let original = BTreeSet::from(["a".to_owned(), "b".to_owned()]);
    for gate in [true, false] {
        let tests = operand_tests(&obs, "id", 1, 2, gate, &original, |t| t != "blocked");
        assert_eq!(
            tests,
            if gate {
                ["c", "a", "b"]
            } else {
                ["c", "b", "a"]
            }
        );
    }
}

fn binding_operand(input: &Value) -> bool {
    input["source"]
        .as_str()
        .is_some_and(|s| s.trim_start().starts_with("let "))
}
fn single_binding(d: &Value) -> bool {
    d["conditions"].as_array().is_some_and(|inputs| {
        inputs.len() == 1
            && inputs[0]["source"]
                .as_str()
                .is_some_and(|s| s.trim_start().starts_with("let "))
    })
}

fn platform_witness(d: &Value) -> Option<&'static str> {
    if d["target"] == "weekend-resource-envelope::weekend-compound-resource"
        && d["location"]["file"] == "tools/resource-envelope/src/compound.rs"
        && d["owner"] == "faults"
        && d["location"]["line"] == 864
        && d["kind"] == "if"
        && d["conditions"][0]["source"] == r#"name == "allocation""#
    {
        return Some("tiny_faults::tests_local::archived_caller_arms_only_the_allocation_commit");
    }
    if d["target"] == super::FUZZ
        && d["location"]["file"] == "fuzz/src/crash.rs"
        && d["owner"] == "commit_crash"
        && d["location"]["line"] == 322
        && d["kind"] == "let_else"
    {
        return Some(
            "crash::tests_local::barrier_count_requires_three_syncs_before_fault_selection",
        );
    }
    if d["target"] == "xtask::xtask"
        && d["location"]["file"] == "xtask/src/main.rs"
        && d["owner"] == "execute"
        && d["location"]["line"] == 400
        && matches!(d["kind"].as_str(), Some("if" | "pattern_test"))
    {
        return Some("tests_local::offline_guest_dispatch_returns_before_normal_commands");
    }
    if d["target"] == "xtask::xtask"
        && d["location"]["file"] == "xtask/src/supervise.rs"
        && d["owner"] == "execute_with"
        && matches!(d["location"]["line"].as_u64(), Some(979 | 982 | 987))
    {
        return Some(
            "supervise::unix::tests_local::setup_transcript_preserves_session_and_limit_order",
        );
    }
    if d["target"] != "xtask::xtask"
        || d["kind"] != "if"
        || !matches!(
            d["conditions"][0]["source"].as_str()?,
            r#"cfg!(target_os = "linux")"# | r#"cfg!(target_os = "macos")"#
        )
    {
        return None;
    }
    match (d["location"]["file"].as_str()?, d["owner"].as_str()?) {
        ("xtask/src/resource_campaign.rs", "worker") => Some(
            "resource_campaign::reply::tests_local::offline_worker_selects_filesystem_and_linker_flags",
        ),
        ("xtask/src/study_upgrade.rs", "worker") => {
            Some("study_upgrade::tests_local::offline_worker_selects_the_filesystem_command")
        }
        ("xtask/src/serialization_scale.rs", "workload") => Some(
            "serialization_scale::tests_workloads::offline_worker_selects_the_filesystem_command",
        ),
        _ => None,
    }
}

fn native_witness(d: &Value) -> Option<&'static str> {
    if d["target"] != "xtask::xtask" {
        return None;
    }
    let file = d["location"]["file"].as_str()?;
    let owner = d["owner"].as_str()?;
    match (file, owner, d["kind"].as_str()?) {
        ("xtask/src/maintenance_space.rs", "errno", "match") => {
            Some("maintenance_space::error_codes_distinguish_capacity_and_individual_quota")
        }
        ("xtask/src/windows_volume.rs", "bytes", "match") => {
            Some("windows_volume::capacity_selects_exact_append_and_maintenance_image_sizes")
        }
        ("xtask/src/soak.rs", "block_size", "if") => {
            Some("soak::only_an_existing_path_supplies_a_positive_block_size")
        }
        ("xtask/src/faults.rs", "macos_filesystem", "if") => {
            Some("faults::only_an_existing_local_apfs_path_is_admitted")
        }
        ("xtask/src/macos_volume.rs", "stat", "if") => {
            Some("macos_volume::host_statistics_require_a_successful_query")
        }
        ("xtask/src/monthly_workload.rs", "physical_space", "if") => {
            Some("monthly_workload::free_space_requires_a_successful_query")
        }
        ("xtask/src/monthly_workload.rs", "child_max_rss_bytes", "if") => {
            Some("monthly_workload::child_usage_requires_a_successful_query_and_scales_once")
        }
        _ => None,
    }
}

fn pending_writer(d: &Value) -> bool {
    d["target"] == "weekend-resource-envelope::weekend-compound-resource"
        && d["location"]["file"] == "tools/resource-envelope/src/compound.rs"
        && d["location"]["line"] == 839
        && d["owner"] == "faults"
        && d["kind"] == "if"
        && d["conditions"][0]["source"] == "db.requires_recovery()"
}

fn cfg_list(d: &Value) -> bool {
    d["location"]["file"] == "tools/decision-inventory/src/main.rs"
        && d["owner"] == "cfg_value"
        && d["kind"] == "try_propagation"
        && d["conditions"][0]["source"]
            == "list\n                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)\n                .ok()"
}

fn edit(site: usize, d: &Value, e: &mut Edits, has_error: bool) -> Option<(&'static str, usize)> {
    if let Some(op) = super::allocator_inputs::edit(site, d, e) {
        return Some(op);
    }
    if probe_guards::fixture(d).is_some() {
        return Some(probe_guards::edit(site, d, e));
    }
    let inputs = d["conditions"].as_array().unwrap();
    let first = span(&inputs[0]);
    if d["kind"] == "if" && super::sync_inputs::fixture(d).is_some() {
        // Only stop early. A real stop must never be hidden from the reader.
        assert_eq!(inputs[0]["source"], "stop.load(Ordering::Acquire)");
        e.surround(
            first,
            "((".into(),
            &format!(") || crate::__changes::selected({site},0))"),
        );
        return Some(("invert", 1));
    }
    if pending_writer(d) {
        // After the release message only suppress a rejected commit.
        // Never initiate one, change the channels or omit a join.
        e.surround(
            first,
            "(".into(),
            &format!(" && !crate::__changes::selected({site},0))"),
        );
        return Some(("invert", 1));
    }
    if native_witness(d).is_some() {
        assert_eq!(inputs.len(), 1);
        let condition = inputs[0]["source"].as_str().unwrap();
        if condition != r#"cfg!(target_os = "macos")"# {
            assert!(matches!(
                condition,
                "status != 0"
                    | "unsafe { libc::statfs(name.as_ptr(), result.as_mut_ptr()) } != 0"
                    | "unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) } != 0"
            ));
            // Short circuit real failures. Only reject a successful call.
            e.surround(
                first,
                "((".into(),
                &format!(") || crate::__changes::selected({site},0))"),
            );
            return Some(("invert", 1));
        }
    }
    // A visitor's error can borrow from the input. Boolean controls and
    // binding gates operate after decoding and need no 'static error type.
    if d["kind"] == "try_propagation"
        && d["owner"]
            .as_str()
            .unwrap()
            .split("::")
            .any(|s| matches!(s, "visit_map" | "visit_seq"))
    {
        return None;
    }
    match d["kind"].as_str().unwrap() {
        "try_propagation" => {
            if has_error && cfg_list(d) {
                e.surround(
                    first.clone(),
                    format!(
                        "crate::tests_local::previous_args(|| crate::__changes::selected({site},1),"
                    ),
                    ")",
                );
            } else if has_error {
                e.surround(
                    first.clone(),
                    "{use crate::__changes::Accept as _; (&mut crate::__changes::Check(Some("
                        .into(),
                    &format!("))).accept({site})}}"),
                );
            }
            e.surround(
                first,
                "{use crate::__changes::Reject as _; (".into(),
                &format!(" ).reject({site})}}"),
            );
            Some(("reject", 1 + usize::from(has_error)))
        }
        "for_iteration" => {
            e.surround(first, format!("crate::__changes::omit({site},"), ")");
            Some(("omit", 1))
        }
        "if" | "while" if single_binding(d) => {
            e.surround(
                first,
                String::new(),
                &format!(" && !crate::__changes::gate({site},0)"),
            );
            Some(("gate", 1))
        }
        "pattern_test" => {
            // Suppress a successful binding once. Its payload is never forged.
            e.surround(
                first,
                String::new(),
                &format!(" && !crate::__changes::gate({site},0)"),
            );
            Some(("gate", 1))
        }
        "if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or" => {
            for (slot, input) in inputs.iter().enumerate() {
                if binding_operand(input) {
                    e.surround(
                        span(input),
                        String::new(),
                        &format!(" && !crate::__changes::gate({site},{slot})"),
                    );
                    continue;
                }
                e.surround(
                    span(input),
                    format!("crate::__changes::flip({site},{slot},"),
                    ")",
                );
            }
            Some(("invert", inputs.len()))
        }
        _ => None,
    }
}

// Autoref dispatch on an inferred output can force the wrong type.
// Leave ambiguous collection and deserialization outputs to a manual control.
fn supports_accept(d: &Value) -> bool {
    let expr = d["conditions"][0]["source"].as_str().unwrap();
    // The unit-check specialization can otherwise force an inferred
    // FromStr output to (), changing the type of an unmodified operand.
    !["serde_json::from", "toml::from", ".collect", "parse()"]
        .iter()
        .any(|op| expr.contains(op))
}

#[test]
fn unit_acceptance_must_not_constrain_the_decoder_output_type() {
    let allowed = |source: &str| supports_accept(&json!({"conditions":[{"source":source}]}));
    assert!(!allowed("toml::from_str(&fs::read_to_string(path)?)"));
    assert!(!allowed("serde_json::from_slice(bytes)"));
    assert!(allowed("fs::write(path, bytes)"));
}

fn fixture_prefix(target: &str) -> Option<&'static str> {
    match target {
        "typed-renamed-consumer::typed-renamed-consumer" => {
            Some("crates/weekend-db-typed/tests/renamed/src/")
        }
        "incident-recovery-consumer::incident-recovery-consumer" => {
            Some("tools/incident-recovery/src/")
        }
        "replica-progress-fixture::replica-progress-fixture" => {
            Some("tools/replica-progress-fixture/src/")
        }
        "weekend-replicate::live_month" => Some("apps/weekend-replicate/examples/"),
        "monthly-workload::monthly-workload" => Some("tools/monthly_workload.rs"),
        "weekend-serialization-scale::cache-forks" => Some("tools/serialization-scale/examples/"),
        "weekend-native-soak::weekend-native-soak" => Some("tools/soak/src/"),
        "weekend-atomic-model::weekend-atomic-model" | "weekend-atomic-model::budget" => {
            Some("tools/atomic-model/src/")
        }
        "weekend-serialization-scale::weekend-serialization-scale" => {
            Some("tools/serialization-scale/src/")
        }
        "weekend-db::native_quota" => Some("tools/quota/fixture.rs"),
        "private-rust-consumer::private-rust-consumer"
        | "weekend-db::native_faults"
        | "weekend-db::storage_lifecycle"
        | "weekend-db::recovery_scale"
        | "weekend-db::typed"
        | "weekend-db::study_progress"
        | "weekend-db::crdt_policy_migration" => Some("examples/"),
        "weekend-probe::weekend_probe" => Some("probe/rust/src/"),
        "xtask::xtask" => Some("xtask/src/"),
        "weekend-resource-envelope::weekend-compound-resource"
        | "weekend-resource-envelope::weekend-resource-envelope" => Some(RESOURCE),
        super::BUILD_DRIVER => Some("tools/resource-envelope/build.rs"),
        "weekend-decision-inventory::weekend-decision-inventory" => {
            Some("tools/decision-inventory/src/")
        }
        "weekend-sqlite-baseline::sqlite-comparator"
        | "weekend-sqlite-baseline::weekend-sqlite-baseline" => Some("tools/sqlite-baseline/src/"),
        super::FUZZ => Some("fuzz/src/"),
        _ => None,
    }
}

// The same included helper must be available in all three replay families.
fn fixture_module(target: &str, prefix: &str, file: &str) -> bool {
    file.starts_with(prefix)
        || (target == "weekend-resource-envelope::weekend-compound-resource"
            && file == "tests/support/allocator.rs")
        || (cfg!(unix)
            && file == "tools/quota/windows_identity.rs"
            && matches!(
                target,
                "xtask::xtask" | "weekend-resource-envelope::weekend-compound-resource"
            ))
        || (target == super::FUZZ && super::fuzz_include(file))
        || (target == "monthly-workload::monthly-workload" && file == "examples/support/study.rs")
}

fn protected_probe_site(d: &Value) -> bool {
    let inputs = d["conditions"].as_array().unwrap();
    if d["owner"] == "wp_read_bytes" {
        // Only reject a handle or type binding. Any new operation in the
        // reader, including a new let-else, needs a separate review.
        return d["kind"] != "let_else"
            || inputs.len() != 1
            || !matches!(
                inputs[0]["source"].as_str(),
                Some("value.as_ref()" | "&value.node.data")
            );
    }
    inputs
        .iter()
        .any(|c| c["source"].as_str().unwrap().contains("is_null"))
}

#[derive(Clone, Copy)]
struct Focus<'a> {
    open_only: bool,
    names: Option<&'a BTreeSet<String>>,
}
impl Focus<'_> {
    fn prioritize(self, mut tests: Vec<String>) -> Vec<String> {
        if let Some(changes) = self.names {
            tests.sort_by_key(|name| !changes.contains(name));
        }
        tests
    }
}

fn prepare(
    copy: &Path,
    inventory: &Value,
    review: &Value,
    observations: &Value,
    target: &str,
    focus: Focus<'_>,
) -> (Vec<Case>, Vec<(PathBuf, String)>) {
    let mut changes = BTreeMap::<&str, Edits>::new();
    let mut arms = BTreeMap::new();
    let mut cases = vec![];
    for (site, d) in inventory["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let r = &review["records"][site];
        assert_eq!(r["id"], d["id"]);
        let probe_test = probe_guards::fixture(d);
        let stop = (d["kind"] == "if")
            .then(|| super::sync_inputs::fixture(d))
            .flatten();
        if !scope().includes(r)
            || (protected_region(d) && probe_test.is_none() && stop.is_none() && !pending_writer(d))
        {
            continue;
        }
        if d["target"] != target || r["tooling_tier"] != "A" {
            continue;
        }
        if focus.open_only && r["disposition"] != "G" {
            continue;
        }
        let pinned = required(r);
        if pinned.is_none() && r["disposition"] != "G" {
            continue;
        }
        let file = d["location"]["file"].as_str().unwrap();
        let native = stop
            .or_else(|| native_witness(d))
            .or_else(|| platform_witness(d));
        let allowed = |t: &str| {
            if let Some(expected) = super::allocator_inputs::fixture(d) {
                return t == expected;
            }
            if let Some(expected) = native {
                return t == expected;
            }
            if pending_writer(d) {
                return t
                    == "tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes";
            }
            if cfg_list(d) {
                return t == "tests_local::a_malformed_cfg_list_cannot_reuse_prior_arguments";
            }
            if let Some(expected) = probe_test {
                return t == expected;
            }
            if writer_error(d) {
                return t == "tests_local::second_writer_failure_resumes_after_both_commits";
            }
            eligible(target, file, d["owner"].as_str().unwrap(), t)
        };
        let Some(hits) = observations["rows"][d["id"].as_str().unwrap()].as_object() else {
            assert!(pinned.is_none(), "lost observed site {}", d["id"]);
            continue;
        };
        if pinned.is_some() {
            let codes = hits.keys().map(|c| c.parse().unwrap()).collect::<Vec<_>>();
            assert_eq!(super::check::classify(d, &codes), "complete", "{}", d["id"]);
        }
        let id = d["id"].as_str().unwrap();
        // Trials cannot qualify a site that lacks the required natural outcomes.
        // Keep unsupported cases visible in the per-site audit.
        if pinned.is_none() {
            let codes = hits.keys().map(|s| s.parse().unwrap()).collect::<Vec<_>>();
            if super::check::classify(d, &codes) != "complete" {
                continue;
            }
        }
        let tests = focus
            .prioritize(leads(observations, id, None))
            .into_iter()
            .filter(|t| allowed(t))
            .take(ASSERTION_WITNESSES)
            .chain(
                hits.values()
                    .map(|v| v.as_str().unwrap())
                    .filter(|t| allowed(t))
                    .map(str::to_owned),
            )
            .collect::<BTreeSet<_>>();
        if tests.is_empty() && pinned.is_none() {
            continue;
        }
        let edits = changes.entry(file).or_default();
        let control = if d["kind"] == "match" || d["kind"] == "let_else" {
            let index = arms.entry(file).or_insert_with(|| {
                let source = fs::read_to_string(copy.join(file)).unwrap();
                redirect::Index::parse(super::fixture_source(file, &source, inventory))
            });
            index.edit(site, d, edits)
        } else {
            edit(site, d, edits, hits.contains_key("0") && supports_accept(d))
        };
        if let Some((change, width)) = control {
            if let Some(entries) = &pinned {
                assert_eq!(entries.len(), width, "{}", d["id"]);
            }
            for slot in 0..width {
                let change = if change == "invert" && binding_operand(&d["conditions"][slot]) {
                    "gate"
                } else if change == "reject" && slot == 1 {
                    "accept"
                } else {
                    change
                };
                let change = pinned.as_ref().map_or(change, |entries| {
                    operators(change, width)
                        .find(|op| entries[slot].0 == format!("{op}/{slot}"))
                        .unwrap_or_else(|| panic!("unknown operator for {id} slot {slot}"))
                });
                let witnesses = if matches!(change, "redirect" | "previous" | "arm-value") {
                    let mut names = leads(observations, id, Some(&slot.to_string()))
                        .into_iter()
                        .filter(|t| allowed(t))
                        .collect::<Vec<_>>();
                    // Nested ledger tests also visit common syntax. Try the
                    // scanner's own fixtures before truncating that list.
                    if file == "tools/decision-inventory/src/main.rs" {
                        names.sort_by_key(|t| !t.starts_with("tests_local::"));
                    }
                    focus.prioritize(names)
                } else {
                    vec![]
                };
                if matches!(change, "redirect" | "arm-value")
                    && pinned.is_none()
                    && witnesses.is_empty()
                {
                    continue;
                }
                cases.push(Case {
                    site,
                    slot,
                    change,
                    required: pinned.is_some(),
                    tests: if let Some(entries) = &pinned {
                        let (operator, test) = entries[slot];
                        assert_eq!(operator, format!("{change}/{slot}"));
                        assert!(allowed(test));
                        if matches!(change, "redirect" | "previous" | "arm-value") {
                            assert!(
                                witnesses.iter().any(|w| w == test),
                                "lost arm witness {test}"
                            );
                        }
                        vec![test.to_owned()]
                    } else if matches!(change, "redirect" | "arm-value") {
                        witnesses.into_iter().take(ASSERTION_WITNESSES).collect()
                    } else if change == "invert" || (change == "gate" && d["kind"] != "let_else") {
                        operand_tests(
                            observations,
                            id,
                            slot,
                            width,
                            change == "gate",
                            &tests,
                            allowed,
                        )
                    } else {
                        tests.iter().cloned().collect()
                    },
                });
            }
        } else {
            assert!(pinned.is_none(), "unsupported required control {}", d["id"]);
        }
    }
    let mut originals = vec![];
    if !cases.is_empty() {
        let entry = inventory["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["target"] == target)
            .unwrap()["entry"]
            .as_str()
            .unwrap();
        changes.entry(entry).or_default();
        if target == super::FUZZ {
            for &(parent, _) in super::PRIVATE_IMPORTS {
                changes.entry(parent).or_default();
            }
        }
        let tests = cases
            .iter()
            .flat_map(|c| &c.tests)
            .map(|test| test.rsplit("::").next().unwrap().to_owned())
            .collect::<BTreeSet<_>>();
        if let Some(prefix) = fixture_prefix(target) {
            for f in super::fixtures().keys().filter(|p| p.starts_with(prefix)) {
                assert!(inventory["files"][f].is_string(), "untracked module {f}");
            }
            // A test may live in a different module from the operand it exercises.
            for f in inventory["files"]
                .as_object()
                .unwrap()
                .keys()
                .filter(|p| fixture_module(target, prefix, p))
            {
                changes.entry(f).or_default();
            }
        }
        for (file, mut edits) in changes {
            let path = copy.join(file);
            let src = fs::read_to_string(&path).unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&src)),
                inventory["files"][file]
            );
            let instrumented = super::fixture_source(file, &src, inventory);
            let tree = syn::parse_file(&instrumented).unwrap();
            edits.visit_file(&tree);
            diagnostics::mark(&tree, &tests, &mut edits);
            if file != entry
                && !super::private_importer(file)
                && edits.wraps.is_empty()
                && instrumented == src
            {
                continue;
            }
            let mut output = edits.emit(&instrumented);
            if file == entry {
                output.push_str("\n#[allow(dead_code)] mod __changes {\n");
                output.push_str(include_str!("switches.rs"));
                output.push_str("fn other_error()->Box<dyn std::any::Any>{");
                output.push_str(if target == "xtask::xtask" {
                    r#"Box::new(anyhow::anyhow!("injected Tier A residual"))"#
                } else {
                    r#"Box::new("injected Tier A residual")"#
                });
                output.push('}');
                output.push_str("\n}\n");
            }
            super::stage(copy, target, file, output);
            originals.push((path, src));
        }
    }
    (cases, originals)
}

// Resolve the executable from this invocation. An explicit Cargo build
// target adds a directory level and can leave an older host binary behind.
fn supervisor_executable(stdout: &[u8]) -> PathBuf {
    let mut paths = std::str::from_utf8(stdout)
        .unwrap()
        .lines()
        .filter_map(|line| {
            let v: Value = serde_json::from_str(line).unwrap();
            if v["reason"] == "compiler-artifact"
                && v["target"]["name"] == "xtask"
                && v["target"]["kind"] == json!(["bin"])
                && v["profile"]["test"] == false
            {
                v["executable"].as_str().map(PathBuf::from)
            } else {
                None
            }
        });
    let path = paths.next().expect("missing xtask executable");
    assert!(paths.next().is_none(), "ambiguous xtask executable");
    path
}

#[test]
fn supervisor_uses_the_single_reported_binary_even_with_an_explicit_target() {
    let path = "out/aarch64-apple-darwin/debug/xtask";
    let row = json!({"reason":"compiler-artifact","target":{"name":"xtask","kind":["bin"]},
        "profile":{"test":false},"executable":path,"fresh":true});
    let mut test = row.clone();
    test["profile"]["test"] = json!(true);
    test["executable"] = json!("out/debug/xtask");
    let stream = format!("{test}\n{row}\n");
    assert_eq!(
        supervisor_executable(stream.as_bytes()),
        PathBuf::from(path)
    );
    for invalid in [test.to_string(), format!("{stream}{row}")] {
        assert!(std::panic::catch_unwind(|| supervisor_executable(invalid.as_bytes())).is_err());
    }
}

fn build_tests(copy: &Path, build: &Path, manifest: &str, args: &[&str]) -> PathBuf {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(copy)
        .env("CARGO_TARGET_DIR", build)
        .arg("test")
        .args(super::features(manifest, args))
        .args([
            "--offline",
            "--locked",
            "--no-run",
            "--message-format=json-render-diagnostics",
            "--manifest-path",
            manifest,
        ])
        .args(args);
    // Match the helper job. The large fixture hashes multiple file copies.
    if cfg!(debug_assertions) && manifest == "Cargo.toml" {
        cmd.args(["--config", "profile.test.package.sha2.opt-level=3"]);
    }
    if !cfg!(debug_assertions) {
        cmd.arg("--release");
    }
    let out = cmd.stderr(Stdio::inherit()).output().unwrap();
    assert!(out.status.success(), "{cmd:?}");
    let mut paths = vec![];
    for line in String::from_utf8(out.stdout).unwrap().lines() {
        let v: Value = serde_json::from_str(line).unwrap();
        if v["reason"] == "compiler-artifact"
            && v["profile"]["test"] == true
            && let Some(s) = v["executable"].as_str()
        {
            paths.push(PathBuf::from(s));
        }
    }
    assert_eq!(paths.len(), 1, "{paths:?}");
    paths.pop().unwrap()
}

#[test]
#[ignore = "requires the corresponding source observation run and builds separate test binaries"]
fn campaign() {
    exercise_campaign(false, LEDGER);
}

#[test]
#[ignore = "replay only the named assertion controls on the observed source"]
fn replay_reviewed() {
    exercise_campaign(true, LEDGER);
}

#[derive(Default)]
struct Preview<'a> {
    changed: Option<(&'a changed::Plan, &'a Value, &'a Value)>,
    fresh: bool,
    target: Option<String>,
    file: Option<String>,
    owner: Option<String>,
    pinned_test: Option<String>,
}

impl Preview<'_> {
    fn matches(&self, case: &Case, decision: &Value) -> bool {
        self.pinned_test.as_ref().map_or(!case.required, |test| {
            case.required && case.tests.len() == 1 && case.tests[0] == *test
        }) && self
            .target
            .as_ref()
            .is_none_or(|v| decision["target"] == *v)
            && self
                .file
                .as_ref()
                .is_none_or(|v| decision["location"]["file"] == *v)
            && self.owner.as_ref().is_none_or(|v| decision["owner"] == *v)
    }
}

#[test]
fn preview_keeps_only_the_requested_open_group() {
    let group = Preview {
        changed: None,
        fresh: false,
        target: Some("a".into()),
        file: Some("f".into()),
        owner: Some("x".into()),
        pinned_test: None,
    };
    let mut d = json!({"target":"a","location":{"file":"f"},"owner":"x"});
    let mut case = Case {
        site: 0,
        slot: 0,
        tests: vec![],
        change: "loop",
        required: false,
    };
    assert!(group.matches(&case, &d));
    case.required = true;
    assert!(!Preview::default().matches(&case, &d));
    let pinned = Preview {
        pinned_test: Some("tests::one".into()),
        ..Default::default()
    };
    case.tests = vec!["tests::one".into()];
    assert!(pinned.matches(&case, &d));
    case.tests[0].push_str("_more");
    assert!(!pinned.matches(&case, &d));
    case.required = false;
    case.tests = vec!["tests::one".into()];
    assert!(!pinned.matches(&case, &d));
    for field in ["/target", "/location/file", "/owner"] {
        let mut other = d.clone();
        *other.pointer_mut(field).unwrap() = json!("other");
        assert!(!group.matches(&case, &other));
    }
    d["owner"] = Value::Null;
    assert!(!group.matches(&case, &d));
}

// Separate entry point and output directories. Neither campaign nor
// replay_reviewed consults the preview environment, even when exported.
#[test]
#[ignore = "development preview only, never writes campaign evidence"]
fn preview_open() {
    preview_group(None, false);
}

#[test]
#[ignore = "observe and preview a single edited target without campaign evidence"]
fn preview_fixture() {
    let pinned = std::env::var_os("WDB_PREVIEW_TEST").map(|v| v.into_string().unwrap());
    assert!(pinned.as_ref().is_none_or(|s| !s.trim().is_empty()));
    preview_group(pinned, true);
}

#[test]
#[ignore = "development preview of one existing witness, never writes campaign evidence"]
fn preview_pinned() {
    let test = std::env::var("WDB_PREVIEW_TEST").expect("select a pinned test by its exact name");
    assert!(!test.trim().is_empty());
    preview_group(Some(test), false);
}

fn preview_group(pinned_test: Option<String>, fresh: bool) {
    let read = |name| std::env::var_os(name).map(|s| s.into_string().unwrap());
    let ledger = match read("WDB_PREVIEW_KIND").as_deref() {
        Some("propagation") => propagation::LEDGER,
        Some("assertions") => LEDGER,
        Some("loops") => loops::LEDGER,
        _ => panic!("select assertions, propagation or loops with WDB_PREVIEW_KIND"),
    };
    run_campaign(
        false,
        ledger,
        Some(Preview {
            changed: None,
            fresh,
            target: read("WDB_PREVIEW_TARGET"),
            file: read("WDB_PREVIEW_FILE"),
            owner: read("WDB_PREVIEW_OWNER"),
            pinned_test,
        }),
    );
}

fn exercise_campaign(reviewed_only: bool, ledger: &str) {
    run_campaign(reviewed_only, ledger, None);
}

fn preview_inputs(raw: &str) -> Vec<&str> {
    let names = raw.split(',').collect::<Vec<_>>();
    let mut unique = BTreeSet::new();
    for name in &names {
        assert!(
            name.split("::")
                .all(|part| !part.is_empty()
                    && part.chars().all(|c| c.is_alphanumeric() || c == '_'))
                && unique.insert(name),
            "invalid or duplicate exact test name {name:?}"
        );
    }
    names
}

#[test]
fn preview_input_names_cannot_change_the_test_command() {
    assert_eq!(preview_inputs("a::one,b::two"), ["a::one", "b::two"]);
    for bad in ["", "--ignored", "a::", "a,,b", "a,a", "a, b", "x\ny"] {
        assert!(std::panic::catch_unwind(|| preview_inputs(bad)).is_err());
    }
}

// xtask resolves its compile-time manifest parent even for "supervise".
// Each sequential pass recreates a clean copy at that same path. A shared
// supervisor cannot point at a checkout removed by the preceding pass.
fn workspaces(dir: &Path, suffix: &str, shared: bool) -> (PathBuf, PathBuf) {
    let key = if shared { "-preview" } else { suffix };
    (
        dir.join(format!("checkout{key}")),
        dir.join(format!("supervisor{key}")),
    )
}

#[test]
fn supervisor_manifest_parent_survives_fresh_preview_checkouts() {
    let scratch = std::env::temp_dir().join(format!("r1-contracts-{}", std::process::id()));
    fs::create_dir(&scratch).unwrap();
    let built = std::sync::OnceLock::new();
    let mut independent = BTreeSet::new();
    for suffix in ["-assertions", "-loops", "-flow"] {
        let (copy, build) = workspaces(&scratch, suffix, true);
        fs::create_dir(&copy).unwrap();
        let (manifest, supervisor) = built.get_or_init(|| (copy.join("xtask"), build.clone()));
        assert_eq!(
            manifest.parent().unwrap().canonicalize().unwrap(),
            copy.canonicalize().unwrap()
        );
        assert_eq!(supervisor, &build);
        let (own_copy, own_build) = workspaces(&scratch, suffix, false);
        assert_ne!(copy, own_copy);
        assert_ne!(build, own_build);
        assert!(independent.insert(own_copy) && independent.insert(own_build));
        fs::remove_dir(copy).unwrap();
    }
    fs::remove_dir(scratch).unwrap();
}

fn run_campaign(reviewed_only: bool, ledger: &str, preview: Option<Preview<'_>>) -> usize {
    let loops = ledger == loops::LEDGER;
    let flow = ledger == propagation::LEDGER || loops;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let r1 = root.join("target/r1");
    let fresh = preview.as_ref().filter(|p| p.fresh);
    let inputs;
    let (changed, inv, review) =
        if let Some((plan, inv, review)) = preview.as_ref().and_then(|p| p.changed) {
            (Some(plan), inv, review)
        } else {
            inputs = (
                read(&r1.join("review/inventory.json")),
                read(&r1.join("review/review.json")),
            );
            (None, &inputs.0, &inputs.1)
        };
    let timing = preview.is_some() && std::env::var("WDB_PREVIEW_TIMINGS").as_deref() == Ok("1");
    let selected = fresh.and_then(|p| {
        let value = std::env::var_os("WDB_PREVIEW_INPUTS")?;
        assert!(
            p.pinned_test.is_none(),
            "pinned previews require full observations"
        );
        Some(value.into_string().unwrap())
    });
    let open_only = selected.is_some() || changed.is_some_and(|p| p.open_only);
    let focus = Focus {
        open_only,
        names: changed
            .filter(|p| !p.incremental)
            .and_then(|p| p.names.as_ref()),
    };
    let obs = match (fresh, changed) {
        (_, Some(plan)) => plan.observation.clone(),
        (Some(p), None) => super::observe(
            Some(p.target.as_deref().expect("set WDB_PREVIEW_TARGET")),
            &selected.as_deref().map(preview_inputs).unwrap_or_default(),
        ),
        (None, None) => read(
            &r1.join("observed")
                .join(profile())
                .join("observations.json"),
        ),
    };
    assert_eq!(inv["source_set_sha256"], review["source_set_sha256"]);
    assert_eq!(inv["source_set_sha256"], obs["source"]);
    assert_eq!(obs["profile"], profile());
    assert_eq!(obs["probe"], super::fingerprint());
    assert_eq!(
        inv["decisions"].as_array().unwrap().len(),
        review["records"].as_array().unwrap().len()
    );
    assert_eq!(obs["host"], host());
    // Both qualification profiles must rank propagation leads from the
    // same debug observation. A fresh preview has only its local profile.
    let debug =
        (ledger == propagation::LEDGER && profile() == "release" && fresh.is_none()).then(|| {
            let v = read(&r1.join("observed/debug/observations.json"));
            assert_eq!(v["profile"], "debug");
            for k in ["source", "probe", "host"] {
                assert_eq!(v[k], obs[k], "debug observation {k}");
            }
            v
        });
    let directory = scope().directory();
    let base = if preview.is_some() {
        r1.join(format!("{directory}-preview"))
    } else {
        r1.join(directory)
    };
    let dir = base.join(profile());
    fs::create_dir_all(&dir).unwrap();
    // Independent campaigns may run in parallel. Never execute a test binary
    // from a target directory another campaign can rebuild.
    let suffix = if loops {
        "-loops"
    } else if flow {
        "-flow"
    } else {
        "-assertions"
    };
    let (copy, build) = workspaces(&dir, suffix, changed.is_some());
    fs::create_dir(&copy).unwrap();
    copy_replay_sources(&root, &copy);
    let report = dir.join(match (flow, reviewed_only) {
        (_, true) if loops => "loops-reviewed.json",
        (_, false) if loops => "loops.json",
        (true, false) => "propagation.json",
        (true, true) => "propagation-reviewed.json",
        (false, false) => "results.json",
        (false, true) => "reviewed.json",
    });
    if report.try_exists().unwrap() {
        fs::remove_file(&report).unwrap();
    }
    let mut rows = vec![];
    for (name, hash) in inv["files"].as_object().unwrap() {
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(copy.join(name)).unwrap())),
            *hash,
            "{name}"
        );
    }
    // The three changed-fixture passes run sequentially. Reuse their
    // supervisor build only inside this profile's preview directory.
    let build_supervisor = || {
        // The measurement binary has a private build directory. Restore
        // the original source before instrumenting any candidate tests.
        let mut build = build.clone();
        let source = copy.join("xtask/src/supervise.rs");
        let original = (timing && cfg!(unix)).then(|| {
            build = build.with_extension("timed");
            let src = fs::read_to_string(&source).unwrap();
            fs::write(&source, supervisor_clock::instrument(&src)).unwrap();
            src
        });
        let output = Command::new("cargo")
            .current_dir(&copy)
            .args([
                "build",
                "--locked",
                "--offline",
                "-p",
                "xtask",
                "--bin",
                "xtask",
                "--message-format=json-render-diagnostics",
                "--target-dir",
            ])
            .arg(&build)
            .stderr(Stdio::inherit())
            .output();
        if let Some(src) = original {
            fs::write(source, src).unwrap();
        }
        let output = output.unwrap();
        assert!(output.status.success(), "xtask build failed");
        supervisor_executable(&output.stdout)
    };
    let supervisor = match changed {
        Some(plan) => plan.supervisor.get_or_init(build_supervisor).clone(),
        None => build_supervisor(),
    };
    let mut binaries = BTreeMap::new();
    let mut suites = vec![];
    for &(target, manifest, args) in TARGETS {
        if preview
            .as_ref()
            .and_then(|p| p.target.as_deref())
            .is_some_and(|t| t != target)
        {
            continue;
        }
        let (mut cases, originals) = if loops {
            loops::prepare(&copy, inv, review, &obs, target, focus)
        } else if flow {
            propagation::prepare(
                &copy,
                inv,
                review,
                &obs,
                target,
                debug.as_ref().unwrap_or(&obs),
                focus,
            )
        } else {
            prepare(&copy, inv, review, &obs, target, focus)
        };
        if reviewed_only {
            cases.retain(|c| c.required);
        } else if let Some(plan) = changed {
            plan.select(&mut cases, review, ledger, target);
        } else if let Some(p) = &preview {
            cases.retain(|c| p.matches(c, &inv["decisions"][c.site]));
        }
        if !cases.is_empty() {
            let exe = build_tests(&copy, &dir.join(format!("build{suffix}")), manifest, args);
            println!("{target} {} {exe:?}", cases.len());
            binaries.insert(
                target,
                format!("{:x}", Sha256::digest(fs::read(&exe).unwrap())),
            );
            suites.push((target, exe, cases));
        }
        for (path, src) in originals {
            fs::write(path, src).unwrap();
        }
    }
    for (target, exe, cases) in suites {
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(&exe).unwrap())),
            binaries[target]
        );
        let costs = timing.then(|| {
            let contract = suffix.trim_start_matches('-');
            static RUN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let run = RUN.get_or_init(|| {
                let time = std::time::UNIX_EPOCH
                    .elapsed()
                    .unwrap_or_default()
                    .as_nanos();
                format!("{time}-{}", std::process::id())
            });
            let output = dir
                .join("timings")
                .join(run)
                .join(target.replace("::", "--"))
                .join(contract);
            println!("trial timings {}", output.display());
            costs::Costs::create(&output, target, contract, profile(), directory)
        });
        let runner = Runner {
            costs: costs.as_ref(),
            supervisor: &supervisor,
            exe: &exe,
            cwd: &copy,
            scratch: &copy,
        };
        let measured = runner.exercise(&cases, inv, flow);
        if flow {
            // Check return and iteration witnesses as soon as this target
            // completes, including when previewing only one pinned fixture.
            let by_id = measured
                .iter()
                .map(|row| (row["id"].as_str().unwrap(), row))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(by_id.len(), measured.len());
            // All trials for this target have already run. Report every
            // changed binding before rejecting the entire target.
            let mut mismatches = Vec::new();
            for c in cases.iter().filter(|c| c.required) {
                let r = &review["records"][c.site];
                let id = r["id"].as_str().unwrap();
                let row = by_id[id];
                let expected = bindings(r, ledger).unwrap();
                let actual = (
                    row["binding"].as_str().unwrap(),
                    row["test"].as_str().unwrap(),
                );
                if expected != [actual] {
                    mismatches.push((id, expected, actual));
                }
            }
            assert!(
                mismatches.is_empty(),
                "changed replay bindings in {target}: {mismatches:#?}"
            );
        }
        if let Some(costs) = costs {
            costs.finish();
        }
        println!("{} measurements for {target}", measured.len());
        rows.extend(measured);
    }
    if preview.is_some() {
        for row in &rows {
            println!("preview {row}");
        }
        fs::remove_dir_all(copy).unwrap();
        assert!(
            changed.is_some() || !rows.is_empty(),
            "no eligible trial matched these preview inputs"
        );
        return rows.len();
    }
    assert!(!rows.is_empty());
    let seen = rows
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    let mut checked = 0;
    for r in review["records"].as_array().unwrap() {
        if bindings(r, ledger).is_some() {
            assert!(
                seen.contains(r["id"].as_str().unwrap()),
                "missing required control {}",
                r["id"]
            );
            checked += 1;
        }
    }
    if reviewed_only || scope() == Scope::Standard {
        assert!(checked > 0, "no reviewed Tier A controls");
    }
    println!(
        "Replayed {checked} required decision bindings across {} explored sites",
        seen.len()
    );
    let completed = json!({
        "host":host(),"scope":scope().directory(),
        "profile":profile(), "source":inv["source_set_sha256"],
        "binaries":binaries, "probe":super::fingerprint(),
        "runner":runner_hash(), "observations":digest(&obs), "cases":rows
    });
    scope().verify(&completed);
    fs::remove_dir_all(copy).unwrap();
    fs::write(
        dir.join(format!("complete{suffix}")),
        serde_json::to_vec(&completed).unwrap(),
    )
    .unwrap();
    fs::rename(dir.join(format!("complete{suffix}")), report).unwrap();
    rows.len()
}

fn classify(
    report: &Value,
    stdout: &str,
    stderr: &str,
    test: &str,
    choice: Option<&str>,
) -> &'static str {
    let clean = report["cleanup_verified"] == true
        && report.get("cleanup_failure") == Some(&Value::Null)
        && report["timed_out"] == false
        && report["cancelled"] == false
        && report["stopped"] == false
        && report["stdout_bytes"] == stdout.len()
        && report["stderr_bytes"] == stderr.len();
    if !clean {
        return "invalid";
    }
    let markers = stderr
        .lines()
        .filter_map(|l| l.strip_prefix("WDB_REPLAY_APPLIED "))
        .collect::<Vec<_>>();
    let applied = choice.is_some() && markers.as_slice() == [choice.unwrap()];
    if !applied && !markers.is_empty() {
        return "invalid";
    }
    let passed = report["returncode"] == 0 && report.get("failure") == Some(&Value::Null);
    let failed = report["returncode"] == 101 && report["failure"] == "child exit Some(101)";
    if !passed && !failed {
        return "invalid";
    }
    let (verdict, summary) = if passed {
        ("ok", "ok. 1 passed; 0 failed")
    } else {
        ("FAILED", "FAILED. 0 passed; 1 failed")
    };
    let row = format!("test {test} ... {verdict}");
    let head = format!("test result: {summary}; 0 ignored; 0 measured; ");
    let lines = stdout.lines().collect::<Vec<_>>();
    if lines
        .iter()
        .filter(|l| l.starts_with("running "))
        .copied()
        .collect::<Vec<_>>()
        != ["running 1 test"]
        || lines
            .iter()
            .filter(|l| l.starts_with("test ") && !l.starts_with("test result: "))
            .copied()
            .collect::<Vec<_>>()
            != [row.as_str()]
        || lines
            .iter()
            .filter(|l| l.starts_with("test result: "))
            .count()
            != 1
        || !lines.iter().any(|l| l.starts_with(&head))
    {
        return "invalid";
    }
    if choice.is_none() {
        return if passed { "baseline" } else { "invalid" };
    }
    if !applied {
        return if passed { "inactive" } else { "invalid" };
    }
    if passed {
        return "survived";
    }
    let Some((before, detail)) = stderr.split_once(&format!("thread '{test}'")) else {
        return "other-failure";
    };
    if !before
        .lines()
        .any(|line| line.starts_with("WDB_REPLAY_APPLIED "))
        || stderr.matches("panicked at ").count() != 1
    {
        return "other-failure";
    }
    if detail
        .lines()
        .next()
        .is_some_and(|l| l.contains("panicked at "))
        && detail
            .lines()
            .any(|line| line.starts_with("assertion ") || line.starts_with("assertion failed:"))
    {
        "assertion"
    } else if detail.contains("panicked at ")
        && detail.contains("called `")
        && detail.contains("unwrap")
    {
        "unwrap"
    } else {
        "other-failure"
    }
}

// These fixtures can read several GiB or replay two complete controller
// transcripts. A dedicated disk lane still competes with regular workers
// for child startup, hashing and process-table inspection on a busy host.
const EXCLUSIVE: &[&str] = &[
    "maintenance_space::native::tests_workloads::after_seed_the_worker_rechecks_its_original_build_inputs",
    "maintenance_space::native::tests_workloads::owner_quota_rows_bind_all_three_partial_copies_and_retire_ballast_measurements",
    "resource_campaign::reply::tests_local::offline_native_copyback_forwards_the_controller_platform",
    "space::tests_local::full_check_rejects_a_large_edit_then_advances_one_row",
];

fn disk_heavy(test: &str) -> bool {
    EXCLUSIVE.contains(&test)
        || matches!(
            test,
            "snapshot::snapshot_cases_replay"
                | "r1_plan::qualify::bundle::tests_planning::resource_receipt_binds_the_controller_pin_and_worker_identity"
                | "resource_campaign::tests::copied_proof_requires_the_report_and_original_sample_rows"
                | "tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots"
                | "resilience::small::tests_local::interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes"
                | "breadth::tests_local::torn_tail_retries_before_at_and_after_the_last_aligned_fit"
                | "breadth::tests_local::concurrent_retry_publishes_the_complete_disjoint_range_after_reopening"
                | "resilience::offline::tests_local::alternate_loader_and_quota_number_follow_the_scripted_host"
        )
        || test.starts_with("tests_local::turnover_after_nine_nested_rounds")
        || test.starts_with("space::tests_local::")
        || test.starts_with("maintenance_space::native::tests_workloads::")
}

// Keep the disk lock as the final guard, but avoid parking the whole pool
// behind it. Lane zero takes serial work first, then helps the other lanes.
fn queue<T>(
    items: impl Iterator<Item = T>,
    serial: impl Fn(&T) -> bool,
) -> impl Fn(usize) -> Option<T> {
    let (disk, shared): (Vec<_>, Vec<_>) = items.partition(serial);
    let pending = std::sync::Mutex::new((disk.into_iter(), shared.into_iter()));
    move |lane| {
        let mut pending = pending.lock().unwrap();
        if lane == 0
            && let Some(item) = pending.0.next()
        {
            return Some(item);
        }
        pending.1.next()
    }
}

#[test]
fn serial_work_never_starves_independent_trials_or_strands_a_single_worker() {
    let next = queue(0..6, |n| *n < 3);
    assert_eq!(next(0), Some(0));
    assert_eq!(next(1), Some(3));
    assert_eq!(next(2), Some(4));
    assert_eq!(next(1), Some(5));
    assert_eq!(next(1), None);
    assert_eq!(next(0), Some(1));
    assert_eq!(next(0), Some(2));
    assert_eq!(next(0), None);

    let one = queue(0..5, |n| n % 2 == 1);
    assert_eq!(
        std::iter::from_fn(|| one(0)).collect::<Vec<_>>(),
        [1, 3, 0, 2, 4]
    );
}

#[test]
fn repeated_envelope_hashing_shares_the_maintenance_queue() {
    for test in [
        "snapshot::snapshot_cases_replay",
        "r1_plan::qualify::bundle::tests_planning::resource_receipt_binds_the_controller_pin_and_worker_identity",
        "resource_campaign::tests::copied_proof_requires_the_report_and_original_sample_rows",
        "resilience::small::tests_local::interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes",
        "breadth::tests_local::torn_tail_retries_before_at_and_after_the_last_aligned_fit",
        "breadth::tests_local::concurrent_retry_publishes_the_complete_disjoint_range_after_reopening",
        "space::tests_local::images",
        "tests_local::turnover_after_nine_nested_rounds",
        "maintenance_space::native::tests_workloads::protected_images_survive_all_three_partial_copies_and_retries",
    ] {
        assert!(disk_heavy(test));
    }
    assert!(!disk_heavy(
        "resource_campaign::tests::process_evidence_preserves_scope_and_rejects_inconsistent_samples"
    ));
}

struct Runner<'a> {
    costs: Option<&'a costs::Costs>,
    supervisor: &'a Path,
    exe: &'a Path,
    cwd: &'a Path,
    scratch: &'a Path,
}

use std::time::Instant;

fn during_trial<T>(gate: &std::sync::RwLock<()>, test: &str, run: impl FnOnce() -> T) -> T {
    if EXCLUSIVE.contains(&test) {
        let _alone = gate.write().unwrap();
        run()
    } else {
        let _shared = gate.read().unwrap();
        run()
    }
}

#[test]
fn expensive_transcripts_exclude_other_trials_only_while_running() {
    let gate = std::sync::RwLock::new(());
    for test in EXCLUSIVE {
        assert!(disk_heavy(test));
        during_trial(&gate, test, || {
            assert!(gate.try_read().is_err());
            assert!(gate.try_write().is_err());
        });
        assert!(gate.try_write().is_ok());
    }
    for test in ["ordinary", "snapshot::snapshot_cases_replay"] {
        during_trial(&gate, test, || {
            assert!(gate.try_read().is_ok());
            assert!(gate.try_write().is_err());
        });
    }
}

// Queue time belongs to the first attempt, even for multi-trial cases.
// Each worker consumes its own timestamp before launching the child.
thread_local! {
    static QUEUED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

fn ns(d: std::time::Duration) -> u64 {
    u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)
}

impl Runner<'_> {
    fn run(&self, test: &str, choice: Option<&str>, name: &str) -> &'static str {
        self.trial(test, choice, name).0
    }
    fn trial(&self, test: &str, choice: Option<&str>, name: &str) -> (&'static str, String) {
        // Multiple lanes can select the same disk-heavy witness. Queue before
        // starting the supervised child so each still has its own deadline.
        static DISK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        static GATE: std::sync::RwLock<()> = std::sync::RwLock::new(());
        let queued = self
            .costs
            .and_then(|_| QUEUED.take())
            .unwrap_or_else(Instant::now);
        let _disk = disk_heavy(test).then(|| DISK.lock().unwrap());
        during_trial(&GATE, test, || self.launch(test, choice, name, queued))
    }
    fn launch(
        &self,
        test: &str,
        choice: Option<&str>,
        name: &str,
        queued: Instant,
    ) -> (&'static str, String) {
        let begin = Instant::now();
        let out = self.scratch.join(format!("{name}.stdout"));
        let err = self.scratch.join(format!("{name}.stderr"));
        let req = json!({"argv":[self.exe,"--exact",test,"--nocapture","--test-threads=2","--color=never","--format=pretty"],
            "cwd":self.cwd,"stdout":out,"stderr":err,"timeout_seconds":20.0,"maximum_bytes":1024*1024});
        // A forced failure can bypass a fixture's Drop before construction
        // finishes. Reused process IDs must not inherit another trial's files.
        let temp = self.scratch.join(format!("{name}.tmp"));
        fs::create_dir(&temp).unwrap();
        let mut command = Command::new(self.supervisor);
        command
            .arg("supervise")
            .env("TMPDIR", &temp)
            .env_remove("WDB_REPLAY_SITE")
            .env_remove("RUST_BACKTRACE");
        if test.starts_with("discovery::tests_local::") {
            // During observation the sample lives in the OS temp tree.
            // During replay it lives below the real repository. Keep Git
            // from treating an archive fixture as part of that worktree.
            command.env("GIT_CEILING_DIRECTORIES", temp.canonicalize().unwrap());
        }
        if let Some(raw) = choice {
            command.env("WDB_REPLAY_SITE", raw);
        }
        if self.costs.is_some() {
            command
                .stderr(Stdio::piped())
                .env_remove("WDB_PREVIEW_TIMINGS");
        }
        let launched = Instant::now();
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(req.to_string().as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        let supervisor_ns = ns(launched.elapsed());
        if !result.status.success() && self.costs.is_some() {
            eprintln!("{}", String::from_utf8_lossy(&result.stderr));
        }
        assert!(result.status.success(), "{test} {name} supervisor failed");
        let report: Value = serde_json::from_slice(&result.stdout).unwrap();
        let stdout = fs::read_to_string(&out).unwrap();
        let stderr = fs::read_to_string(&err).unwrap();
        let status = classify(&report, &stdout, &stderr, test, choice);
        let record = |retirement_ns| {
            if let Some(costs) = self.costs {
                let inner = supervisor_clock::split(&result.stderr);
                let reported_ns = report["elapsed_seconds"]
                    .as_f64()
                    .and_then(|s| std::time::Duration::try_from_secs_f64(s).ok())
                    .map(ns);
                costs.record(
                    test,
                    choice,
                    status,
                    costs::Spans {
                        queue_ns: ns(begin.saturating_duration_since(queued)),
                        wall_ns: ns(begin.elapsed()),
                        supervisor_ns,
                        reported_ns,
                        child_ns: inner.map(|t| t.0),
                        cleanup_ns: inner.map(|t| t.1),
                        retirement_ns,
                    },
                );
            }
        };
        if status == "invalid" {
            record(0);
            panic!(
                "invalid result {name} {test} {report} {} {}",
                stdout.chars().take(600).collect::<String>(),
                stderr.chars().take(300).collect::<String>()
            );
        }
        let retiring = Instant::now();
        fs::remove_dir_all(temp).unwrap();
        fs::remove_file(out).unwrap();
        fs::remove_file(err).unwrap();
        record(ns(retiring.elapsed()));
        (status, stderr)
    }
    fn exercise(&self, cases: &[Case], inv: &Value, flow: bool) -> Vec<Value> {
        let names = cases.iter().flat_map(|c| &c.tests).collect::<BTreeSet<_>>();
        // Balance long fixtures dynamically. All baselines must finish
        // before any mutation starts, regardless of the lane count.
        // macOS samples the process table for every supervised child.
        let limit = if cfg!(target_os = "macos") { 4 } else { 6 };
        let lanes = std::thread::available_parallelism()
            .map_or(4, usize::from)
            .clamp(1, limit);
        let count = names.len();
        let baseline = queue(names.into_iter().enumerate(), |(_, test)| disk_heavy(test));
        let ready = self.costs.map(|_| Instant::now());
        std::thread::scope(|s| {
            for lane in 0..lanes.min(count) {
                let baseline = &baseline;
                s.spawn(move || {
                    while let Some((n, name)) = baseline(lane) {
                        QUEUED.set(ready);
                        assert_eq!(self.run(name, None, &format!("base{n}")), "baseline");
                    }
                });
            }
        });
        println!("{count} exact baselines passed");
        let mut results = vec![];
        let mut lost = vec![];
        let pending = queue(cases.iter(), |c| c.tests.iter().any(|t| disk_heavy(t)));
        let ready = self.costs.map(|_| Instant::now());
        std::thread::scope(|scope| {
            let mut workers = vec![];
            for lane in 0..lanes.min(cases.len()) {
                let pending = &pending;
                let worker = scope.spawn(move || {
                    let mut rows = vec![];
                    let mut failures = vec![];
                    while let Some(c) = pending(lane) {
                        QUEUED.set(ready);
                        if c.change == "loop" {
                            rows.push(witness(c, loops::complete, |test| {
                                loops::exercise(self, c, inv, lane, test)
                            }));
                            continue;
                        }
                        if flow {
                            rows.push(witness(c, propagation::complete, |test| {
                                propagation::exercise(self, c, inv, lane, test)
                            }));
                            continue;
                        }
                        let mut inactive = BTreeSet::new();
                        for change in operators(
                            c.change,
                            inv["decisions"][c.site]["alternatives"]
                                .as_array()
                                .map_or(0, Vec::len),
                        ) {
                            let slot = selector(change, c.slot);
                            let key = format!("{}/{slot}", c.site);
                            let mut trials = vec![];
                            let mut detected = false;
                            for test in &c.tests {
                                if inactive.contains(test) {
                                    continue;
                                }
                                let status = self.run(test, Some(&key), &format!("case{lane}"));
                                if c.required && status != "assertion" {
                                    failures.push(format!(
                                        "{} {key} {change} for {test}: {status}",
                                        inv["decisions"][c.site]["id"]
                                    ));
                                }
                                trials.push(json!([test, status]));
                                if status == "assertion" {
                                    detected = true;
                                    break;
                                }
                                // Missing an ordinal rules out every later
                                // ordinal. A constant trace can still repeat.
                                if change != "transition" && status == "inactive" {
                                    inactive.insert(test);
                                }
                            }
                            rows.push(json!({
                                "id":inv["decisions"][c.site]["id"],
                                "slot":c.slot,"change":change,"trials":trials
                            }));
                            // Overflow checks can make a forward redirect
                            // panic in debug but reach an assertion in release.
                            // Explore both directions before choosing a common
                            // control. A reviewed replay still runs one.
                            if c.required
                                || (detected && c.change != "redirect")
                                || inactive.len() == c.tests.len()
                            {
                                break;
                            }
                        }
                    }
                    (rows, failures)
                });
                workers.push(worker);
            }
            for w in workers {
                let (rows, failures) = w.join().unwrap();
                results.extend(rows);
                lost.extend(failures);
            }
        });
        // A changed fixture may invalidate several controls. Show all of
        // them in one run, before any measurements can be accepted.
        lost.sort();
        assert!(lost.is_empty(), "lost assertion controls: {lost:#?}");
        results.sort_by(|a, b| {
            a["id"]
                .as_str()
                .cmp(&b["id"].as_str())
                .then(a["slot"].as_u64().cmp(&b["slot"].as_u64()))
        });
        results
    }
}

#[test]
fn verdict_needs_a_clean_single_test_and_an_activated_assertion() {
    let ok = "running 1 test\ntest demo ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out\n";
    let failed = &ok
        .replace("ok", "FAILED")
        .replace("1 passed; 0 failed", "0 passed; 1 failed");
    let marker = "WDB_REPLAY_APPLIED 42/0\n";
    let panic = "thread 'demo' (42) panicked at test.rs:1:1:\nassertion failed: valid\n";
    let err = format!("{marker}{panic}");
    let fixture = |out: &str, err: &str| {
        let pass = out == ok;
        json!({
            "returncode": if pass {0} else {101},
            "failure": (!pass).then_some("child exit Some(101)"),
            "cleanup_verified":true,"cleanup_failure":null,
            "timed_out":false,"cancelled":false,"stopped":false,
            "stdout_bytes":out.len(),"stderr_bytes":err.len()
        })
    };
    let run = |out: &str, err: &str| classify(&fixture(out, err), out, err, "demo", Some("42/0"));
    assert_eq!(classify(&fixture(ok, ""), ok, "", "demo", None), "baseline");
    assert_eq!(run(ok, ""), "inactive");
    assert_eq!(run(ok, marker), "survived");
    assert_eq!(run(failed, &err), "assertion");
    assert_eq!(
        run(
            failed,
            &err.replace("assertion failed: valid", "called `Result::unwrap()`")
        ),
        "unwrap"
    );
    for problem in [
        panic.to_owned(),
        err.replace("42/0", "42/1"),
        format!("{marker}{err}"),
        format!("{panic}{marker}"),
        format!("{err}{panic}"),
        err.replace("demo", "other"),
    ] {
        assert_ne!(run(failed, &problem), "assertion");
    }
    for problem in [
        failed.replace("demo", "other"),
        format!("{failed}{ok}"),
        failed.replace("1 test", "2 tests"),
    ] {
        assert_eq!(run(&problem, &err), "invalid");
    }
    let report = fixture(failed, &err);
    for key in report.as_object().unwrap().keys() {
        let mut broken = report.clone();
        broken.as_object_mut().unwrap().remove(key);
        assert_eq!(
            classify(&broken, failed, &err, "demo", Some("42/0")),
            "invalid",
            "{key}"
        );
    }
}

pub(super) fn runner_hash() -> String {
    let mut hash = Sha256::new();
    hash.update(include_bytes!("tier_a.rs"));
    hash.update(include_bytes!("switches.rs"));
    hash.update(include_bytes!("propagation.rs"));
    hash.update(include_bytes!("flow_probe.rs"));
    hash.update(include_bytes!("flow_binding.rs"));
    hash.update(include_bytes!("loop_probe.rs"));
    hash.update(include_bytes!("loops.rs"));
    hash.update(include_bytes!("loop_binding.rs"));
    hash.update(include_bytes!("diagnostics.rs"));
    hash.update(include_bytes!("arm_value.rs"));
    hash.update(include_bytes!("probe_guards.rs"));
    hash.update(include_bytes!("allocator_inputs.rs"));
    hash.update(include_bytes!("changed.rs"));
    hash.update(include_bytes!("incremental.rs"));
    hash.update(include_bytes!("supervisor_clock.rs"));
    hash.update(include_bytes!("costs.rs"));
    hash.update(include_bytes!("redirect.rs"));
    format!("{:x}", hash.finalize())
}

type Detections<'a> = BTreeMap<(&'a str, &'a str, usize), &'a str>;

fn detections(rows: &[Value]) -> Detections<'_> {
    let mut detected = BTreeMap::new();
    let mut totals = BTreeMap::<_, usize>::new();
    for row in rows {
        let trial = row["trials"].as_array().unwrap().last().unwrap();
        let status = trial[1].as_str().unwrap();
        *totals.entry(status).or_default() += 1;
        if status == "assertion" {
            let key = (
                row["id"].as_str().unwrap(),
                row["change"].as_str().unwrap(),
                row["slot"].as_u64().unwrap() as usize,
            );
            assert!(detected.insert(key, trial[0].as_str().unwrap()).is_none());
        }
    }
    println!("Last trial per change {totals:?}");
    detected
}

// Select a control only after intersecting on the exact site, operator,
// operand and detecting fixture. Natural coverage is still profile-local.
fn common_candidates(inv: &Value, runs: [(&Value, &[Value]); 2]) -> BTreeMap<String, String> {
    let [mut common, release] = runs.map(|(_, rows)| detections(rows));
    common.retain(|key, name| release.get(key) == Some(name));
    let [mut result, other] = runs.map(|(obs, _)| bindings_for(inv, obs, &common));
    result.retain(|id, binding| other.get(id) == Some(binding));
    result
}

fn candidates(inv: &Value, obs: &Value, rows: &[Value]) -> BTreeMap<String, String> {
    bindings_for(inv, obs, &detections(rows))
}

// Draft review material only. Do not promote a row from the test runner.
fn bindings_for(inv: &Value, obs: &Value, detected: &Detections<'_>) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    for d in inv["decisions"].as_array().unwrap() {
        let id = d["id"].as_str().unwrap();
        let Some(hits) = obs["rows"][id].as_object() else {
            continue;
        };
        let ops = match d["kind"].as_str().unwrap() {
            "match" => vec![
                if arm_value::replacements(d).is_some() {
                    "arm-value"
                } else {
                    "redirect"
                };
                d["alternatives"].as_array().unwrap().len()
            ],
            "try_propagation" => vec!["reject", "accept"],
            "for_iteration" => vec!["omit"],
            "if" | "while" if single_binding(d) => vec!["gate"],
            "pattern_test" | "let_else" => vec!["gate"],
            "if" | "while" | "short_circuit_and" | "short_circuit_or" | "match_guard" => {
                d["conditions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| if binding_operand(c) { "gate" } else { "invert" })
                    .collect()
            }
            _ => continue,
        };
        let bindings = ops
            .iter()
            .enumerate()
            .map(|(slot, &op)| {
                let op =
                    operators(op, ops.len()).find(|&op| detected.contains_key(&(id, op, slot)))?;
                let test = detected.get(&(id, op, slot))?;
                if matches!(op, "redirect" | "previous" | "arm-value")
                    && !leads(obs, id, Some(&slot.to_string()))
                        .iter()
                        .any(|w| w == test)
                {
                    return None;
                }
                Some(format!("{op}/{slot}={test}"))
            })
            .collect::<Option<Vec<_>>>();
        if let Some(bindings) = bindings {
            let codes = hits.keys().map(|c| c.parse().unwrap()).collect::<Vec<_>>();
            if super::check::classify(d, &codes) == "complete" {
                result.insert(id.to_owned(), bindings.join(", "));
            }
        }
    }
    result
}

#[test]
fn later_controls_still_require_a_typed_operand_and_a_named_detection() {
    let inv = json!({"decisions":[{"id":"site","kind":"if","conditions":[{"source":"ok"}]}]});
    let obs = json!({"rows":{"site":{"0":"t::a","1":"t::b"}}});
    let trial = |change: &str, result: &str| json!({"id":"site","change":change,"slot":0,"trials":[["t::a",result]]});
    let trials = [
        trial("invert", "unwrap"),
        trial("transition", "inactive"),
        trial("second-gate", "assertion"),
        trial("second", "assertion"),
    ];
    assert!(candidates(&inv, &obs, &trials[..3]).is_empty());
    assert_eq!(candidates(&inv, &obs, &trials)["site"], "second/0=t::a");
    assert_ne!(selector("transition", 0), selector("second", 0));
    assert_ne!(selector("gate", 0), selector("second-gate", 0));
}

#[test]
#[ignore = "requires both completed Tier A campaigns and their source observations"]
fn compare_campaigns() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let inv = read(&root.join("review/inventory.json"));
    let review = read(&root.join("review/review.json"));
    assert_eq!(inv["source_set_sha256"], review["source_set_sha256"]);
    let runs = ["debug", "release"].map(|mode| {
        let run = read(
            &root
                .join(scope().directory())
                .join(mode)
                .join("results.json"),
        );
        let obs = read(&root.join("observed").join(mode).join("observations.json"));
        for data in [&run, &obs] {
            assert_eq!(data["profile"], mode);
            assert_eq!(data["probe"], super::fingerprint());
            assert_eq!(data["source"], inv["source_set_sha256"]);
        }
        scope().verify(&run);
        assert_eq!(obs["host"], host());
        assert_eq!(run["runner"], runner_hash());
        assert_eq!(run["observations"], digest(&obs));
        println!("{mode}");
        (obs, run)
    });
    let mut common = common_candidates(
        &inv,
        runs.each_ref()
            .map(|(obs, run)| (obs, run["cases"].as_array().unwrap().as_slice())),
    );
    let mut checked = 0;
    for row in review["records"].as_array().unwrap() {
        if let Some(bindings) = required(row) {
            let id = row["id"].as_str().unwrap();
            let expected = bindings
                .iter()
                .map(|(op, test)| format!("{op}={test}"))
                .collect::<Vec<_>>()
                .join(", ");
            assert_eq!(
                common.remove(id).as_deref(),
                Some(expected.as_str()),
                "{id}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0 || scope() == Scope::LinuxQuota);
    println!(
        "{checked} reviewed bindings matched, {} proposed for review",
        common.len()
    );
    fs::write(
        root.join(scope().directory()).join("candidates.json"),
        serde_json::to_vec_pretty(&common).unwrap(),
    )
    .unwrap();
}

fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(value).unwrap()))
}

#[test]
fn quota_mutations_stay_with_their_own_offline_fixtures() {
    let allow = |owner, name| eligible("xtask::xtask", "xtask/src/quota_host.rs", owner, name);
    let fixture = "quota_host::tests_local::transcript";
    assert!(allow("command", fixture));
    assert!(!allow("run", fixture));
    assert!(allow("run", "quota_host::tests_local::offline_transcript"));
    assert!(!allow(
        "run",
        "quota_guest::tests_local::offline_transcript"
    ));
    assert!(!allow(
        "enospc_worker",
        "quota_host::tests_local::offline_transcript"
    ));
    assert!(!allow("enospc_worker", fixture));
    assert!(allow(
        "enospc_worker",
        "quota_host::tests_local::offline_tmpfs_worker_rechecks_source_and_guest_after_partial_writes"
    ));
    let mapped = |name| {
        eligible(
            "xtask::xtask",
            "xtask/src/quota_writeback.rs",
            "drive",
            name,
        )
    };
    assert!(mapped("quota_host::tests_local::offline_mapped_transcript"));
    assert!(!mapped("quota_host::tests_local::offline_transcript"));
    assert!(!allow(
        "command",
        "quota_host::writeback::tests_local::transcript"
    ));
    assert!(!allow(
        "command",
        "quota_host::tests::existing_and_dangling_outputs_reject_before_external_admission"
    ));
}

#[test]
fn supervisor_and_windows_faults_replays_stay_inside_their_transcripts() {
    let allow = |owner, test| eligible("xtask::xtask", "xtask/src/supervise.rs", owner, test);
    let offline = "supervise::unix::tests_local::example";
    for op in ["retire", "execute_with", "run_controlled"] {
        assert!(allow(op, offline));
        assert!(!allow(op, "supervise::unix::controls::example"));
        assert!(!allow(op, "supervise::tests_local::example"));
    }
    for op in ["exited", "signal", "new", "drop"] {
        assert!(!allow(op, offline));
        assert!(allow(
            op,
            "supervise::unix::tests_local::offline_signal_registration_and_status"
        ));
    }
    let faults = |name| {
        eligible(
            "xtask::xtask",
            "xtask/src/windows_faults.rs",
            "disk_full",
            name,
        )
    };
    assert!(faults("windows_trace::tests_artifacts::offline_example"));
    assert!(!faults("windows_trace::tests_artifacts::example"));
    assert!(!faults("windows_trace::tests::offline_example"));
}

#[test]
fn soak_controls_stop_at_the_concurrent_section() {
    for (line, expected) in [
        (193, false),
        (194, true),
        (201, true),
        (251, true),
        (252, false),
    ] {
        let site = serde_json::json!({"location":{"file":"tools/soak/src/main.rs","line":line}});
        assert_eq!(protected_region(&site), expected);
    }
    for (kind, input, blocked) in [
        ("if", "let Err(panic) = result", false),
        ("pattern_test", "result", false),
        ("if", "stop.load(Ordering::Acquire)", true),
        ("for_iteration", "readers", true),
    ] {
        let mut site = json!({"kind":kind, "owner":"main", "conditions":[{"source":input}],
            "location":{"file":"tools/soak/src/main.rs","line":244}});
        assert_eq!(protected_region(&site), blocked);
        site["location"]["line"] = json!(243);
        assert!(protected_region(&site));
    }
}

#[test]
fn private_witnesses_restrict_native_and_worker_edits_to_the_safe_direction() {
    let decision = |file: &str, owner: &str, operand: &str| {
        json!({"target":"xtask::xtask","kind":"if","owner":owner,
            "location":{"file":format!("xtask/src/{file}.rs")},
            "conditions":[{"source":operand,"start_byte":3,"end_byte":3+operand.len()}]})
    };
    let render = |d: &Value| {
        let mut changes = Edits::default();
        assert_eq!(edit(17, d, &mut changes, false), Some(("invert", 1)));
        changes.emit(&format!(
            "if {} {{ work() }}",
            d["conditions"][0]["source"].as_str().unwrap()
        ))
    };
    let reject_neighbors = |d: &Value| {
        for field in ["/target", "/location/file", "/owner", "/kind"] {
            let mut other = d.clone();
            *other.pointer_mut(field).unwrap() = json!("unrelated");
            assert_eq!(native_witness(&other), None);
            assert_eq!(platform_witness(&other), None);
            assert!(!pending_writer(&other));
        }
    };
    for (file, owner, arg) in [
        ("soak", "block_size", "status != 0"),
        ("monthly_workload", "physical_space", "status != 0"),
        ("monthly_workload", "child_max_rss_bytes", "status != 0"),
        (
            "faults",
            "macos_filesystem",
            "unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) } != 0",
        ),
        (
            "macos_volume",
            "stat",
            "unsafe { libc::statfs(name.as_ptr(), result.as_mut_ptr()) } != 0",
        ),
    ] {
        let d = decision(file, owner, arg);
        assert!(
            native_witness(&d)
                .unwrap()
                .starts_with(&format!("{file}::"))
        );
        reject_neighbors(&d);
        // The real status is evaluated once. A failed call must still
        // short circuit before the selector or any subsequent read.
        assert_eq!(
            render(&d),
            format!("if (({arg}) || crate::__changes::selected(17,0)) {{ work() }}")
        );
        let changed = decision(file, owner, "status == 0");
        assert!(std::panic::catch_unwind(|| render(&changed)).is_err());
    }
    for (file, owner) in [("maintenance_space", "errno"), ("windows_volume", "bytes")] {
        let mut d = decision(file, owner, "self");
        assert!(native_witness(&d).is_none());
        d["kind"] = json!("match");
        assert!(
            native_witness(&d)
                .unwrap()
                .starts_with(&format!("{file}::"))
        );
        reject_neighbors(&d);
    }
    for (file, owner) in [
        ("resource_campaign", "worker"),
        ("study_upgrade", "worker"),
        ("serialization_scale", "workload"),
    ] {
        for arg in [
            r#"cfg!(target_os = "linux")"#,
            r#"cfg!(target_os = "macos")"#,
        ] {
            let d = decision(file, owner, arg);
            assert!(
                platform_witness(&d)
                    .unwrap()
                    .starts_with(&format!("{file}::"))
            );
            assert_eq!(native_witness(&d), None);
            reject_neighbors(&d);
            assert_eq!(
                render(&d),
                format!("if crate::__changes::flip(17,0,{arg}) {{ work() }}")
            );
        }
        assert_eq!(platform_witness(&decision(file, owner, "sustained")), None);
    }
    let scale = decision(
        "monthly_workload",
        "child_max_rss_bytes",
        r#"cfg!(target_os = "macos")"#,
    );
    assert!(render(&scale).starts_with("if crate::__changes::flip("));

    let mut writer = decision("compound", "faults", "db.requires_recovery()");
    writer["target"] = json!("weekend-resource-envelope::weekend-compound-resource");
    writer["location"] = json!({"file":"tools/resource-envelope/src/compound.rs","line":839});
    assert!(protected_region(&writer));
    assert!(pending_writer(&writer));
    reject_neighbors(&writer);
    assert_eq!(
        render(&writer),
        "if (db.requires_recovery() && !crate::__changes::selected(17,0)) { work() }"
    );
    for (field, bad) in [
        ("/location/line", json!(840)),
        ("/conditions/0/source", json!("wait.recv()")),
    ] {
        let mut other = writer.clone();
        *other.pointer_mut(field).unwrap() = bad;
        assert!(!pending_writer(&other));
        assert!(protected_region(&other));
    }
}

#[test]
fn compound_controls_leave_worker_startup_and_release_intact() {
    for (line, protected) in [
        (822, false),
        (823, true),
        (839, true),
        (846, true),
        (848, false),
        (880, false),
        (884, true),
        (889, true),
        (899, false),
    ] {
        let site = serde_json::json!({"location":{"file":"tools/resource-envelope/src/compound.rs","line":line}});
        assert_eq!(protected_region(&site), protected);
    }
}

#[test]
fn ordinary_while_needs_an_assertion_and_both_natural_outcomes() {
    let inv =
        json!({"decisions":[{"id":"loop","kind":"while","conditions":[{"source":"pending"}]}]});
    let obs = json!({"rows":{"loop":{"0":"t::a","1":"t::a"}}});
    let trial = |change: &str, status: &str| json!({"id":"loop","change":change,"slot":0,"trials":[["t::a",status]]});
    for row in [
        trial("gate", "assertion"),
        trial("invert", "survived"),
        trial("invert", "unwrap"),
    ] {
        assert!(candidates(&inv, &obs, &[row]).is_empty());
    }
    let rows = [trial("invert", "assertion")];
    for partial in [json!({"0":"t::a"}), json!({"1":"t::a"})] {
        assert!(candidates(&inv, &json!({"rows":{"loop":partial}}), &rows).is_empty());
    }
    assert_eq!(candidates(&inv, &obs, &rows)["loop"], "invert/0=t::a");
}

#[test]
fn alternate_match_direction_preserves_every_arm_witness() {
    let inv = json!({"decisions":[{"id":"m","kind":"match","conditions":[],"alternatives":["x","y","_"]}]});
    let obs = json!({"rows":{"m":{"0":"t::x","1":"t::y","2":"t::z"}},"witnesses":{"m":{"0":["t::x"],"1":["t::y"],"2":["t::z"]}}});
    let trial = |slot, op: &str, name: &str, outcome: &str| json!({"id":"m","slot":slot,"change":op,"trials":[[name,outcome]]});
    let mut rows = [
        trial(0, "redirect", "t::x", "assertion"),
        trial(1, "redirect", "t::y", "survived"),
        trial(1, "previous", "t::y", "assertion"),
        trial(2, "redirect", "t::z", "assertion"),
    ];
    assert_eq!(
        candidates(&inv, &obs, &rows)["m"],
        "redirect/0=t::x, previous/1=t::y, redirect/2=t::z"
    );
    let mut release = rows.clone();
    release[1] = trial(1, "redirect", "t::y", "assertion");
    let both = |other: &[Value]| common_candidates(&inv, [(&obs, &rows), (&obs, other)]);
    assert_eq!(
        both(&release)["m"],
        "redirect/0=t::x, previous/1=t::y, redirect/2=t::z"
    );
    release[2] = trial(1, "previous", "t::x", "assertion");
    assert!(both(&release).is_empty());
    release[2] = trial(1, "previous", "t::y", "unwrap");
    assert!(both(&release).is_empty());
    rows[2] = trial(1, "previous", "t::x", "assertion");
    assert!(candidates(&inv, &obs, &rows).is_empty());
    assert_eq!(operators("redirect", 2).collect::<Vec<_>>(), ["redirect"]);
    assert_ne!(selector("previous", 0), selector("redirect", 0));
}

#[test]
fn packaging_collection_tests_never_select_raw_copy_or_teardown() {
    let site = |kind, source| {
        json!({
            "owner":"wp_read_bytes", "kind":kind, "conditions":[{"source":source}]
        })
    };
    assert!(protected_probe_site(&site("if", "capacity < bytes.len()")));
    assert!(protected_probe_site(&site("if", "!bytes.is_empty()")));
    assert!(protected_probe_site(&site(
        "short_circuit_and",
        "capacity != 0"
    )));
    assert!(!protected_probe_site(&site("let_else", "value.as_ref()")));
    assert!(!protected_probe_site(&site("let_else", "&value.node.data")));
    assert!(protected_probe_site(&site("let_else", "new_binding()")));
    assert!(protected_probe_site(&site("let_else", "input.is_null()")));
    let accepts = |owner| {
        eligible(
            "weekend-probe::weekend_probe",
            "probe/rust/src/lib.rs",
            owner,
            "tests_local::model",
        )
    };
    assert!(accepts("wp_map_get"));
    for name in [
        "wp_read_bytes",
        "input",
        "output",
        "wrap",
        "wp_close",
        "wp_release",
    ] {
        assert!(!accepts(name));
    }
}

#[test]
fn arm_values_require_the_same_reachable_arm_and_assertion_in_both_profiles() {
    let inv = json!({"decisions":[{"id":"m","kind":"match","location":{"file":"xtask/src/coverage.rs"},
        "conditions":[{"source":"old"}],"owner":"calibrate","alternatives":["Some (v)","None"]}]});
    let obs =
        json!({"rows":{"m":{"0":"t::x","1":"t::y"}},"witnesses":{"m":{"0":["t::x"],"1":["t::y"]}}});
    let trial = |slot, op: &str, name: &str, outcome: &str| json!({"id":"m","slot":slot,"change":op,"trials":[[name,outcome]]});
    let rows = [
        trial(0, "arm-value", "t::x", "assertion"),
        trial(1, "arm-value", "t::y", "assertion"),
    ];
    let both = |release: &[Value]| common_candidates(&inv, [(&obs, &rows), (&obs, release)]);
    assert_eq!(both(&rows)["m"], "arm-value/0=t::x, arm-value/1=t::y");
    assert!(both(&rows[..1]).is_empty());
    for wrong in [
        trial(1, "arm-value", "t::y", "survived"),
        trial(1, "arm-value", "t::x", "assertion"),
        trial(1, "redirect", "t::y", "assertion"),
    ] {
        let bad = [rows[0].clone(), wrong];
        assert!(both(&bad).is_empty());
        assert!(candidates(&inv, &obs, &bad).is_empty());
    }
}

#[test]
fn boolean_occurrence_selectors_are_distinct_from_operand_and_arm_tags() {
    let mut tags = BTreeSet::from([selector("previous", 3)]);
    for name in operators("invert", 1) {
        assert!(tags.insert(selector(name, 3)));
        assert_ne!(selector(name, 3), selector(name, 2));
    }
    assert_eq!(tags.len(), 14);
}
