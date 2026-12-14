//! Offline checks for the 85-step incident drill. Never execute downloaded programs.
use crate::{delivery, support::qualification_inventory};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

const STEPS: &str = include_str!("../../tests/incident-steps.tsv");

#[derive(Debug, Args)]
pub struct Options {
    #[arg(long)]
    input: PathBuf,
    /// Independently recorded SHA-256 of evidence.json.
    #[arg(long)]
    evidence_sha256: String,
    /// Controller checkout used by the drill.
    #[arg(long)]
    revision: String,
    /// Declared source of the admin and coordinator binaries.
    #[arg(long)]
    artifact_source: String,
    #[arg(long, value_parser=["debug","release"])]
    profile: String,
    /// Exact rustc host triple of the drill.
    #[arg(long)]
    host: String,
}

pub(crate) fn outcome(row: &Value, name: &str, expected: &str, windows: bool) -> Result<()> {
    let stopped = expected == "stop";
    let code = match (stopped, windows) {
        (true, true) => 238,
        (true, false) => -9,
        (false, _) => expected.parse::<i32>()?,
    };
    let (label, report, exit) = if windows {
        ensure!(
            row["cleanup_verified"] == true
                && row["report"]["output_exceeded"] == false
                && row["expected_exit_code"] == json!((!stopped).then_some(code)),
            "Windows cleanup or output limit"
        );
        ("label", "report", "exit")
    } else {
        ensure!(
            row["invocation_error"].is_null()
                && row["supervision"]["cancelled"] == false
                && row["supervision"]["cleanup_failure"].is_null()
                && row["expected_exit"] == json!((code > 0).then_some(code)),
            "Unix invocation or cancellation"
        );
        ("name", "supervision", "returncode")
    };
    let r = &row[report];
    // Unix supervision records every nonzero normal exit before the
    // controller compares it with the expected rejection.
    let failure = json!((!windows && code > 0).then(|| format!("child exit Some({code})")));
    ensure!(
        row[label] == name
            && row["passed"] == true
            && row["exit_code"] == code
            && r[exit] == code
            && r["stopped"] == stopped
            && r["timed_out"] == false
            && r["cleanup_verified"] == true
            && r.get("failure") == Some(&failure),
        "wrong step or process result"
    );
    Ok(())
}

pub(crate) fn verify_streams(
    dir: &Path,
    e: &Value,
    row: &Value,
    name: &str,
    windows: bool,
) -> Result<()> {
    if !windows {
        let (process, _) = delivery::read_json_hashed(&dir.join(format!("{name}.process.json")))?;
        ensure!(
            process == row["supervision"],
            "process report mismatch at {name}"
        );
    }
    for stream in ["stdout", "stderr"] {
        let file = format!("{name}.{stream}{}", if windows { "" } else { ".log" });
        let path = dir.join(&file);
        if windows {
            ensure!(
                row[format!("{stream}_sha256")] == e["artifact_sha256"][&file] && path.is_file(),
                "wrong {file}"
            );
        } else {
            ensure!(
                row[stream] == file
                    && row["supervision"][format!("{stream}_bytes")] == path.metadata()?.len(),
                "wrong {file}"
            );
        }
    }
    Ok(())
}

fn steps(dir: &Path, e: &Value, windows: bool) -> Result<()> {
    let rows = e["commands"].as_array().context("missing commands")?;
    ensure!(rows.len() == STEPS.lines().count(), "wrong command count");
    for (line, row) in STEPS.lines().zip(rows) {
        let mut fields = line.split('\t');
        let name = fields.next().context("missing step")?;
        let expected = fields.next().context("missing exit")?;
        let role = fields.next().context("missing role")?;
        outcome(row, name, expected, windows).with_context(|| name.to_owned())?;
        let program = match role {
            "consumer" | "admin" | "coordinator" => {
                e[role]["path"].as_str().context("missing binary")?
            }
            _ => role,
        };
        ensure!(row["argv"][0] == program, "wrong program at {name}");
        verify_streams(dir, e, row, name, windows)?;
    }
    Ok(())
}

fn handoff(e: &Value, checkpoint: &Value) -> Result<()> {
    let h = &e["coordinator_handoff"];
    ensure!(
        h["checkpoint"] == *checkpoint
            && checkpoint["revision"] == 5
            && checkpoint["value"] == 77
            && checkpoint["slots"] == json!([0, 1023])
            && checkpoint["backups"].as_array().map(Vec::len) == Some(3),
        "wrong checkpoint"
    );
    for (index, member) in ["server", "0", "1023"].iter().enumerate() {
        let b = &checkpoint["backups"][index];
        let hash = &e["artifact_sha256"][format!("handoff-backup-{member}.wdb")];
        ensure!(
            b["member"] == *member && hash.is_string() && b["sha256"] == *hash,
            "wrong backup {member}"
        );
    }
    ensure!(
        h["continued"] == json!({"receipts":[[2,5,99,6],[2,6,111,7]],"revision":7,"value":111})
            && h["offline_local_acknowledgments"] == json!([6, 7]),
        "wrong continued receipts or offline acknowledgments"
    );
    for flag in [
        "mixed_journal_set_rejected",
        "old_credential_rejected",
        "old_owned_endpoint_retired",
        "originals_and_backups_preserved",
        "read_only_checks_preserve_images",
        "stale_server_rejected",
    ] {
        ensure!(h[flag] == true, "unverified handoff {flag}");
    }
    Ok(())
}

fn journals(statuses: &Value) -> Result<()> {
    let rows = statuses.as_array().context("missing journal statuses")?;
    ensure!(rows.len() == 2, "expected two journals");
    let first = rows[0].as_str().context("first journal")?;
    let id = first
        .strip_prefix("journal ")
        .and_then(|s| s.split_once(' '))
        .context("journal identity")?
        .0;
    ensure!(
        id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid journal identity"
    );
    ensure!(
        rows[0] == format!("journal {id} 0\nreceipt 1 3 42 4")
            && rows[1] == format!("journal {id} 1023\nreceipt 1 4 77 5"),
        "mismatched journals"
    );
    Ok(())
}

fn observations(dir: &Path, windows: bool, e: &Value, checkpoint: &Value) -> Result<()> {
    let suffix = if windows { "" } else { ".log" };
    let statuses = &checkpoint["journal_statuses"];
    journals(statuses)?;
    let restore = &e["coordinator_reconciliation"];
    ensure!(
        restore["continued_write"] == "aligned 5 99"
            && restore["coordinated_restore"] == "aligned 4 42"
            && restore["stale_restore"] == "behind 3 0"
            && restore["local_acknowledgment"] == "committed 4"
            && restore["local_acknowledgment_preserved_both_images"] == true
            && restore["old_endpoint_stopped"] == true
            && restore["original_pair_preserved"] == true
            && restore["stale_restore_and_original_journal_unchanged"] == true,
        "wrong coordinated restore"
    );
    for (name, value) in [
        ("source", &e["source"]),
        ("consumer-rustc", &e["consumer_rustc"]),
        ("checkpoint-status", &restore["checkpoint_status"]),
        ("restored-status", &restore["checkpoint_status"]),
        ("handoff-status-0", &statuses[0]),
        ("handoff-status-1", &statuses[1]),
        ("handoff-restored-status-0", &statuses[0]),
        ("handoff-restored-status-1", &statuses[1]),
    ] {
        let saved = fs::read_to_string(dir.join(format!("{name}.stdout{suffix}")))?;
        ensure!(value == saved.trim_end(), "inconsistent {name}");
    }
    let panic = fs::read_to_string(dir.join(format!("handoff-observer-mixed-set.stderr{suffix}")))?;
    ensure!(
        panic.contains("assertion `left == right` failed: journal revision mismatch"),
        "wrong mixed-set assertion"
    );
    for (name, text) in [
        ("fresh-core-consumer", "current 4 21 retained 1 2 11"),
        ("restored-journal-check", "aligned 4 42"),
        ("restored-local-acknowledgment", "committed 4"),
        ("continued-check", "aligned 5 99"),
        (
            "handoff-checkpoint-observer",
            "coordinator 5 77 journals 2 slots 0 1023",
        ),
        ("handoff-continue-0", "committed 6"),
        ("handoff-stale-precondition", "conflict 6 99"),
        ("handoff-continue-1023", "committed 7"),
        ("handoff-final-check-0", "aligned 7 111"),
        ("handoff-final-check-1", "aligned 7 111"),
        (
            "handoff-final-observer",
            "coordinator 7 111 journals 2 slots 0 1023",
        ),
        ("handoff-offline-ack-0", "committed 6"),
        ("handoff-offline-ack-1", "committed 7"),
    ] {
        ensure!(
            fs::read_to_string(dir.join(format!("{name}.stdout{suffix}")))?.trim_end() == text,
            "wrong observation at {name}"
        );
    }
    for (name, text) in [
        ("damaged-check", "UnsupportedFormat"),
        ("damaged-restore", "UnsupportedFormat"),
        ("existing-destination", "AlreadyExists"),
        ("damaged-logical-import", "Corrupt"),
        (
            "stale-journal-check",
            "behind 3 0: journal requires revision 4",
        ),
        (
            "handoff-stale-check-0",
            "behind 3 0: journal requires revision 4",
        ),
        (
            "handoff-stale-check-1",
            "behind 3 0: journal requires revision 5",
        ),
        ("handoff-mixed-set", "receipt-mismatch 5 77"),
        (
            "handoff-old-credential-0",
            "journal check failed: error Unauthorized",
        ),
        (
            "handoff-old-credential-1",
            "journal check failed: error Unauthorized",
        ),
    ] {
        ensure!(
            fs::read_to_string(dir.join(format!("{name}.stderr{suffix}")))?.starts_with(text),
            "wrong rejection at {name}"
        );
    }
    Ok(())
}

pub fn run(opts: Options) -> Result<()> {
    let dir = &opts.input;
    let mut files = qualification_inventory(dir, &[])?;
    let (e, pin) = delivery::read_json_hashed(&dir.join("evidence.json"))?;
    ensure!(
        pin == opts.evidence_sha256 && files.remove("evidence.json") == Some(pin.clone()),
        "receipt pin mismatch"
    );
    ensure!(
        json!(files) == e["artifact_sha256"] && files.keys().all(|name| !name.ends_with(".secret")),
        "artifact inventory mismatch"
    );
    for sha in [&opts.revision, &opts.artifact_source] {
        ensure!(
            sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
            "full source SHA required"
        );
    }
    ensure!(
        e["passed"] == true
            && e["dirty"] == false
            && e["git_identity_available"] == true
            && e["selected_binaries_unchanged"] == true
            && e["source"] == opts.revision
            && e["declared_artifact_source"] == opts.artifact_source,
        "wrong source or incomplete drill"
    );
    let rustc = e["consumer_rustc"].as_str().context("compiler identity")?;
    ensure!(
        rustc
            .lines()
            .filter_map(|s| s.strip_prefix("host: "))
            .eq([opts.host.as_str()]),
        "wrong host"
    );
    let windows = opts.host.contains("-windows-");
    let suffix = if windows { ".exe" } else { "" };
    for (role, exe) in [
        ("admin", "weekend-admin"),
        ("coordinator", "write-coordinator"),
        ("consumer", "incident-recovery-consumer"),
    ] {
        let binary = &e[role];
        let profile = if role == "consumer" {
            "debug"
        } else {
            &opts.profile
        };
        let path = binary["path"]
            .as_str()
            .context("missing path")?
            .replace('\\', "/");
        ensure!(
            path.ends_with(&format!("/{profile}/{exe}{suffix}"))
                && binary["sha256"]
                    == *files
                        .get(&format!("binaries/{role}{suffix}"))
                        .context("missing executable")?,
            "wrong {role} binary or profile"
        );
    }
    ensure!(
        e["physical"]
            == json!({"current":{"key_0":21,"revision":4},"retained":{"id":1,"key_0":11,"revision":2},
        "damage_rejected_before_destination":true,"existing_destination_preserved":true,"logical_fixture_exact_replay":true,
        "original_preserved":true,"read_only_inspection":true})
            && fs::read(dir.join("fixture.logical"))? == super::FIXTURE
            && fs::read(dir.join("restored.logical"))? == super::FIXTURE,
        "wrong physical or logical restore"
    );
    steps(dir, &e, windows)?;
    let (checkpoint, _) = delivery::read_json_hashed(&dir.join("handoff-checkpoint.json"))?;
    handoff(&e, &checkpoint)?;
    observations(dir, windows, &e, &checkpoint)?;
    println!(
        "{}",
        json!({"revision":opts.revision,"declared_artifact_source":opts.artifact_source,
        "host":opts.host,"profile":opts.profile,"evidence_sha256":pin,"commands":STEPS.lines().count(),"files":files.len(),
        "scope":"Offline operator receipt replay only"})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_results_require_the_expected_rejection_and_clean_retirement() {
        let mut unix = json!({"name":"reject","passed":true,"exit_code":1,"expected_exit":1,
            "supervision":{"returncode":1,"cancelled":false,"cleanup_verified":true,
            "failure":"child exit Some(1)","stopped":false,"timed_out":false}});
        outcome(&unix, "reject", "1", false).unwrap();
        assert!(outcome(&unix, "reject", "0", false).is_err());
        assert!(outcome(&unix, "wrong", "1", false).is_err());
        for (field, bad) in [
            ("returncode", json!(0)),
            ("cleanup_verified", json!(false)),
            ("failure", Value::Null),
            ("stopped", json!(true)),
            ("timed_out", json!(true)),
            ("cancelled", json!(true)),
        ] {
            let mut change = unix.clone();
            change["supervision"][field] = bad;
            assert!(outcome(&change, "reject", "1", false).is_err(), "{field}");
        }
        unix["supervision"]["cleanup_failure"] = json!("unfinished cleanup");
        assert!(outcome(&unix, "reject", "1", false).is_err());

        let mut win = json!({"label":"endpoint","passed":true,"cleanup_verified":true,"exit_code":238,
            "report":{"exit":238,"cleanup_verified":true,"failure":null,
            "stopped":true,"output_exceeded":false,"timed_out":false}});
        outcome(&win, "endpoint", "stop", true).unwrap();
        for (field, bad) in [
            ("cleanup_verified", false),
            ("output_exceeded", true),
            ("stopped", false),
            ("timed_out", true),
        ] {
            let mut change = win.clone();
            change["report"][field] = json!(bad);
            assert!(
                outcome(&change, "endpoint", "stop", true).is_err(),
                "{field}"
            );
        }
        win["cleanup_verified"] = json!(false);
        assert!(outcome(&win, "endpoint", "stop", true).is_err());
    }

    #[test]
    fn journals_share_identity_and_bind_distinct_slots_and_revisions() {
        let id = "a".repeat(32);
        let rows = json!([
            format!("journal {id} 0\nreceipt 1 3 42 4"),
            format!("journal {id} 1023\nreceipt 1 4 77 5")
        ]);
        journals(&rows).unwrap();
        for wrong in [
            format!("journal {} 1023\nreceipt 1 4 77 5", "b".repeat(32)),
            format!("journal {id} 0\nreceipt 1 4 77 5"),
            format!("journal {id} 1023\nreceipt 1 4 77 4"),
        ] {
            assert!(journals(&json!([rows[0], wrong])).is_err());
        }
        assert!(journals(&json!([rows[0]])).is_err());
    }

    #[test]
    fn backup_identity_and_local_acknowledgments_survive_the_handoff() {
        let checkpoint = json!({"revision":5,"value":77,"slots":[0,1023],"backups":[
            {"member":"server","sha256":"a"},{"member":"0","sha256":"b"},{"member":"1023","sha256":"c"}]});
        let e = json!({"artifact_sha256":{"handoff-backup-server.wdb":"a","handoff-backup-0.wdb":"b",
            "handoff-backup-1023.wdb":"c"},"coordinator_handoff":{"checkpoint":checkpoint,
            "continued":{"receipts":[[2,5,99,6],[2,6,111,7]],"revision":7,"value":111},
            "offline_local_acknowledgments":[6,7],"mixed_journal_set_rejected":true,"old_credential_rejected":true,
            "old_owned_endpoint_retired":true,"originals_and_backups_preserved":true,
            "read_only_checks_preserve_images":true,"stale_server_rejected":true}});
        handoff(&e, &checkpoint).unwrap();
        for (path, bad) in [
            ("/artifact_sha256/handoff-backup-0.wdb", json!("c")),
            ("/coordinator_handoff/checkpoint/revision", json!(4)),
            ("/coordinator_handoff/continued/receipts/1/3", json!(6)),
            (
                "/coordinator_handoff/offline_local_acknowledgments",
                json!([6, 6]),
            ),
            (
                "/coordinator_handoff/mixed_journal_set_rejected",
                json!(false),
            ),
        ] {
            let mut change = e.clone();
            *change.pointer_mut(path).unwrap() = bad;
            assert!(handoff(&change, &checkpoint).is_err(), "{path}");
        }
    }
}
