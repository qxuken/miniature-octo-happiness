use super::ledger;
use std::{fmt::Write, fs, path::PathBuf};

struct TrialFile(PathBuf);

impl TrialFile {
    fn new(label: &str) -> Self {
        Self(std::env::temp_dir().join(format!("wdb-ledger-{label}-{}", std::process::id())))
    }

    fn write(&self, data: &str) {
        fs::write(&self.0, data).unwrap();
    }
}

impl Drop for TrialFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn header_and_identity_are_required_before_accepting_any_receipts() {
    let path = TrialFile::new("header");
    assert_eq!(
        ledger(&path.0)
            .unwrap_err()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    for mode in ["native", "write-through"] {
        path.write(&format!("WDB-CUT-1 51\nREADY 51 {mode}\n"));
        assert_eq!(ledger(&path.0).unwrap(), (51, 0, 0, None));
    }
    for (data, expected) in [
        ("WDB-CUT-1 51\nREADY 51 native", "truncated ledger"),
        ("WDB-CUT-2 51\nREADY 51 native\n", "invalid header"),
        ("WDB-CUT-1 51\n", "missing worker identity"),
        ("WDB-CUT-1 51\nREADY 50 native\n", "invalid worker identity"),
        ("WDB-CUT-1 51\nREADY 51 other\n", "invalid worker identity"),
    ] {
        path.write(data);
        assert_eq!(ledger(&path.0).unwrap_err().to_string(), expected);
    }
    path.write("WDB-CUT-1 bad\nREADY 51 native\n");
    assert!(ledger(&path.0).unwrap_err().is::<std::num::ParseIntError>());
}

#[test]
fn sends_and_receipts_are_sequential_with_only_one_in_flight_and_a_4096_step_cap() {
    let path = TrialFile::new("sequence");
    let mut data = String::from("WDB-CUT-1 51\nREADY 51 write-through\n");
    for (entries, reason) in [
        ("SEND 2\n", "SEND 2"),
        ("SEND 1\nSEND 2\n", "SEND 2"),
        ("SEND 1\nACK 1 4 0\n", "ACK 1 4 0"),
        ("SEND 1\nACK 1 3 0\nACK 1 3 0\n", "ACK 1 3 0"),
    ] {
        path.write(&format!("{data}{entries}"));
        assert_eq!(
            ledger(&path.0).unwrap_err().to_string(),
            format!("invalid ledger entry: {reason}")
        );
    }
    for n in 1u64..=4096 {
        let id = match n % 4 {
            2 => n / 4 + 1,
            0 => n / 4,
            _ => 0,
        };
        writeln!(data, "SEND {n}\nACK {n} {} {id}", n + 2).unwrap();
    }
    path.write(&data);
    assert_eq!(ledger(&path.0).unwrap(), (51, 4096, 4096, None));
    data.push_str("SEND 4097\n");
    path.write(&data);
    assert_eq!(
        ledger(&path.0).unwrap_err().to_string(),
        "invalid ledger entry: SEND 4097"
    );
}

#[test]
fn verification_checks_current_and_retained_payloads_independently() {
    use super::{Database, ReadOnlyDatabase, check_root, init, options, payload, verify};

    let log = TrialFile::new("payload-receipts");
    log.write(
        "WDB-CUT-1 51\nREADY 51 native\nSEND 1\nACK 1 3 0\nSEND 2\nACK 2 4 1\nSEND 3\nACK 3 5 0\n",
    );
    for (damage_current, damage_retained) in [(false, false), (true, false), (false, true)] {
        let image = TrialFile::new("payload-image");
        init(&image.0, 51, options()).unwrap();
        let db = Database::open_file_with_options(&image.0, options()).unwrap();
        let c = db.collection_id(1);
        for (step, damage) in [(1u64, damage_retained), (3, damage_current)] {
            let mut bytes = payload(51, step);
            if damage {
                bytes[16_384] ^= 1;
            }
            let mut tx = db.begin();
            tx.put(c, &step.to_be_bytes(), &db.unsigned(step).unwrap())
                .unwrap();
            tx.put(c, b"current", &db.bytes(&bytes).unwrap()).unwrap();
            tx.commit().unwrap();
            if step == 1 {
                assert_eq!(db.retain_snapshot(&db.snapshot()).unwrap(), 1);
            }
        }
        drop(db);
        let view = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        view.check().unwrap();
        for (snapshot, step, damaged) in [
            (view.snapshot(), 3, damage_current),
            (view.retained_snapshot(1).unwrap(), 1, damage_retained),
        ] {
            let result = check_root(&view, snapshot, 51, step);
            if damaged {
                assert_eq!(result.unwrap_err().to_string(), "payload mismatch");
            } else {
                result.unwrap();
            }
        }
        drop(view);
        let verified = verify(&log.0, &image.0);
        if damage_current || damage_retained {
            assert_eq!(verified.unwrap_err().to_string(), "payload mismatch");
        } else {
            verified.unwrap();
        }
    }
}

#[test]
fn root_checks_distinguish_revision_count_seed_keys_types_and_edit_values() {
    use super::{Database, ReadOnlyDatabase, check_root, options, payload};
    let mismatch = "root revision, row count or trial mismatch";
    for (change, expected) in [
        ("original", None),
        ("later revision", Some(mismatch)),
        ("extra row", Some(mismatch)),
        ("wrong seed", Some(mismatch)),
        ("missing trial", Some("missing trial")),
        ("trial type", Some("type")),
        ("missing edit", Some("missing edit")),
        ("edit type", Some("type")),
        ("edit value", Some("edit mismatch")),
        ("missing payload", Some("missing payload")),
        ("payload type", Some("type")),
    ] {
        let image = TrialFile::new("root-fields");
        {
            let db = Database::create_file_with_options(&image.0, options()).unwrap();
            let c = db.create_collection().unwrap();
            let mut tx = db.begin();
            let trial = match change {
                "trial type" => db.bytes(b"51"),
                "wrong seed" => db.unsigned(52),
                _ => db.unsigned(51),
            }
            .unwrap();
            tx.put(
                c,
                if change == "missing trial" {
                    b"other"
                } else {
                    b"trial"
                },
                &trial,
            )
            .unwrap();
            tx.commit().unwrap();
            let mut tx = db.begin();
            let edit = match change {
                "edit type" => db.bytes(b"1"),
                "edit value" => db.unsigned(2),
                _ => db.unsigned(1),
            }
            .unwrap();
            let key = if change == "missing edit" { 2u64 } else { 1 };
            tx.put(c, &key.to_be_bytes(), &edit).unwrap();
            let current = if change == "payload type" {
                db.unsigned(1)
            } else {
                db.bytes(&payload(51, 1))
            }
            .unwrap();
            tx.put(
                c,
                if change == "missing payload" {
                    b"other"
                } else {
                    b"current"
                },
                &current,
            )
            .unwrap();
            if change == "extra row" {
                tx.put(c, b"extra", &edit).unwrap();
            }
            tx.commit().unwrap();
            if change == "later revision" {
                db.retain_snapshot(&db.snapshot()).unwrap();
            }
        }
        let view = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        view.check().unwrap();
        let result = check_root(&view, view.snapshot(), 51, 1);
        match expected {
            None => result.unwrap(),
            Some("type") => assert_eq!(
                result.unwrap_err().downcast_ref(),
                Some(&weekend_db::Error::Type),
                "{change}"
            ),
            Some(message) => assert_eq!(result.unwrap_err().to_string(), message, "{change}"),
        }
    }
}

#[test]
fn step_zero_has_only_the_seed_and_a_retain_keeps_the_prior_edits_payload() {
    use super::{Database, ReadOnlyDatabase, check_root, init, options, payload};
    let image = TrialFile::new("zero-to-retain");
    init(&image.0, 51, options()).unwrap();
    {
        let db = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        check_root(&db, db.snapshot(), 51, 0).unwrap();
    }
    {
        let db = Database::open_file_with_options(&image.0, options()).unwrap();
        let c = db.collection_id(1);
        let mut tx = db.begin();
        tx.put(c, &1u64.to_be_bytes(), &db.unsigned(1).unwrap())
            .unwrap();
        tx.put(c, b"current", &db.bytes(&payload(51, 1)).unwrap())
            .unwrap();
        tx.commit().unwrap();
        db.retain_snapshot(&db.snapshot()).unwrap();
    }
    let db = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
    check_root(&db, db.snapshot(), 51, 2).unwrap();
    check_root(&db, db.retained_snapshot(1).unwrap(), 51, 1).unwrap();
}

#[test]
fn verify_reports_ledger_open_full_check_and_missing_seed_errors() {
    use super::{Database, ReadOnlyDatabase, init, options, payload, verify};
    use weekend_db::Error;
    let log = TrialFile::new("preflight-ledger");
    let image = TrialFile::new("preflight-image");
    let result = || verify(&log.0, &image.0);
    assert_eq!(
        result()
            .unwrap_err()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    log.write("WDB-CUT-1 51\nREADY 51 native\n");
    assert_eq!(result().unwrap_err().downcast_ref(), Some(&Error::NotFound));
    drop(Database::create_file_with_options(&image.0, options()).unwrap());
    assert_eq!(result().unwrap_err().to_string(), "missing seed");
    {
        let db = Database::open_file_with_options(&image.0, options()).unwrap();
        let collection = db.create_collection().unwrap();
        db.drop_collection(collection).unwrap();
    }
    // At the expected revision, a valid image can still lack collection one.
    assert_eq!(result().unwrap_err().downcast_ref(), Some(&Error::NotFound));
    fs::remove_file(&image.0).unwrap();
    init(&image.0, 51, options()).unwrap();
    result().unwrap();

    let mut bytes = Vec::new();
    for part in 1..=32 {
        bytes.extend(payload(51, part));
    }
    {
        let db = Database::open_file_with_options(&image.0, options()).unwrap();
        let mut tx = db.begin();
        tx.put(db.collection_id(1), b"current", &db.bytes(&bytes).unwrap())
            .unwrap();
        tx.commit().unwrap();
    }
    let marker = &bytes[16_384..16_416];
    let mut raw = fs::read(&image.0).unwrap();
    let offsets: Vec<_> = raw
        .windows(marker.len())
        .enumerate()
        .filter_map(|(i, w)| (w == marker).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 1);
    raw[offsets[0]] ^= 1;
    fs::write(&image.0, raw).unwrap();
    {
        // Bind the error to the full check after a successful witnessed open.
        let db = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        assert_eq!(db.check(), Err(Error::Corrupt));
    }
    assert_eq!(result().unwrap_err().downcast_ref(), Some(&Error::Corrupt));
}

#[test]
fn root_field_reads_propagate_io_failures_after_full_verification() {
    use super::{Database, ReadOnlyDatabase, check_root, options, payload};
    use weekend_db::{
        Error,
        storage::{Fault, IoKind, SimulatedDisk},
    };
    let disk = SimulatedDisk::new().unwrap();
    {
        let db = Database::create_on_with_options(disk.clone(), [51; 16], options()).unwrap();
        let c = db.create_collection().unwrap();
        let mut seed = db.begin();
        seed.put(c, b"trial", &db.unsigned(51).unwrap()).unwrap();
        seed.commit().unwrap();
        let mut edit = db.begin();
        edit.put(c, &1u64.to_be_bytes(), &db.unsigned(1).unwrap())
            .unwrap();
        edit.put(c, b"current", &db.bytes(&payload(51, 1)).unwrap())
            .unwrap();
        edit.commit().unwrap();
    }
    let open = || {
        let db = ReadOnlyDatabase::open_on(disk.clone(), options()).unwrap();
        db.check().unwrap();
        db
    };
    let mut reads = Vec::new();
    {
        let db = open();
        disk.arm(usize::MAX, Fault::Error);
        for key in [b"trial".as_slice(), &1u64.to_be_bytes(), b"current"] {
            let start = disk.trace().unwrap().len();
            db.snapshot()
                .get(db.collection_id(1), key)
                .unwrap()
                .unwrap();
            let trace = disk.trace().unwrap();
            let read = trace[start..]
                .iter()
                .position(|e| e.kind == IoKind::Read)
                .expect("field lookup reads the image")
                + start;
            reads.push((read, trace[read]));
        }
        disk.clear_fault();
    }
    for (step, event) in reads {
        let db = open();
        disk.arm(step, Fault::Error);
        assert_eq!(
            check_root(&db, db.snapshot(), 51, 1)
                .unwrap_err()
                .downcast_ref(),
            Some(&Error::Io)
        );
        assert_eq!(disk.trace().unwrap().last(), Some(&event));
        disk.clear_fault();
        check_root(&db, db.snapshot(), 51, 1).unwrap();
    }
}

#[test]
fn worker_replies_require_a_complete_line_and_preserve_protocol_bytes() {
    use super::response;

    for ending in ["\n", "\r\n"] {
        let lines = format!("READY 51 native{ending}ACK 1 3 0{ending}");
        let mut input = lines.as_bytes();
        assert_eq!(response(&mut input).unwrap(), "READY 51 native");
        assert_eq!(response(&mut input).unwrap(), "ACK 1 3 0");
        assert_eq!(
            response(&mut input).unwrap_err().to_string(),
            "worker disconnected"
        );
    }
    for partial in ["READY 51 native", "ACK 1 3 0", "BOUNDARY data\r"] {
        assert_eq!(
            response(&mut partial.as_bytes()).unwrap_err().to_string(),
            "truncated worker reply"
        );
    }
    assert_eq!(response(&mut &b"ACK 1 3 0 \n"[..]).unwrap(), "ACK 1 3 0 ");
    let invalid = response(&mut &b"\xff\n"[..]).unwrap_err();
    assert_eq!(
        invalid.downcast_ref::<std::io::Error>().unwrap().kind(),
        std::io::ErrorKind::InvalidData
    );
}

#[test]
fn controller_validates_inputs_before_creating_a_fresh_ledger_and_starting_the_worker() {
    use std::io::{Error, ErrorKind};

    let log = TrialFile::new("drive-admission");
    // Use a missing sibling so every host reports NotFound for process creation.
    let executable = log.0.with_extension("missing-worker.exe");
    let command = [executable.clone().into_os_string()];
    assert!(!executable.exists());
    for (steps, args) in [(0, &command[..]), (4097, &command), (1, &[][..])] {
        let err = super::drive(&log.0, 51, steps, "complete", args).unwrap_err();
        assert_eq!(
            err.to_string(),
            "expected 1..4096 steps and a worker command"
        );
        assert!(!log.0.exists());
    }
    let err = super::drive(&log.0, 51, 1, "before-4", &command).unwrap_err();
    assert_eq!(
        err.to_string(),
        "phase must be complete, ack, before-1..3 or after-1..3"
    );
    assert!(!log.0.exists());

    log.write("existing evidence\n");
    let err = super::drive(&log.0, 51, 1, "complete", &command).unwrap_err();
    assert_eq!(
        err.downcast_ref::<Error>().unwrap().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read(&log.0).unwrap(), b"existing evidence\n");
    fs::remove_file(&log.0).unwrap();

    for steps in [1, 4096] {
        let err = super::drive(&log.0, 51, steps, "complete", &command).unwrap_err();
        assert_eq!(
            err.downcast_ref::<Error>().unwrap().kind(),
            ErrorKind::NotFound
        );
        assert_eq!(fs::read(&log.0).unwrap(), b"WDB-CUT-1 51\n");
        fs::remove_file(&log.0).unwrap();
    }
}

#[test]
fn report_finishes_the_line_before_flushing_and_propagates_either_error() {
    use std::io::{self, Write};
    struct Output {
        capacity: usize,
        bytes: Vec<u8>,
        flushes: usize,
        fail_flush: bool,
    }
    impl Write for Output {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let count = (self.capacity - self.bytes.len()).min(buf.len());
            if count == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            self.bytes.extend_from_slice(&buf[..count]);
            Ok(count)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            if self.fail_flush {
                Err(io::ErrorKind::BrokenPipe.into())
            } else {
                Ok(())
            }
        }
    }
    let expected = b"ACK 1 3 0\n";
    for capacity in 0..=expected.len() {
        for fail_flush in [false, true] {
            let mut output = Output {
                capacity,
                bytes: Vec::new(),
                flushes: 0,
                fail_flush,
            };
            let result = super::write_report(&mut output, format_args!("ACK {} 3 0", 1));
            assert_eq!(output.bytes, expected[..capacity]);
            assert_eq!(output.flushes, usize::from(capacity == expected.len()));
            let error = if capacity < expected.len() {
                Some(io::ErrorKind::WriteZero)
            } else if fail_flush {
                Some(io::ErrorKind::BrokenPipe)
            } else {
                None
            };
            assert_eq!(result.err().map(|e| e.kind()), error);
        }
    }
}

use weekend_db as allocator_engine;
#[allow(dead_code)]
#[path = "../../tests/support/allocator.rs"]
mod allocator;

#[test]
fn refused_trial_writes_preserve_the_database_and_retry_from_the_same_root() {
    use super::{options, prepare_edit, prepare_seed};
    use std::sync::Arc;
    use weekend_db::{Database, Error};

    let path = TrialFile::new("stage-refusal");
    for edit in [false, true] {
        let allocator = Arc::new(allocator::TestAllocator::default());
        let opts = || options().with_allocator(allocator.handle());
        let db = Database::create_file_with_options(&path.0, opts()).unwrap();
        let c = db.create_collection().unwrap();
        if edit {
            prepare_seed(&db, c, 51).unwrap().commit().unwrap();
            prepare_edit(&db, c, 51, 1).unwrap().commit().unwrap();
            db.retain_snapshot(&db.snapshot()).unwrap();
        }
        let revision = db.snapshot().revision();
        drop(db);
        let original = fs::read(&path.0).unwrap();
        let prepare = |db: &Database| -> weekend_db::Result<()> {
            let c = db.collection_id(1);
            if edit {
                prepare_edit(db, c, 51, 3)?;
            } else {
                prepare_seed(db, c, 51)?;
            }
            Ok(())
        };
        let db = Database::open_file_with_options(&path.0, opts()).unwrap();
        let start = allocator.requests();
        prepare(&db).unwrap();
        let requests = allocator.requests() - start;
        assert!(requests > 0);
        drop(db);
        for allowance in 0..requests {
            let db = Database::open_file_with_options(&path.0, opts()).unwrap();
            let (result, attempts) = allocator.count_with_refusal(allowance, || prepare(&db));
            assert!(attempts > allowance);
            assert_eq!(
                result,
                Err(Error::OutOfMemory),
                "edit={edit} allowance={allowance}"
            );
            assert_eq!(db.snapshot().revision(), revision);
            drop(db);
            assert_eq!(fs::read(&path.0).unwrap(), original);
        }
        let db = Database::open_file_with_options(&path.0, opts()).unwrap();
        let c = db.collection_id(1);
        assert_eq!(db.snapshot().revision(), revision);
        if edit {
            assert_eq!(db.retained_ids().unwrap(), [1]);
            let retained = db.retained_snapshot(1).unwrap();
            assert_eq!(
                retained
                    .get(c, b"current")
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                super::payload(51, 1)
            );
            assert!(db.snapshot().get(c, &3u64.to_be_bytes()).unwrap().is_none());
            prepare_edit(&db, c, 51, 3).unwrap().commit().unwrap();
            assert_eq!(
                db.snapshot()
                    .get(c, b"current")
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                super::payload(51, 3)
            );
            assert!(retained.get(c, &3u64.to_be_bytes()).unwrap().is_none());
        } else {
            assert_eq!(db.snapshot().count(c), Ok(0));
            prepare_seed(&db, c, 51).unwrap().commit().unwrap();
            assert_eq!(
                db.snapshot().get(c, b"trial").unwrap().unwrap().as_u64(),
                Ok(51)
            );
        }
        assert_eq!(db.snapshot().revision(), revision + 1);
        drop(db);
        fs::remove_file(&path.0).unwrap();
        assert_eq!(allocator.live(), 0);
        println!("trial staging edit={edit}: {requests} refused allocation prefixes");
    }
}

#[test]
fn seed_preparation_failure_leaves_an_empty_collection_on_reopen() {
    use super::{ReadOnlyDatabase, init, options};
    use weekend_db::Error;
    let image = TrialFile::new("seed-write-limit");
    let mut opts = options();
    opts.limits.max_writes = 0;
    let err = init(&image.0, 51, opts).unwrap_err();
    assert_eq!(err.downcast_ref::<Error>(), Some(&Error::Limit));
    let db = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
    db.check().unwrap();
    assert_eq!(db.snapshot().revision(), 1);
    assert_eq!(db.snapshot().count(db.collection_id(1)), Ok(0));
    assert!(db.retained_ids().unwrap().is_empty());
}

#[test]
fn worker_receipts_require_a_prepared_edit_and_three_observed_flushes() {
    use super::{Database, ReadOnlyDatabase, barrier, check_root, init, options, serve};
    use weekend_db::Error;
    let mode = if cfg!(windows) {
        "write-through"
    } else {
        "native"
    };
    for (label, max_writes, observe, steps) in [
        ("draft-limit", 1, true, 0),
        ("unobserved", 2, false, 1),
        ("observed", 2, true, 2),
    ] {
        let image = TrialFile::new(label);
        init(&image.0, 51, options()).unwrap();
        let mut opts = options();
        opts.limits.max_writes = max_writes;
        let (db, hook) = if observe {
            let (store, hook) = barrier::open(&image.0).unwrap();
            (Database::open_on_with_options(store, opts).unwrap(), hook)
        } else {
            // Publish normally on disk but bypass the harness's flush observer.
            (
                Database::open_file_with_options(&image.0, opts).unwrap(),
                barrier::Hook::default(),
            )
        };
        let mut output = Vec::new();
        let result = serve(db, hook, &b"1 complete\n2 complete\n"[..], &mut output);
        let ready = format!("READY 51 {mode}\n");
        match steps {
            0 => assert_eq!(
                result.unwrap_err().downcast_ref::<Error>(),
                Some(&Error::Limit)
            ),
            1 => assert_eq!(
                result.unwrap_err().to_string(),
                "publication did not issue exactly three flushes"
            ),
            _ => result.unwrap(),
        }
        let receipts = if steps == 2 {
            "ACK 1 3 0\nACK 2 4 1\n"
        } else {
            ""
        };
        assert_eq!(output, format!("{ready}{receipts}").as_bytes());
        let db = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        db.check().unwrap();
        check_root(&db, db.snapshot(), 51, steps).unwrap();
        if steps == 2 {
            assert_eq!(db.retained_ids().unwrap(), [1]);
            check_root(&db, db.retained_snapshot(1).unwrap(), 51, 1).unwrap();
        } else {
            assert!(db.retained_ids().unwrap().is_empty());
        }
    }
}
