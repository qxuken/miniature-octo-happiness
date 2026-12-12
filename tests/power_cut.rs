//! Calibrate the external ledger against real on-disk negative controls.
#![cfg(all(
    feature = "fault-injection",
    any(windows, target_os = "macos", target_os = "linux")
))]
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use weekend_db::{Limits, ReadOnlyDatabase};
const BIN: &str = env!("CARGO_BIN_EXE_power-cut");
struct RemoveDirectory<'a>(&'a Path);
impl Drop for RemoveDirectory<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).output().unwrap()
}
fn pass(args: &[&str]) {
    let result = run(args);
    assert!(result.status.success(), "{result:?}");
}
fn reject(log: &str, db: &str, reason: &str) {
    let result = run(&["verify", log, db]);
    assert!(
        !result.status.success() && String::from_utf8_lossy(&result.stderr).contains(reason),
        "{result:?}"
    );
    println!(
        "Verifier rejected image: {}",
        String::from_utf8_lossy(&result.stderr).trim()
    );
}
#[test]
fn external_ledger_detects_rollback_and_retained_only_damage() {
    let dir = std::env::temp_dir().join(format!("wdb-power-cut-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = |name| dir.join(name).to_str().unwrap().to_owned();
    let db = path("db");
    let earlier = path("earlier");
    let log = path("ledger");
    let partial = path("partial");
    pass(&["init", &db, "312"]);
    fs::copy(&db, &earlier).unwrap();
    pass(&[
        "drive", &partial, "312", "2", "complete", BIN, "worker", &earlier,
    ]);
    pass(&["verify", &partial, &earlier]);
    pass(&["drive", &log, "312", "3", "complete", BIN, "worker", &db]);
    pass(&["verify", &log, &db]);
    reject(&log, &earlier, "recovered step 2, ledger permits 3..=3");
    // With SEND 3 but no receipt both complete states are allowed.
    let text = fs::read_to_string(&log).unwrap();
    if cfg!(windows) {
        assert_eq!(text.lines().nth(1), Some("READY 312 write-through"));
    }
    fs::write(&partial, text.strip_suffix("ACK 3 5 0\n").unwrap()).unwrap();
    pass(&["verify", &partial, &earlier]);
    pass(&["verify", &partial, &db]);
    let view = ReadOnlyDatabase::open_file(Path::new(&db), Limits::default().into()).unwrap();
    let c = view.collection_id(1);
    let old = view
        .retained_snapshot(1)
        .unwrap()
        .get(c, b"current")
        .unwrap()
        .unwrap();
    let current = view.snapshot().get(c, b"current").unwrap().unwrap();
    let marker = &old.as_bytes().unwrap()[128..160];
    assert!(
        !current
            .as_bytes()
            .unwrap()
            .windows(marker.len())
            .any(|w| w == marker)
    );
    drop(view);
    let mut image = fs::read(&db).unwrap();
    let offsets: Vec<_> = image
        .windows(marker.len())
        .enumerate()
        .filter_map(|(i, w)| (w == marker).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 1);
    image[offsets[0]] ^= 1;
    fs::write(&db, image).unwrap();
    reject(&log, &db, "Corrupt");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parked_worker_reopens_at_each_publication_flush() {
    use std::{
        io::{BufRead, BufReader, Write},
        process::Stdio,
    };
    let dir = std::env::temp_dir().join(format!("wdb-power-boundaries-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for phase in [
        "before-1", "after-1", "before-2", "after-2", "before-3", "after-3", "ack",
    ] {
        let file = dir.join(phase);
        let db = file.to_str().unwrap();
        pass(&["init", db, "451"]);
        let mut child = Command::new(BIN)
            .args(["worker", db])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let ready = lines.next().unwrap().unwrap();
        let mut ledger = format!("WDB-CUT-1 451\n{ready}\n");
        for (n, receipt) in [(1, "ACK 1 3 0"), (2, "ACK 2 4 1")] {
            writeln!(input, "{n} complete").unwrap();
            assert_eq!(lines.next().unwrap().unwrap(), receipt);
            ledger.push_str(&format!("SEND {n}\n{receipt}\n"));
        }
        writeln!(input, "3 {phase}").unwrap();
        ledger.push_str("SEND 3\n");
        let reply = lines.next().unwrap().unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
        if phase == "ack" {
            assert_eq!(reply, "ACK 3 5 0");
            ledger.push_str("ACK 3 5 0\n");
        } else {
            assert_eq!(reply, format!("BOUNDARY {phase}"));
        }
        ledger.push_str(&format!("CUT 3 {phase}\n"));
        let log = dir.join("ledger");
        fs::write(&log, ledger).unwrap();
        pass(&["verify", log.to_str().unwrap(), db]);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cut_ledger_accepts_exactly_the_allowed_recovered_steps() {
    let dir = std::env::temp_dir().join(format!("wdb-cut-ranges-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);

    // Each image is a valid database from the same trial. Steps two and three
    // share bookmark one, and step four has released it.
    let mut images = Vec::new();
    for n in 1..=4 {
        let db = dir.join(format!("db-{n}"));
        let receipts = dir.join(format!("receipts-{n}"));
        pass(&["init", db.to_str().unwrap(), "451"]);
        pass(&[
            "drive",
            receipts.to_str().unwrap(),
            "451",
            &n.to_string(),
            "complete",
            BIN,
            "worker",
            db.to_str().unwrap(),
        ]);
        images.push(db);
    }
    let log = dir.join("cut.ledger");
    let prefix = "WDB-CUT-1 451\nREADY 451 native\nSEND 1\nACK 1 3 0\nSEND 2\nACK 2 4 1\nSEND 3\n";
    for (terminal, first, last) in [
        ("", 2, 3),
        ("CUT 3 before-1\n", 2, 2),
        ("CUT 3 after-1\n", 2, 2),
        ("CUT 3 before-2\n", 2, 3),
        ("CUT 3 after-2\n", 2, 3),
        ("CUT 3 before-3\n", 2, 3),
        ("CUT 3 after-3\n", 3, 3),
        ("ACK 3 5 0\nCUT 3 ack\n", 3, 3),
    ] {
        fs::write(&log, format!("{prefix}{terminal}")).unwrap();
        let results: Vec<_> = images
            .iter()
            .map(|image| run(&["verify", log.to_str().unwrap(), image.to_str().unwrap()]))
            .collect();
        let accepted: Vec<_> = (1..=4)
            .zip(&results)
            .filter_map(|(step, result)| result.status.success().then_some(step))
            .collect();
        assert_eq!(accepted, (first..=last).collect::<Vec<_>>(), "{terminal:?}");
        for (step, result) in (1..=4).zip(results) {
            if !result.status.success() {
                let expected = format!("recovered step {step}, ledger permits {first}..={last}");
                assert!(
                    String::from_utf8_lossy(&result.stderr).contains(&expected),
                    "{result:?}"
                );
            }
        }
    }
}

#[test]
fn terminal_cut_requires_a_sent_step_matching_receipt_state_and_end_of_ledger() {
    let log = std::env::temp_dir().join(format!("wdb-invalid-cut-{}.ledger", std::process::id()));
    let path = log.to_str().unwrap();
    for (entries, reason) in [
        ("CUT 0 ack\n", "invalid terminal cut"),
        ("SEND 1\nCUT 1 complete\n", "invalid terminal cut"),
        ("SEND 1\nCUT 1 ack\n", "invalid terminal cut"),
        (
            "SEND 1\nACK 1 3 0\nCUT 1 before-1\n",
            "invalid terminal cut",
        ),
        ("SEND 1\nCUT 1 before-1\nSEND 2\n", "invalid terminal cut"),
        ("SEND 1\nCUT 1 after-4\n", "phase must be complete"),
    ] {
        fs::write(&log, format!("WDB-CUT-1 451\nREADY 451 native\n{entries}")).unwrap();
        // Verify must reject the ledger before it tries to open the database.
        let result = run(&["verify", path, path]);
        fs::remove_file(&log).unwrap();
        assert!(
            !result.status.success() && String::from_utf8_lossy(&result.stderr).contains(reason),
            "{entries:?}: {result:?}"
        );
    }
}

#[test]
fn verifier_requires_the_bookmark_set_for_the_acknowledged_step() {
    use weekend_db::Database;
    let dir = std::env::temp_dir().join(format!("wdb-cut-bookmarks-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    for (step, correct_bookmarks) in [(2, true), (2, false), (4, true), (4, false)] {
        let db_path = dir.join(format!("db-{step}-{correct_bookmarks}"));
        let log = dir.join(format!("log-{step}-{correct_bookmarks}"));
        let db = db_path.to_str().unwrap();
        let log = log.to_str().unwrap();
        pass(&["init", db, "51"]);
        pass(&[
            "drive",
            log,
            "51",
            &(step - 1).to_string(),
            "complete",
            BIN,
            "worker",
            db,
        ]);
        let writable = Database::open_file(&db_path, Limits::default()).unwrap();
        match (step, correct_bookmarks) {
            (2, true) | (4, false) => {
                writable.retain_snapshot(&writable.snapshot()).unwrap();
            }
            (2, false) => {
                // Republish the existing rows. The graph and values are valid
                // at revision four, but the acknowledged retain is missing.
                let mut tx = writable.begin();
                tx.put(
                    writable.collection_id(1),
                    b"trial",
                    &writable.unsigned(51).unwrap(),
                )
                .unwrap();
                tx.commit().unwrap();
            }
            (4, true) => writable.release_retained(1).unwrap(),
            _ => unreachable!(),
        }
        assert_eq!(writable.snapshot().revision(), step + 2);
        drop(writable);
        let mut receipts = fs::read_to_string(log).unwrap();
        receipts.push_str(&format!("SEND {step}\nACK {step} {} 1\n", step + 2));
        fs::write(log, receipts).unwrap();
        if correct_bookmarks {
            pass(&["verify", log, db]);
        } else {
            reject(
                log,
                db,
                if step == 2 {
                    "retained IDs mismatch"
                } else {
                    "unexpected bookmark"
                },
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn controller_keeps_a_disconnected_workers_partial_ack_out_of_the_ledger() {
    let dir = std::env::temp_dir().join(format!("wdb-partial-ack-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let log = dir.join("ledger");
    let result = run(&[
        "drive",
        log.to_str().unwrap(),
        "51",
        "1",
        "complete",
        "sh",
        "-c",
        r#"printf 'READY 51 native\n'; read -r request && test "$request" = "1 complete" && printf 'ACK 1 3 0'"#,
    ]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("truncated worker reply")
    );
    assert_eq!(
        fs::read(log).unwrap(),
        b"WDB-CUT-1 51\nREADY 51 native\nSEND 1\n"
    );
}

fn write_scripted_worker(dir: &Path) -> std::path::PathBuf {
    let script = dir.join(if cfg!(windows) {
        "worker.ps1"
    } else {
        "worker.sh"
    });
    let worker = if cfg!(windows) {
        r#"param($phase, $reply, $extra, $code, $identity, $steps)
if ($identity -eq 'disconnect') { exit 0 }
[Console]::WriteLine($identity)
if ($steps -eq '2') {
    if ([Console]::ReadLine() -ne '1 complete') { exit 23 }
    [Console]::WriteLine('ACK 1 3 0')
}
if ([Console]::ReadLine() -ne "$steps $phase") { exit 23 }
if ($reply -eq 'disconnect') { exit 0 }
[Console]::WriteLine($reply)
if ($extra -eq 'invalid') { [Console]::OpenStandardOutput().WriteByte(255) }
if ($extra -eq 'extra') { [Console]::WriteLine('unexpected') }
exit ([int]$code)
"#
    } else {
        r#"test "$5" != disconnect || exit 0
printf '%s\n' "$5"
if test "$6" = 2; then
    read -r request && test "$request" = "1 complete" || exit 23
    printf 'ACK 1 3 0\n'
fi
read -r request && test "$request" = "$6 $1" || exit 23
test "$2" != disconnect || exit 0
printf '%s\n' "$2"
if test "$3" = invalid; then printf '\377'; fi
if test "$3" = extra; then printf 'unexpected\n'; fi
exit "$4"
"#
    };
    fs::write(&script, worker).unwrap();
    script
}

fn drive_scripted_worker(
    log: &Path,
    script: &Path,
    steps: &str,
    phase: &str,
    worker_args: &[&str],
) -> Output {
    let mut args = vec!["drive", log.to_str().unwrap(), "51", steps, phase];
    if cfg!(windows) {
        args.extend([
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ]);
    } else {
        args.push("sh");
    }
    args.extend([script.to_str().unwrap(), phase]);
    args.extend(worker_args);
    args.push(steps);
    run(&args)
}

#[test]
fn controller_records_only_verified_receipts_and_cut_markers() {
    let dir = std::env::temp_dir().join(format!("wdb-controller-replies-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let script = write_scripted_worker(&dir);
    let ack = "ACK 1 3 0";
    let receipt = "ACK 1 3 0\n";
    let ack_cut = "ACK 1 3 0\nCUT 1 ack\n";
    let boundary = "BOUNDARY before-2";
    let boundary_cut = "CUT 1 before-2\n";
    for (phase, reply, extra, code, error, suffix) in [
        ("complete", ack, "none", "0", None, receipt),
        ("complete", ack, "none", "7", Some("worker failed"), receipt),
        (
            "complete",
            "ACK 1 4 0",
            "none",
            "0",
            Some("unexpected reply"),
            "",
        ),
        ("ack", ack, "none", "7", None, ack_cut),
        ("ack", ack, "invalid", "0", Some("InvalidData"), ack_cut),
        ("ack", boundary, "none", "0", Some("unexpected reply"), ""),
        ("before-2", boundary, "none", "0", None, boundary_cut),
        (
            "before-2",
            boundary,
            "invalid",
            "0",
            Some("InvalidData"),
            boundary_cut,
        ),
        (
            "before-2",
            "BOUNDARY after-2",
            "none",
            "0",
            Some("unexpected boundary"),
            "",
        ),
        (
            "before-2",
            ack,
            "none",
            "0",
            Some("unexpected boundary"),
            "",
        ),
        (
            "before-2",
            boundary,
            "extra",
            "0",
            Some("unexpected response after cut marker"),
            boundary_cut,
        ),
    ] {
        let log = dir.join("ledger");
        let result = drive_scripted_worker(
            &log,
            &script,
            "1",
            phase,
            &[reply, extra, code, "READY 51 native"],
        );
        assert_eq!(
            result.status.success(),
            error.is_none(),
            "{phase} {reply} {result:?}"
        );
        if let Some(reason) = error {
            assert!(
                String::from_utf8_lossy(&result.stderr).contains(reason),
                "{phase} {reply} {result:?}"
            );
        }
        assert_eq!(
            fs::read_to_string(&log).unwrap(),
            format!("WDB-CUT-1 51\nREADY 51 native\nSEND 1\n{suffix}")
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout).contains("CUT_READY"),
            suffix.contains("CUT ")
        );
        fs::remove_file(log).unwrap();
    }
}

#[test]
fn worker_rejects_invalid_requests_without_advancing_the_database() {
    use std::{io::Write, process::Stdio};

    let dir = std::env::temp_dir().join(format!("wdb-worker-input-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let file = dir.join("trial");
    let db = file.to_str().unwrap();
    pass(&["init", db, "51"]);
    let ready = if cfg!(windows) {
        "READY 51 write-through"
    } else {
        "READY 51 native"
    };
    for (input, error) in [
        (&b""[..], None),
        (&b"1 complete"[..], Some("truncated worker request")),
        (&b"1 complete\r"[..], Some("truncated worker request")),
        (&b"1\n"[..], Some("invalid request")),
        (&b"x complete\n"[..], Some("InvalidDigit")),
        (&b"2 complete\n"[..], Some("sequence mismatch")),
        (&b"1 before-4\n"[..], Some("phase must be complete")),
        (&b"\xff\n"[..], Some("InvalidData")),
        (&b"1 complete\r\n"[..], None),
    ] {
        let mut child = Command::new(BIN)
            .args(["worker", db])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(
            result.status.success(),
            error.is_none(),
            "{input:?} {result:?}"
        );
        if let Some(message) = error {
            assert!(
                String::from_utf8_lossy(&result.stderr).contains(message),
                "{input:?} {result:?}"
            );
        }
        let committed = input == b"1 complete\r\n";
        let output = String::from_utf8(result.stdout).unwrap();
        let mut lines = output.lines();
        assert_eq!(lines.next(), Some(ready));
        assert_eq!(lines.next(), committed.then_some("ACK 1 3 0"));
        assert_eq!(lines.next(), None);
        let view = ReadOnlyDatabase::open_file(&file, Limits::default().into()).unwrap();
        assert_eq!(view.snapshot().revision(), if committed { 3 } else { 2 });
        assert_eq!(
            view.snapshot()
                .get(view.collection_id(1), b"current")
                .unwrap()
                .is_some(),
            committed
        );
    }
    let stale = run(&["worker", db]);
    assert!(!stale.status.success());
    assert!(stale.stdout.is_empty());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("worker requires a fresh trial"));
}

#[test]
fn worker_checks_the_trial_before_announcing_readiness() {
    use weekend_db::Database;

    let dir = std::env::temp_dir().join(format!("wdb-worker-trial-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let file = dir.join("trial");
    let db_path = file.to_str().unwrap();
    let refuse = |reason: &str| {
        let result = run(&["worker", db_path]);
        assert!(!result.status.success(), "{result:?}");
        assert!(result.stdout.is_empty(), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
    };
    refuse("NotFound");
    assert!(!file.exists());
    fs::write(&file, b"truncated").unwrap();
    refuse("Corrupt");
    assert_eq!(fs::read(&file).unwrap(), b"truncated");
    fs::remove_file(&file).unwrap();
    for (fixture, reason) in [
        ("no collection", "NotFound"),
        ("no trial", "missing trial"),
        ("byte-valued trial", "Type"),
        ("extra row", "worker requires a fresh trial"),
        ("later revision", "worker requires a fresh trial"),
        ("fresh", ""),
    ] {
        let db = Database::create_file_with_options(&file, Limits::default().into()).unwrap();
        if fixture != "no collection" {
            let c = db.create_collection().unwrap();
            let mut tx = db.begin();
            let value = if fixture == "byte-valued trial" {
                db.bytes(b"51")
            } else {
                db.unsigned(51)
            }
            .unwrap();
            tx.put(
                c,
                if fixture == "no trial" {
                    b"other"
                } else {
                    b"trial"
                },
                &value,
            )
            .unwrap();
            if fixture == "extra row" {
                tx.put(c, b"current", &value).unwrap();
            }
            tx.commit().unwrap();
            if fixture == "later revision" {
                let mut tx = db.begin();
                tx.put(c, b"trial", &db.unsigned(52).unwrap()).unwrap();
                tx.commit().unwrap();
            }
        }
        let revision = db.snapshot().revision();
        drop(db);
        let before = fs::read(&file).unwrap();
        if reason.is_empty() {
            let result = run(&["worker", db_path]);
            assert!(result.status.success(), "{result:?}");
            let mode = if cfg!(windows) {
                "write-through"
            } else {
                "native"
            };
            assert_eq!(
                String::from_utf8(result.stdout).unwrap().trim_end(),
                format!("READY 51 {mode}")
            );
        } else {
            refuse(reason);
        }
        assert_eq!(fs::read(&file).unwrap(), before);
        let reopened = ReadOnlyDatabase::open_file(&file, Limits::default().into()).unwrap();
        assert_eq!(reopened.snapshot().revision(), revision);
        drop(reopened);
        fs::remove_file(&file).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace with syscall injection and file descriptor decoding"]
fn controller_stops_at_the_first_failed_ledger_write_or_sync() {
    let dir = std::env::temp_dir().join(format!("wdb-controller-io-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let log = dir.join("ledger");
    let trace = dir.join("trace");
    let received = dir.join("received");
    let lines = [
        "WDB-CUT-1 51\n",
        "READY 51 native\n",
        "SEND 1\n",
        "ACK 1 3 0\n",
        "CUT 1 ack\n",
    ];
    let drive = |fault: Option<String>| {
        let mut cmd =
            Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()));
        cmd.args(["-qq", "-yy", "-e", "trace=write,fsync"]);
        if let Some(fault) = fault {
            cmd.args(["-e", &fault]);
        }
        cmd.arg("-o").arg(&trace).arg(BIN).arg("drive").arg(&log)
            .args(["51", "1", "ack", "sh", "-c", r#"printf 'READY 51 native\n'; read -r request && test "$request" = "1 ack" && printf '%s' "$request" >"$1" && printf 'ACK 1 3 0\n'"#, "worker"])
            .arg(&received).output().unwrap()
    };
    let baseline = drive(None);
    assert!(baseline.status.success(), "{baseline:?}");
    assert_eq!(fs::read_to_string(&log).unwrap(), lines.concat());
    let fd = format!("<{}>", log.canonicalize().unwrap().display());
    let stream = lines.concat();
    let mut writes = 0;
    let mut syncs = 0;
    let mut visible = 0;
    let mut schedule = Vec::new();
    for call in fs::read_to_string(&trace).unwrap().lines() {
        if call.starts_with("write(") {
            writes += 1;
            if call.contains(&fd) {
                schedule.push((syncs, "write", writes, visible));
                let (_, result) = call.rsplit_once("= ").unwrap();
                visible += result.parse::<usize>().unwrap();
            }
        } else if call.starts_with("fsync(") {
            assert!(call.contains(&fd) && call.ends_with("= 0"), "{call}");
            assert_eq!(
                visible,
                lines[..=syncs].iter().map(|line| line.len()).sum::<usize>()
            );
            schedule.push((syncs, "fsync", syncs + 1, visible));
            syncs += 1;
        }
    }
    assert_eq!(syncs, lines.len());
    assert_eq!(visible, stream.len());
    for (index, syscall, ordinal, visible) in schedule {
        fs::remove_file(&log).unwrap();
        if received.exists() {
            fs::remove_file(&received).unwrap();
        }
        let output = drive(Some(format!("inject={syscall}:error=EIO:when={ordinal}")));
        let calls = fs::read_to_string(&trace).unwrap();
        assert!(
            calls
                .lines()
                .any(|line| line.starts_with(&format!("{syscall}("))
                    && line.contains(&fd)
                    && line.contains("EIO")
                    && line.contains("INJECTED")),
            "{calls}"
        );
        assert!(
            !output.status.success() && output.stdout.is_empty(),
            "{output:?}"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Input/output error"),
            "{output:?}"
        );
        // A failed sync leaves the attempted line readable; its durability is unknown.
        let prefix = &stream[..visible];
        assert_eq!(fs::read_to_string(&log).unwrap(), prefix);
        if !prefix.is_empty() && !prefix.ends_with('\n') {
            reject(
                log.to_str().unwrap(),
                dir.join("absent-db").to_str().unwrap(),
                "truncated ledger",
            );
        }
        assert_eq!(received.exists(), index >= 3);
        println!(
            "ledger line {index}: {syscall} ordinal {ordinal} returned EIO; {visible} bytes visible"
        );
    }
}

#[test]
fn controller_checks_identity_and_keeps_the_last_ack_when_a_worker_disconnects() {
    let dir = std::env::temp_dir().join(format!("wdb-worker-disconnect-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let script = write_scripted_worker(&dir);
    let log = dir.join("ledger");
    let prefix = "READY 51 write-through\nSEND 1\nACK 1 3 0\nSEND 2\n";
    for (identity, reply, error, recorded) in [
        ("disconnect", "disconnect", Some("worker disconnected"), ""),
        ("READY 52 native", "disconnect", Some("wrong trial"), ""),
        ("READY 51 other", "disconnect", Some("wrong trial"), ""),
        (
            "READY 51 write-through",
            "disconnect",
            Some("worker disconnected"),
            prefix,
        ),
        ("READY 51 write-through", "ACK 2 4 1", None, prefix),
    ] {
        let result =
            drive_scripted_worker(&log, &script, "2", "ack", &[reply, "none", "0", identity]);
        assert_eq!(result.status.success(), error.is_none(), "{result:?}");
        let mut expected = format!("WDB-CUT-1 51\n{recorded}");
        if let Some(reason) = error {
            assert!(
                String::from_utf8_lossy(&result.stderr).contains(reason),
                "{result:?}"
            );
            assert!(result.stdout.is_empty());
        } else {
            expected.push_str("ACK 2 4 1\nCUT 2 ack\n");
            assert_eq!(
                String::from_utf8(result.stdout).unwrap().trim_end(),
                "CUT_READY step=2 phase=ack"
            );
        }
        assert_eq!(fs::read_to_string(&log).unwrap(), expected);
        fs::remove_file(&log).unwrap();
    }
}

#[test]
fn cli_dispatch_checks_commands_and_numbers_before_creating_files() {
    let dir = std::env::temp_dir().join(format!("wdb-power-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let file = dir.join("trial");
    let ledger = dir.join("ledger");
    let db = file.to_str().unwrap();
    let log = ledger.to_str().unwrap();
    let seed = "18446744073709551615";
    for (args, reason) in [
        (vec![], "usage: power-cut"),
        (vec!["unknown", db], "usage: power-cut"),
        (vec!["unknown", db, "51"], "usage: power-cut"),
        (
            vec!["unknown", log, "51", "1", "complete", BIN],
            "usage: power-cut",
        ),
        (vec!["init", db, "18446744073709551616"], "PosOverflow"),
        (
            vec!["drive", log, "bad", "1", "complete", BIN],
            "InvalidDigit",
        ),
        (
            vec!["drive", log, seed, "bad", "complete", BIN],
            "InvalidDigit",
        ),
    ] {
        let result = run(&args);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(result.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
        assert!(!file.exists() && !ledger.exists());
    }
    #[cfg(unix)]
    let invalid = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xff])
    };
    #[cfg(windows)]
    let invalid = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xd800])
    };
    for (args, at) in [
        (vec!["init", db, seed], 2),
        (vec!["drive", log, seed, "1", "complete", BIN], 2),
        (vec!["drive", log, seed, "1", "complete", BIN], 3),
        (vec!["drive", log, seed, "1", "complete", BIN], 4),
    ] {
        let mut args: Vec<std::ffi::OsString> = args.into_iter().map(Into::into).collect();
        args[at] = invalid.clone();
        let result = Command::new(BIN).args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("expected UTF-8"),
            "{result:?}"
        );
        assert!(!file.exists() && !ledger.exists());
    }
    pass(&["init", db, seed]);
    let ready = run(&["worker", db]);
    assert!(ready.status.success());
    let mode = if cfg!(windows) {
        "write-through"
    } else {
        "native"
    };
    assert_eq!(
        String::from_utf8(ready.stdout).unwrap().trim_end(),
        format!("READY {seed} {mode}")
    );
    pass(&["drive", log, seed, "1", "complete", BIN, "worker", db]);
    pass(&["verify", log, db]);
    assert_eq!(
        fs::read_to_string(ledger).unwrap(),
        format!("WDB-CUT-1 {seed}\nREADY {seed} {mode}\nSEND 1\nACK 1 3 0\n")
    );
}

#[cfg(unix)]
#[test]
fn cli_preserves_native_path_and_child_argument_bytes() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let dir = std::env::temp_dir().join(format!("wdb-native-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let db = dir.join(OsStr::from_bytes(b"trial-\xff"));
    let ledger = dir.join(OsStr::from_bytes(b"ledger-\xfe"));
    let invalid = OsStr::from_bytes(b"\xff");
    let invoke = |args: &[&OsStr]| Command::new(BIN).args(args).output().unwrap();
    let ascii_ledger = dir.join("child-ledger");
    let child = invoke(&[
        "drive".as_ref(),
        ascii_ledger.as_ref(),
        "51".as_ref(),
        "1".as_ref(),
        "complete".as_ref(),
        "sh".as_ref(),
        "-c".as_ref(),
        r#"test "$1" = "$(printf '\377')" || exit 23
printf 'READY 51 native\n'
read -r request && test "$request" = '1 complete' && printf 'ACK 1 3 0\n'"#
            .as_ref(),
        "worker".as_ref(),
        invalid,
    ]);
    assert!(child.status.success(), "{child:?}");
    assert_eq!(
        fs::read(ascii_ledger).unwrap(),
        b"WDB-CUT-1 51\nREADY 51 native\nSEND 1\nACK 1 3 0\n"
    );
    let init = invoke(&["init".as_ref(), db.as_ref(), "51".as_ref()]);
    #[cfg(target_os = "macos")]
    if !init.status.success() {
        // APFS rejects malformed UTF-8 filenames with EILSEQ.
        assert_eq!(
            fs::File::create_new(&db).unwrap_err().raw_os_error(),
            Some(92)
        );
        assert_eq!(init.status.code(), Some(1));
        assert_eq!(
            String::from_utf8(init.stderr).unwrap().trim_end(),
            "Error: Io"
        );
        return;
    }
    assert!(init.status.success(), "{init:?}");
    let driven = invoke(&[
        "drive".as_ref(),
        ledger.as_ref(),
        "51".as_ref(),
        "1".as_ref(),
        "complete".as_ref(),
        BIN.as_ref(),
        "worker".as_ref(),
        db.as_ref(),
    ]);
    assert!(driven.status.success(), "{driven:?}");
    let verify = invoke(&["verify".as_ref(), ledger.as_ref(), db.as_ref()]);
    assert!(verify.status.success(), "{verify:?}");
}

#[test]
fn two_worker_cycles_reopen_with_exact_receipts_payloads_and_bookmarks() {
    // Fixed FNV-1a fingerprints over all 32 KiB, derived independently of the worker.
    let edits: [(u64, u64); 4] = [
        (1, 0xdb2f94e3fda7a388),
        (3, 0xa6abccbf795bf7d0),
        (5, 0x1f6b2732e553bc92),
        (7, 0x1010245be946e430),
    ];
    let dir = std::env::temp_dir().join(format!("wdb-worker-cycles-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let mode = if cfg!(windows) {
        "write-through"
    } else {
        "native"
    };
    let mut receipts = format!("WDB-CUT-1 451\nREADY 451 {mode}\n");
    // (last command, ACK id, retained id and the step whose data it preserves).
    for (step, ack_id, retained) in [
        (1, 0, None),
        (2, 1, Some((1, 1))),
        (3, 0, Some((1, 1))),
        (4, 1, None),
        (5, 0, None),
        (6, 2, Some((2, 5))),
        (7, 0, Some((2, 5))),
        (8, 2, None),
    ] {
        let db_path = dir.join(format!("trial-{step}"));
        let log_path = dir.join(format!("ledger-{step}"));
        let db = db_path.to_str().unwrap();
        let log = log_path.to_str().unwrap();
        pass(&["init", db, "451"]);
        pass(&[
            "drive",
            log,
            "451",
            &step.to_string(),
            "complete",
            BIN,
            "worker",
            db,
        ]);
        receipts.push_str(&format!("SEND {step}\nACK {step} {} {ack_id}\n", step + 2));
        assert_eq!(fs::read_to_string(log).unwrap(), receipts);

        let view = ReadOnlyDatabase::open_file(&db_path, Limits::default().into()).unwrap();
        view.check().unwrap();
        let c = view.collection_id(1);
        let check = |root: weekend_db::Snapshot<'_>, through: u64| {
            assert_eq!(root.revision(), through + 2);
            let applied = &edits[..through.div_ceil(2) as usize];
            assert_eq!(root.count(c).unwrap(), applied.len() + 2);
            assert_eq!(root.get(c, b"trial").unwrap().unwrap().as_u64(), Ok(451));
            for &(edit, _) in applied {
                assert_eq!(
                    root.get(c, &edit.to_be_bytes()).unwrap().unwrap().as_u64(),
                    Ok(edit)
                );
            }
            let current = root.get(c, b"current").unwrap().unwrap();
            let bytes = current.as_bytes().unwrap();
            assert_eq!(bytes.len(), 32 * 1024);
            let fingerprint = bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            assert_eq!(fingerprint, applied.last().unwrap().1);
        };
        check(view.snapshot(), step);
        let ids = view.retained_ids().unwrap();
        if let Some((id, through)) = retained {
            assert_eq!(ids, [id]);
            check(view.retained_snapshot(id).unwrap(), through);
        } else {
            assert!(ids.is_empty());
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace with syscall injection and file descriptor decoding"]
fn worker_never_acknowledges_a_failed_publication_flush() {
    use std::{io::Write, process::Stdio};
    let dir = std::env::temp_dir().join(format!("wdb-worker-sync-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let file = dir.join("trial");
    let trace = dir.join("trace");
    let log = dir.join("ledger");
    pass(&["init", file.to_str().unwrap(), "451"]);
    let original = fs::read(&file).unwrap();
    let fd = format!("<{}>", file.canonicalize().unwrap().display());
    let traced = |fault: Option<usize>| {
        let mut cmd =
            Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()));
        cmd.args(["-qq", "-yy", "-e", "trace=fsync,write"]);
        if let Some(n) = fault {
            cmd.args(["-e", &format!("inject=fsync:error=EIO:when={n}")]);
        }
        let mut child = cmd
            .arg("-o")
            .arg(&trace)
            .arg(BIN)
            .arg("worker")
            .arg(&file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"1 complete\n2 complete\n3 complete\n4 complete\n")
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let acks = ["ACK 1 3 0", "ACK 2 4 1", "ACK 3 5 0", "ACK 4 6 1"];
    let ok = traced(None);
    assert!(ok.status.success(), "{ok:?}");
    assert_eq!(
        String::from_utf8(ok.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [&["READY 451 native"][..], &acks].concat()
    );
    let baseline = fs::read_to_string(&trace).unwrap();
    let mut ordinal = 0;
    let mut completed = None;
    let mut barriers = 0;
    let mut schedule = Vec::new();
    for call in baseline.lines() {
        if call.starts_with("fsync(") {
            ordinal += 1;
            if let Some(step) = completed {
                assert!(call.contains(&fd) && call.ends_with("= 0"), "{call}");
                barriers += 1;
                schedule.push((ordinal, step, barriers));
            }
        } else if call.starts_with("write(1<") {
            if let Some(step) = completed {
                assert!(call.contains(acks[step]), "{call}");
                assert_eq!(barriers, 3);
                completed = Some(step + 1);
                barriers = 0;
            } else {
                assert!(call.contains("READY 451 native"), "{call}");
                completed = Some(0usize);
            }
        }
    }
    assert_eq!(completed, Some(4));
    assert_eq!(schedule.len(), 12);
    for (ordinal, completed, barrier) in schedule {
        fs::write(&file, &original).unwrap();
        let failed = traced(Some(ordinal));
        assert!(!failed.status.success(), "{failed:?}");
        let stderr = String::from_utf8(failed.stderr).unwrap();
        let calls = fs::read_to_string(&trace).unwrap();
        let inject = calls
            .lines()
            .filter(|s| s.starts_with("fsync("))
            .nth(ordinal - 1)
            .unwrap();
        assert!(
            inject.contains(&fd) && inject.contains("EIO") && inject.contains("INJECTED"),
            "{calls}"
        );
        let mut expected = String::from("READY 451 native\n");
        let mut receipts = String::from("WDB-CUT-1 451\nREADY 451 native\n");
        for (i, ack) in acks[..completed].iter().enumerate() {
            expected.push_str(&format!("{ack}\n"));
            receipts.push_str(&format!("SEND {}\n{ack}\n", i + 1));
        }
        assert_eq!(String::from_utf8(failed.stdout).unwrap(), expected);
        receipts.push_str(&format!("SEND {}\n", completed + 1));
        fs::write(&log, receipts).unwrap();
        pass(&["verify", log.to_str().unwrap(), file.to_str().unwrap()]);
        let view = ReadOnlyDatabase::open_file(&file, Limits::default().into()).unwrap();
        let revision = view.snapshot().revision();
        // Reopen in the same running kernel; dirty page-cache bytes are still visible.
        let recovered = completed + usize::from(barrier > 1);
        assert_eq!(revision, recovered as u64 + 2);
        let ids = view.retained_ids().unwrap();
        assert_eq!(
            ids.as_slice(),
            if matches!(recovered, 2 | 3) {
                &[1][..]
            } else {
                &[][..]
            }
        );
        assert_eq!(
            stderr.trim(),
            if barrier == 1 {
                "Error: Io"
            } else {
                "Error: OutcomeUnknown"
            }
        );
        println!(
            "worker step {} flush {barrier}: {} reopened revision {revision} retained {:?}",
            completed + 1,
            stderr.trim(),
            ids
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace with syscall injection and file descriptor decoding"]
fn trial_initialization_reports_each_failed_flush_and_reopens_the_expected_revision() {
    use weekend_db::{Error, storage::inspect_file};
    let dir = std::env::temp_dir().join(format!("wdb-init-sync-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let db = dir.join("trial");
    let trace = dir.join("trace");
    let traced = |fault: Option<usize>| {
        let mut cmd =
            Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()));
        cmd.args(["-qq", "-yy", "-e", "trace=fsync"]);
        if let Some(n) = fault {
            cmd.args(["-e", &format!("inject=fsync:error=EIO:when={n}")]);
        }
        cmd.arg("-o")
            .arg(&trace)
            .arg(BIN)
            .arg("init")
            .arg(&db)
            .arg("51")
            .output()
            .unwrap()
    };
    let ok = traced(None);
    assert!(ok.status.success(), "{ok:?}");
    let file_fd = format!("<{}>", db.canonicalize().unwrap().display());
    let dir_fd = format!("<{}>", dir.canonicalize().unwrap().display());
    let baseline = fs::read_to_string(&trace).unwrap();
    let calls: Vec<_> = baseline
        .lines()
        .filter(|s| s.starts_with("fsync("))
        .collect();
    // File and parent creation syncs, then three barriers each for the
    // initial root, the collection and the transaction that stores the seed.
    let cases = [
        (Error::Io, None),
        (Error::Io, None),
        (Error::Io, None),
        (Error::OutcomeUnknown, Some((0, false))),
        (Error::OutcomeUnknown, Some((0, true))),
        (Error::Io, Some((0, true))),
        (Error::OutcomeUnknown, Some((1, false))),
        (Error::OutcomeUnknown, Some((1, true))),
        (Error::Io, Some((1, true))),
        (Error::OutcomeUnknown, Some((2, false))),
        (Error::OutcomeUnknown, Some((2, true))),
    ];
    assert_eq!(calls.len(), cases.len());
    for (i, (expected, recovered)) in cases.into_iter().enumerate() {
        let fd = if i == 1 { &dir_fd } else { &file_fd };
        assert!(
            calls[i].contains(fd) && calls[i].ends_with("= 0"),
            "{}",
            calls[i]
        );
        fs::remove_file(&db).unwrap();
        let failed = traced(Some(i + 1));
        assert_eq!(failed.status.code(), Some(1), "{failed:?}");
        assert!(failed.stdout.is_empty());
        assert_eq!(
            String::from_utf8(failed.stderr).unwrap().trim_end(),
            format!("Error: {expected:?}")
        );
        let calls = fs::read_to_string(&trace).unwrap();
        let event = calls
            .lines()
            .filter(|s| s.starts_with("fsync("))
            .nth(i)
            .unwrap();
        assert!(
            event.contains(fd) && event.contains("EIO") && event.contains("INJECTED"),
            "{calls}"
        );
        let info = inspect_file(&db, Limits::default());
        let view = ReadOnlyDatabase::open_file(&db, Limits::default().into());
        if let Some((revision, witnessed)) = recovered {
            let info = info.unwrap();
            assert_eq!((info.revision, info.witnessed), (revision, witnessed));
            let view = view.unwrap();
            view.check().unwrap();
            let root = view.snapshot();
            assert_eq!(root.revision(), revision);
            assert!(view.retained_ids().unwrap().is_empty());
            let c = view.collection_id(1);
            match revision {
                0 => assert_eq!(root.count(c), Err(Error::NotFound)),
                1 => assert_eq!(root.count(c), Ok(0)),
                2 => {
                    assert_eq!(root.count(c), Ok(1));
                    assert_eq!(root.get(c, b"trial").unwrap().unwrap().as_u64(), Ok(51));
                }
                _ => unreachable!(),
            }
        } else {
            assert_eq!(info.err(), Some(Error::Corrupt));
            assert_eq!(view.err(), Some(Error::Corrupt));
        }
        println!("init flush {}: {expected:?}, reopened {recovered:?}", i + 1);
    }
}

#[cfg(unix)]
#[test]
fn controller_preserves_the_previous_ack_when_the_worker_closes_its_request_pipe() {
    let dir = std::env::temp_dir().join(format!("wdb-closed-request-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let log = dir.join("ledger");
    // Close the read end before issuing ACK 1. Receiving that receipt orders
    // the close before the controller writes request 2, independent of scheduling.
    let result = run(&[
        "drive",
        log.to_str().unwrap(),
        "51",
        "2",
        "ack",
        "sh",
        "-c",
        r#"printf 'READY 51 native\n'
read -r request && test "$request" = "1 complete" || exit 23
exec 0<&-
printf 'ACK 1 3 0\n'"#,
    ]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("kind: BrokenPipe"),
        "{result:?}"
    );
    assert!(result.stdout.is_empty());
    assert_eq!(
        fs::read(log).unwrap(),
        b"WDB-CUT-1 51\nREADY 51 native\nSEND 1\nACK 1 3 0\nSEND 2\n"
    );
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace with syscall injection"]
fn controller_reaps_its_worker_and_propagates_wait_failure() {
    let dir = std::env::temp_dir().join(format!("wdb-controller-exit-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let trace = dir.join("trace");
    let ledger = dir.join("ledger");
    let pid = dir.join("pid");
    for (wrong_reply, fail_wait) in [(false, false), (true, false), (false, true)] {
        let mut cmd =
            Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()));
        cmd.args(["-qq", "-e", "trace=wait4,kill"]);
        if fail_wait {
            cmd.args(["-e", "inject=wait4:error=ECHILD:when=1"]);
        }
        let output = cmd
            .arg("-o")
            .arg(&trace)
            .arg(BIN)
            .arg("drive")
            .arg(&ledger)
            .args([
                "51",
                "1",
                "complete",
                "sh",
                "-c",
                r#"
echo $$ > "$1"
echo 'READY 51 native'
read -r request && test "$request" = '1 complete' || exit 23
if test "$2" = wrong; then
    echo 'bad'
    exec sleep 5
fi
echo 'ACK 1 3 0'
"#,
                "worker",
            ])
            .arg(&pid)
            .arg(if wrong_reply { "wrong" } else { "right" })
            .output()
            .unwrap();
        let pid: u32 = fs::read_to_string(&pid).unwrap().trim().parse().unwrap();
        let trace = fs::read_to_string(&trace).unwrap();
        let calls: Vec<_> = trace
            .lines()
            .filter(|line| line.starts_with("kill(") || line.starts_with("wait4("))
            .collect();
        assert_eq!(calls.len(), 1 + usize::from(wrong_reply), "{trace}");
        if wrong_reply {
            assert!(
                calls[0].starts_with(&format!("kill({pid}, SIGKILL)")) && calls[0].ends_with("= 0"),
                "{trace}"
            );
        }
        let wait = calls.last().unwrap();
        assert!(wait.starts_with(&format!("wait4({pid}, ")), "{trace}");
        if fail_wait {
            assert!(
                wait.contains("ECHILD") && wait.contains("INJECTED"),
                "{trace}"
            );
        } else {
            assert!(wait.ends_with(&format!("= {pid}")), "{trace}");
            assert!(
                wait.contains(if wrong_reply {
                    "WTERMSIG(s) == SIGKILL"
                } else {
                    "WEXITSTATUS(s) == 0"
                }),
                "{trace}"
            );
        }
        assert_eq!(
            output.status.code(),
            Some(i32::from(wrong_reply || fail_wait)),
            "{output:?}"
        );
        let error = String::from_utf8(output.stderr).unwrap();
        if fail_wait {
            assert!(
                error.contains("code: 10") && error.contains("No child processes"),
                "{error}"
            );
        } else if wrong_reply {
            assert_eq!(error.trim_end(), "Error: \"unexpected reply: bad\"");
        } else {
            assert!(error.is_empty(), "{error}");
        }
        assert!(output.stdout.is_empty());
        let ack = if wrong_reply { "" } else { "ACK 1 3 0\n" };
        assert_eq!(
            fs::read_to_string(&ledger).unwrap(),
            format!("WDB-CUT-1 51\nREADY 51 native\nSEND 1\n{ack}")
        );
        fs::remove_file(&ledger).unwrap();
        println!("worker cleanup wrong_reply={wrong_reply} fail_wait={fail_wait} verified");
    }
}

#[test]
fn a_closed_output_channel_reports_failure_and_preserves_the_recoverable_root() {
    use std::{
        io::{BufRead, BufReader, Write},
        process::Stdio,
        time::{Duration, Instant},
    };
    let dir = std::env::temp_dir().join(format!("wdb-output-channel-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = RemoveDirectory(&dir);
    let mode = if cfg!(windows) {
        "write-through"
    } else {
        "native"
    };
    let ready = format!("READY 51 {mode}");
    let closed_output = || {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        Stdio::from(writer)
    };
    let failed = |output: Output, reason: &str| {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(reason),
            "{output:?}"
        );
    };

    for (phase, revision) in [("ready", 2), ("before-1", 2), ("after-3", 3), ("ack", 3)] {
        let file = dir.join(phase);
        pass(&["init", file.to_str().unwrap(), "51"]);
        let mut child = Command::new(BIN)
            .arg("worker")
            .arg(&file)
            .stdin(Stdio::piped())
            .stdout(if phase == "ready" {
                closed_output()
            } else {
                Stdio::piped()
            })
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if phase != "ready" {
            let mut reader = BufReader::new(child.stdout.take().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert_eq!(line.trim_end(), ready);
            drop(reader);
            writeln!(child.stdin.take().unwrap(), "1 {phase}").unwrap();
        }
        drop(child.stdin.take());
        let deadline = Instant::now() + Duration::from_secs(10);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("worker parked without reporting {phase}");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        if phase == "before-1" || phase == "after-3" {
            let diagnostic = if phase == "before-1" {
                "Error: Io"
            } else {
                "Error: OutcomeUnknown"
            };
            failed(output, diagnostic);
        } else {
            failed(output, "BrokenPipe");
        }
        let db = ReadOnlyDatabase::open_file(&file, Limits::default().into()).unwrap();
        db.check().unwrap();
        assert_eq!(db.snapshot().revision(), revision);
        assert!(db.retained_ids().unwrap().is_empty());
    }

    let file = dir.join("cut");
    let ledger = dir.join("ledger");
    pass(&["init", file.to_str().unwrap(), "51"]);
    let cut = Command::new(BIN)
        .arg("drive")
        .arg(&ledger)
        .args(["51", "2", "ack", BIN, "worker"])
        .arg(&file)
        .stdout(closed_output())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    failed(cut, "BrokenPipe");
    assert_eq!(
        fs::read_to_string(&ledger).unwrap(),
        format!("WDB-CUT-1 51\n{ready}\nSEND 1\nACK 1 3 0\nSEND 2\nACK 2 4 1\nCUT 2 ack\n")
    );
    pass(&["verify", ledger.to_str().unwrap(), file.to_str().unwrap()]);
    let verify = Command::new(BIN)
        .arg("verify")
        .arg(ledger)
        .arg(file)
        .stdout(closed_output())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    failed(verify, "BrokenPipe");
}
