//! Format-4 payload budgets apply equally to deferred reads and strict checks.
use weekend_db::{
    Database, DatabaseOptions, Error, Limits, ReadOnlyDatabase,
    storage::{self, ByteStore, FileCapacity, SimulatedDisk},
};

struct Short(SimulatedDisk);
impl ByteStore for Short {
    fn write_window(&self) -> usize {
        1 << 20
    }
    fn lock(&mut self) -> weekend_db::Result<()> {
        self.0.lock()
    }
    fn unlock(&mut self) {
        self.0.unlock()
    }
    fn read(&mut self, pos: u64, out: &mut [u8]) -> weekend_db::Result<usize> {
        let n = out.len().min(997);
        self.0.read(pos, &mut out[..n])
    }
    fn write(&mut self, pos: u64, data: &[u8]) -> weekend_db::Result<usize> {
        self.0.write(pos, data)
    }
    fn sync(&mut self) -> weekend_db::Result<()> {
        self.0.sync()
    }
    fn length(&mut self) -> weekend_db::Result<u64> {
        self.0.length()
    }
}
fn fixture(n: usize, edit: bool) -> (SimulatedDisk, u64) {
    let limits = Limits {
        max_bytes: n,
        ..Limits::default()
    };
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(
        disk.clone(),
        [42; 16],
        DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64),
    )
    .unwrap();
    let c = db.create_collection().unwrap();
    let put = |key: &[u8], byte| {
        let mut t = db.begin();
        t.put(c, key, &db.bytes(&vec![byte; n]).unwrap()).unwrap();
        t.commit().unwrap();
    };
    put(b"a", 23);
    let id = db.retain_snapshot(&db.snapshot()).unwrap();
    if edit {
        put(b"a", 29);
    }
    (disk, id)
}
#[test]
fn blob_streaming_and_materialization_obey_independent_limits() {
    let n = 2 << 20;
    let (disk, _) = fixture(n, false);
    let limits = Limits {
        max_bytes: n,
        max_value_bytes: n + 16,
        max_live_bytes: 128 << 10,
        ..Limits::default()
    };
    let db = ReadOnlyDatabase::open_on(Short(disk.clone()), limits.into()).unwrap();
    db.check().unwrap();
    assert_eq!(
        db.snapshot().get(db.collection_id(1), b"a").err(),
        Some(Error::Limit)
    );
    drop(db);
    let db = ReadOnlyDatabase::open_on(
        Short(disk.clone()),
        Limits {
            max_live_bytes: 3 << 20,
            ..limits
        }
        .into(),
    )
    .unwrap();
    let value = db
        .snapshot()
        .get(db.collection_id(1), b"a")
        .unwrap()
        .unwrap();
    assert!(value.as_bytes().unwrap().iter().all(|&b| b == 23));
    drop(db);
    let too_small = Limits {
        max_value_bytes: n + 15,
        ..limits
    };
    assert_eq!(
        ReadOnlyDatabase::open_on(disk.clone(), too_small.into()).err(),
        Some(Error::Limit)
    );
    assert_eq!(Database::open_on(disk, too_small).err(), Some(Error::Limit));
}

#[test]
fn copied_shared_blob_keeps_birth_of_older_retained_row() {
    let (disk, id) = fixture(8000, true);
    let mut image = disk.durable_image().unwrap();
    let leaves: Vec<_> = image
        .as_chunks::<4096>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, p)| &p[..8] == b"WDBOBJ01" && p[8..12] == 4u32.to_le_bytes())
        .map(|(i, _)| 4096 * i)
        .collect();
    assert_eq!(leaves.len(), 2);
    let descriptor = 64 + 4 + 1 + 8 + 4;
    let src = leaves[0] + descriptor;
    let dst = leaves[1] + descriptor;
    assert_eq!(image[src], 8);
    image.copy_within(src..src + 25, dst);
    let page = &mut image[leaves[1]..leaves[1] + 4096];
    page[48..56].fill(0);
    let mut crc = 0u64;
    for &byte in page.iter() {
        crc ^= u64::from(byte) << 56;
        for _ in 0..8 {
            crc = (crc << 1) ^ (0x42f0_e1eb_a9ea_3693 & 0u64.wrapping_sub(crc >> 63));
        }
    }
    page[48..56].copy_from_slice(&crc.to_le_bytes());
    let source = SimulatedDisk::from_image(&image).unwrap();
    let target = SimulatedDisk::new().unwrap();
    storage::backup_on(source, target.clone(), Limits::default()).unwrap();
    // Two distinct leaves reference the same extent. The first lookup copies it
    // and the second must reuse it even though either copy would read correctly.
    let compacted = target.durable_image().unwrap();
    let copies = compacted
        .as_chunks::<4096>()
        .0
        .iter()
        .filter(|region| &region[..8] == b"WDBOBJ01" && region[8..12] == 6u32.to_le_bytes())
        .count();
    assert_eq!(copies, 1, "duplicate compacted BLOB extent");
    let view = ReadOnlyDatabase::open_on(target, Limits::default().into()).unwrap();
    for s in [view.snapshot(), view.retained_snapshot(id).unwrap()] {
        let v = s.get(view.collection_id(1), b"a").unwrap().unwrap();
        assert_eq!(v.as_bytes().unwrap(), &[23; 8000]);
    }
}

#[test]
fn streamed_replacement_preserves_prior_revision_on_short_input() {
    let (disk, retained) = fixture(8000, false);
    let db = Database::open_on(disk, Limits::default()).unwrap();
    let id = db.collection_id(1);
    let before = db.snapshot();
    let rev = before.revision();
    let mut stale = db.begin();
    stale.delete(id, b"a").unwrap();

    assert_eq!(db.put_blob(id, b"a", 8000, &[0; 7999][..]), Err(Error::Io));
    assert!(!db.requires_recovery());
    assert_eq!(db.snapshot().revision(), rev);
    for size in [0, 4032, 4033, 8000] {
        // A caller can keep reading the same source after the declared prefix.
        let data = vec![42; size + 1];
        let mut source = data.as_slice();
        db.put_blob(id, b"a", size as u64, &mut source).unwrap();
        assert_eq!(source, &[42]);
        let mut out = Vec::new();
        assert_eq!(
            db.snapshot().copy_blob(id, b"a", &mut out),
            Ok(Some(size as u64))
        );
        assert_eq!(out, data[..size]);
    }
    assert_eq!(stale.commit(), Err(Error::Conflict));
    assert_eq!(
        db.snapshot().copy_blob(id, b"a", &mut [0; 1][..]),
        Err(Error::Io)
    );
    assert_eq!(
        db.snapshot().copy_blob(id, b"absent", std::io::sink()),
        Ok(None)
    );
    for snapshot in [before, db.retained_snapshot(retained).unwrap()] {
        let mut out = Vec::new();
        snapshot.copy_blob(id, b"a", &mut out).unwrap();
        assert_eq!(out, &[23; 8000]);
    }
}

#[test]
fn stream_admission_checks_logical_and_transaction_limits_before_consuming_input() {
    for limits in [
        Limits {
            max_bytes: 7999,
            ..Limits::default()
        },
        Limits {
            max_value_bytes: 8015,
            ..Limits::default()
        },
        Limits {
            max_transaction_bytes: 8000,
            ..Limits::default()
        },
    ] {
        let db = Database::create_on_with_options(
            SimulatedDisk::new().unwrap(),
            [3; 16],
            DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64),
        )
        .unwrap();
        let id = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(id, b"a", &db.integer(7).unwrap()).unwrap();
        let revision = tx.commit().unwrap();
        let mut input = &[0; 8000][..];
        assert_eq!(db.put_blob(id, b"a", 8000, &mut input), Err(Error::Limit));
        assert_eq!(input.len(), 8000);
        assert_eq!(db.snapshot().revision(), revision);
        assert_eq!(
            db.snapshot().copy_blob(id, b"a", std::io::sink()),
            Err(Error::Type)
        );
    }
}

#[test]
fn compact_page_write_failures_stop_before_publication() {
    use storage::{Crash, Fault, IoKind, REGION};

    let (source, retained) = fixture(8000, true);
    let copy =
        |disk: &SimulatedDisk| storage::backup_on(source.clone(), disk.clone(), Limits::default());
    let healthy = SimulatedDisk::new().unwrap();
    healthy.arm(usize::MAX, Fault::Error);
    copy(&healthy).unwrap();
    let expected = healthy.durable_image().unwrap();
    let trace = healthy.trace().unwrap();
    for kind in [4u32, 5] {
        // Locate a copied leaf or branch by its on-disk header. A direct
        // destination exposes its header write as a separate simulator event.
        let region = expected
            .as_chunks::<REGION>()
            .0
            .iter()
            .position(|p| &p[..8] == b"WDBOBJ01" && p[8..12] == kind.to_le_bytes())
            .unwrap();
        let step = trace
            .iter()
            .position(|e| e.kind == IoKind::Write && e.offset == (region * REGION) as u64)
            .unwrap();
        let failed = SimulatedDisk::new().unwrap();
        failed.arm(step, Fault::Error);
        assert_eq!(copy(&failed).err(), Some(Error::Io));
        assert_eq!(failed.trace().unwrap(), trace[..=step]);
        failed.crash(Crash::PersistAll).unwrap();
        assert!(Database::open_on(failed, Limits::default()).is_err());
        let retry = SimulatedDisk::new().unwrap();
        copy(&retry).unwrap();
        assert!(retry.durable_image().unwrap() == expected);
        let db = Database::open_on(retry, Limits::default()).unwrap();
        for (root, revision, value) in [
            (db.snapshot(), 4, 29),
            (db.retained_snapshot(retained).unwrap(), 2, 23),
        ] {
            assert_eq!(root.revision(), revision);
            assert_eq!(
                root.get(db.collection_id(1), b"a")
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                &[value; 8000]
            );
        }
    }
}

#[test]
fn partial_compact_batch_never_publishes_and_a_fresh_retry_is_exact() {
    use storage::{Crash, Fault, IoKind, REGION};
    let (source, retained) = fixture(8000, true);
    let target = SimulatedDisk::new().unwrap();
    let copy = |disk: &SimulatedDisk| {
        storage::backup_on(source.clone(), Short(disk.clone()), Limits::default())
    };
    target.arm(usize::MAX, Fault::Error);
    let direct = SimulatedDisk::new().unwrap();
    storage::backup_on(source.clone(), direct.clone(), Limits::default()).unwrap();
    let expected = direct.durable_image().unwrap();
    copy(&target).expect("both compact drains must produce a valid image");
    assert!(target.durable_image().unwrap() == expected);
    let trace = target.trace().unwrap();
    // The prefix sits between two relocated BLOBs. The tail includes COMMIT.
    let batches: Vec<_> = trace
        .iter()
        .enumerate()
        .take_while(|(_, e)| e.kind != IoKind::Write || e.offset != 0)
        .filter(|(_, e)| e.kind == IoKind::Write && e.len > 2 * REGION)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(batches.len(), 2);
    let verify = |disk: SimulatedDisk| {
        let db = Database::open_on(disk, Limits::default()).unwrap();
        let collection = db.collection_id(1);
        assert_eq!(db.retained_ids().unwrap(), [retained]);
        for (snapshot, revision, byte) in [
            (db.snapshot(), 4, 29),
            (db.retained_snapshot(retained).unwrap(), 2, 23),
        ] {
            assert_eq!(snapshot.revision(), revision);
            assert_eq!(
                snapshot
                    .get(collection, b"a")
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                &[byte; 8000]
            );
        }
    };
    for batch in batches {
        let short = SimulatedDisk::new().unwrap();
        short.arm(batch, Fault::Short(19));
        copy(&short).unwrap();
        assert!(short.durable_image().unwrap() == expected);
        verify(short);

        let disk = SimulatedDisk::new().unwrap();
        disk.arm(
            batch,
            Fault::Tear {
                prefix: REGION + 19,
                durable: true,
            },
        );
        assert_eq!(copy(&disk).err(), Some(Error::Io));
        assert_eq!(
            disk.trace().unwrap().len(),
            batch + 1,
            "I/O continued after a failed drain"
        );
        disk.crash(Crash::PersistAll).unwrap();
        assert!(Database::open_on(disk, Limits::default()).is_err());
        verify(source.clone());

        let retry = SimulatedDisk::new().unwrap();
        copy(&retry).unwrap();
        assert!(retry.durable_image().unwrap() == expected);
        verify(retry);
    }
}

#[test]
fn blob_upload_batches_into_the_advertised_write_window() {
    use std::sync::{Arc, Mutex};
    const MIB: usize = 1 << 20;
    struct Trace(SimulatedDisk, Arc<Mutex<Vec<usize>>>);
    impl ByteStore for Trace {
        fn write_window(&self) -> usize {
            MIB
        }
        fn lock(&mut self) -> weekend_db::Result<()> {
            self.0.lock()
        }
        fn unlock(&mut self) {
            self.0.unlock()
        }
        fn read(&mut self, pos: u64, data: &mut [u8]) -> weekend_db::Result<usize> {
            self.0.read(pos, data)
        }
        fn write(&mut self, pos: u64, data: &[u8]) -> weekend_db::Result<usize> {
            self.1.lock().unwrap().push(data.len());
            self.0.write(pos, data)
        }
        fn sync(&mut self) -> weekend_db::Result<()> {
            self.0.sync()
        }
        fn length(&mut self) -> weekend_db::Result<u64> {
            self.0.length()
        }
    }
    let measure = |budget| {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let limits = Limits {
            max_live_bytes: budget,
            max_bytes: 4 * MIB,
            ..Limits::default()
        };
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(
            Trace(disk.clone(), calls.clone()),
            [1; 16],
            DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64),
        )
        .unwrap();
        let id = db.create_collection().unwrap();
        calls.lock().unwrap().clear();
        if budget < 64 * 1024 {
            let original = disk.durable_image().unwrap();
            let revision = db.snapshot().revision();
            for length in [64 * 1024, 4 * MIB] {
                let mut unread = &b"x"[..];
                assert_eq!(
                    db.put_blob(id, b"file", length as u64, &mut unread),
                    Err(Error::Limit)
                );
                assert_eq!(unread, b"x");
                assert!(calls.lock().unwrap().is_empty());
                assert_eq!(db.snapshot().revision(), revision);
                assert_eq!(disk.durable_image().unwrap(), original);
            }
            assert_eq!(db.put_blob(id, b"file", 1, &b"x"[..]), Ok(revision + 1));
            return None;
        }
        db.put_blob(id, b"file", (4 * MIB) as u64, std::io::repeat(5))
            .unwrap();
        let calls = calls.lock().unwrap();
        let mut payload = 0;
        let mut count = 0;
        for &len in calls.iter() {
            payload += len;
            count += 1;
            if payload >= 4 * MIB {
                break;
            }
        }
        assert_eq!(payload, 4 * MIB);
        assert!(db.memory_usage().peak_bytes <= budget);
        Some((count, disk.durable_image().unwrap()))
    };
    assert!(measure(32 * 1024).is_none());
    let (batched, image) = measure(64 * MIB).unwrap();
    let (small, small_image) = measure(128 * 1024).unwrap();
    assert_eq!(batched, 5, "4 MiB payload spans five aligned 1 MiB windows");
    assert_eq!(small, 68, "tight budget uses the 64 KiB buffer");
    assert!(image == small_image, "batching changed the published bytes");
}

#[test]
fn packed_copy_propagates_source_reads_and_destination_tail_writes() {
    use storage::{Crash, Fault, IoKind};
    let (disk, retained) = fixture(8000, true);
    let mut db = Database::open_on(disk.clone(), Limits::default()).unwrap();
    let original = disk.durable_image().unwrap();
    let clean = SimulatedDisk::new().unwrap();
    disk.arm(usize::MAX, Fault::Error);
    clean.arm(usize::MAX, Fault::Error);
    db.compact_to(clean.clone()).unwrap();
    let reads = disk.trace().unwrap();
    let writes = clean.trace().unwrap();
    let expected = clean.durable_image().unwrap();
    let header = writes
        .iter()
        .position(|e| e.kind == IoKind::Write && e.offset == 0)
        .unwrap();
    for (source_fault, events, kind) in [
        (true, reads.as_slice(), IoKind::Read),
        (false, &writes[..header], IoKind::Write),
    ] {
        assert!(events.iter().any(|event| event.kind == kind));
        for (step, _) in events.iter().enumerate().filter(|(_, e)| e.kind == kind) {
            let destination = SimulatedDisk::new().unwrap();
            let observed = if source_fault { &disk } else { &destination };
            destination.arm(usize::MAX, Fault::Error);
            observed.arm(step, Fault::Error);
            assert_eq!(db.compact_to(destination.clone()).err(), Some(Error::Io));
            assert_eq!(observed.trace().unwrap(), events[..=step]);
            assert!(
                destination
                    .trace()
                    .unwrap()
                    .iter()
                    .all(|e| e.kind != IoKind::Sync)
            );
            assert_eq!(disk.durable_image().unwrap(), original);
            destination.crash(Crash::PersistAll).unwrap();
            assert!(Database::open_on(destination, Limits::default()).is_err());
            disk.clear_fault();
            let retry = SimulatedDisk::new().unwrap();
            db.compact_to(retry.clone()).unwrap();
            assert!(retry.durable_image().unwrap() == expected);
            let copy = Database::open_on(retry, Limits::default()).unwrap();
            for (root, rev, byte) in [
                (copy.snapshot(), 4, 29),
                (copy.retained_snapshot(retained).unwrap(), 2, 23),
            ] {
                assert_eq!(root.revision(), rev);
                assert_eq!(
                    root.get(copy.collection_id(1), b"a")
                        .unwrap()
                        .unwrap()
                        .as_bytes()
                        .unwrap(),
                    &[byte; 8000]
                );
            }
        }
    }
}

#[test]
fn streamed_replacement_reports_each_failed_barrier_and_recovers_the_selected_blob() {
    use storage::{Crash, Fault, IoKind};
    let (seed, retained) = fixture(8000, true);
    let image = seed.durable_image().unwrap();
    let open = |disk: &SimulatedDisk| Database::open_on(disk.clone(), Limits::default()).unwrap();
    let replace = |db: &Database| db.put_blob(db.collection_id(1), b"a", 8000, std::io::repeat(37));
    let control = SimulatedDisk::from_image(&image).unwrap();
    let db = open(&control);
    let previous = db.snapshot().revision();
    let historical = db.retained_snapshot(retained).unwrap().revision();
    control.arm(usize::MAX, Fault::Error);
    assert_eq!(replace(&db), Ok(previous + 1));
    let trace = control.trace().unwrap();
    let barriers: Vec<_> = trace
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == IoKind::Sync)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(barriers.len(), 3);
    for (barrier, &step) in barriers.iter().enumerate() {
        for persist in [false, true] {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let db = open(&disk);
            let policy = if persist {
                Crash::PersistAll
            } else {
                Crash::DropAll
            };
            disk.arm(step, Fault::SyncError(policy));
            let expected = if barrier == 0 {
                Error::Io
            } else {
                Error::OutcomeUnknown
            };
            assert_eq!(replace(&db), Err(expected));
            assert_eq!(disk.trace().unwrap(), trace[..=step]);
            assert!(db.requires_recovery());
            assert_eq!(db.snapshot().revision(), previous);
            assert_eq!(replace(&db), Err(Error::RecoveryRequired));
            drop(db);
            disk.crash(Crash::DropAll).unwrap();
            let db = open(&disk);
            let survived = barrier == 2 || (barrier == 1 && persist);
            let revision = previous + u64::from(survived);
            assert_eq!(db.snapshot().revision(), revision);
            let bookmark = db.retained_snapshot(retained).unwrap();
            assert_eq!(bookmark.revision(), historical);
            for (snapshot, byte) in [
                (db.snapshot(), if survived { 37 } else { 29 }),
                (bookmark, 23),
            ] {
                let mut out = Vec::new();
                assert_eq!(
                    snapshot.copy_blob(db.collection_id(1), b"a", &mut out),
                    Ok(Some(8000))
                );
                assert_eq!(out, vec![byte; 8000]);
            }
            assert_eq!(replace(&db), Ok(revision + 1));
        }
    }
}

#[test]
fn snapshot_blob_copy_uses_the_backing_and_preserves_source_read_errors() {
    use storage::Fault;
    let size = 2 << 20;
    let (disk, _) = fixture(size, false);
    let db = Database::open_on(
        disk,
        Limits {
            max_live_bytes: 128 << 10,
            max_bytes: size,
            ..Limits::default()
        },
    )
    .unwrap();
    let id = db.collection_id(1);
    let s = db.snapshot();
    assert_eq!(s.get(id, b"a").err(), Some(Error::Limit));
    let mut bytes = Vec::new();
    assert_eq!(s.copy_blob(id, b"a", &mut bytes), Ok(Some(size as u64)));
    assert_eq!(bytes, vec![23; size]);

    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on(disk.clone(), [8; 16], Limits::default()).unwrap();
    let id = db.create_collection().unwrap();
    db.put_blob(id, b"a", 2, &b"ok"[..]).unwrap();
    drop(db);
    let eager = Database::open_on(disk.clone(), Limits::default()).unwrap();
    disk.arm(0, Fault::Error);
    let mut bytes = Vec::new();
    assert_eq!(
        eager
            .snapshot()
            .copy_blob(eager.collection_id(1), b"a", &mut bytes),
        Ok(Some(2))
    );
    assert_eq!(bytes, b"ok");
    drop(eager);
    disk.clear_fault();
    disk.arm(0, Fault::Error);
    assert_eq!(
        Database::open_on_with_options(disk.clone(), DatabaseOptions::default().with_paged_reads())
            .err(),
        Some(Error::Io)
    );
    disk.clear_fault();
    let db =
        Database::open_on_with_options(disk.clone(), DatabaseOptions::default().with_paged_reads())
            .unwrap();
    let id = db.collection_id(1);
    let s = db.snapshot();
    disk.arm(0, Fault::Error);
    let mut out = vec![1];
    assert_eq!(s.copy_blob(id, b"a", &mut out), Err(Error::Io));
    assert_eq!(out, [1]);
    disk.clear_fault();
    assert_eq!(s.copy_blob(id, b"a", &mut out), Ok(Some(2)));
    assert_eq!(out, b"\x01ok");
}

#[test]
fn stream_format_and_collection_capacity_refusals_precede_input() {
    let limits = Limits {
        max_collection_keys: 1,
        ..Limits::default()
    };
    for (options, extended) in [
        (DatabaseOptions::from(limits), false),
        (DatabaseOptions::from(limits).with_packed_pages(), false),
        (
            DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64),
            true,
        ),
    ] {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(disk.clone(), [17; 16], options).unwrap();
        let id = db.create_collection().unwrap();
        let original = db.put_blob(id, b"old", 1, &b"x"[..]).unwrap();
        let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
        drop(db);
        let db = Database::open_on_with_options(
            disk.clone(),
            DatabaseOptions::from(limits).with_paged_reads(),
        )
        .unwrap();
        let id = db.collection_id(1);
        let before = disk.durable_image().unwrap();
        let rev = db.snapshot().revision();
        let payload = vec![42; 8000];
        let mut input = payload.as_slice();
        let error = if extended {
            Error::Limit
        } else {
            Error::UnsupportedFormat
        };
        assert_eq!(db.put_blob(id, b"new", 8000, &mut input), Err(error));
        assert_eq!(input, payload);
        assert_eq!(disk.durable_image().unwrap(), before);
        assert_eq!(db.snapshot().revision(), rev);
        if extended {
            assert_eq!(db.put_blob(id, b"old", 8000, &mut input), Ok(rev + 1));
            assert!(input.is_empty());
        } else {
            assert_eq!(
                db.put_blob(id, b"old", 8000, &mut input),
                Err(Error::UnsupportedFormat)
            );
            assert_eq!(input, payload);
        }
        drop(db);
        let db = Database::open_on(disk, limits).unwrap();
        let id = db.collection_id(1);
        assert_eq!(db.snapshot().scan(id).unwrap().len(), 1);
        let mut out = Vec::new();
        let current = if extended { payload.as_slice() } else { b"x" };
        assert_eq!(
            db.snapshot().copy_blob(id, b"old", &mut out),
            Ok(Some(current.len() as u64))
        );
        assert_eq!(out, current);
        let retained = db.retained_snapshot(bookmark).unwrap();
        assert_eq!(retained.revision(), original);
        out.clear();
        assert_eq!(retained.copy_blob(id, b"old", &mut out), Ok(Some(1)));
        assert_eq!(out, b"x");
    }
}

#[test]
fn streamed_replacement_stops_at_each_io_before_the_first_flush() {
    use storage::{Crash, Fault, IoKind};
    let (seed, retained) = fixture(8000, true);
    let image = seed.durable_image().unwrap();
    let open = |disk: &SimulatedDisk| Database::open_on(disk.clone(), Limits::default()).unwrap();
    let baseline = SimulatedDisk::from_image(&image).unwrap();
    let db = open(&baseline);
    let rev = db.snapshot().revision();
    baseline.arm(usize::MAX, Fault::Error);
    db.put_blob(db.collection_id(1), b"a", 8000, std::io::repeat(1))
        .unwrap();
    let trace = baseline.trace().unwrap();
    let first_write = trace.iter().position(|e| e.kind == IoKind::Write).unwrap();
    assert!(
        trace[..first_write]
            .iter()
            .any(|e| e.kind == IoKind::Length)
    );
    assert!(trace[..first_write].iter().any(|e| e.kind == IoKind::Read));
    let first_flush = trace.iter().position(|e| e.kind == IoKind::Sync).unwrap();
    assert!(first_write < first_flush);
    for step in 0..first_flush {
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let db = open(&disk);
        let stable = disk.durable_image().unwrap();
        disk.arm(step, Fault::Error);
        assert_eq!(
            db.put_blob(db.collection_id(1), b"a", 8000, std::io::repeat(1)),
            Err(Error::Io),
            "step {step}"
        );
        assert_eq!(disk.trace().unwrap(), trace[..=step]);
        assert_eq!(disk.durable_image().unwrap(), stable);
        let failed_write = trace[step].kind == IoKind::Write
            || (step > first_write && trace[step].kind == IoKind::Length);
        assert_eq!(db.requires_recovery(), failed_write, "step {step}");
        if failed_write {
            assert_eq!(db.snapshot().revision(), rev);
            assert_eq!(
                db.retained_snapshot(retained)
                    .unwrap()
                    .get(db.collection_id(1), b"a")
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                &[23; 8000]
            );
            assert_eq!(db.begin().commit(), Err(Error::RecoveryRequired));
            assert_eq!(
                db.retain_snapshot(&db.snapshot()),
                Err(Error::RecoveryRequired)
            );
            assert_eq!(db.release_retained(retained), Err(Error::RecoveryRequired));
        }
        drop(db);
        disk.crash(Crash::DropAll).unwrap();
        let db = open(&disk);
        assert_eq!(db.snapshot().revision(), rev);
        for (s, byte) in [
            (db.snapshot(), 29),
            (db.retained_snapshot(retained).unwrap(), 23),
        ] {
            let mut out = Vec::new();
            assert_eq!(
                s.copy_blob(db.collection_id(1), b"a", &mut out),
                Ok(Some(8000))
            );
            assert_eq!(out, vec![byte; 8000]);
        }
    }
}

#[test]
fn streamed_payload_must_fit_the_remaining_persisted_extent() {
    const CAPACITY: usize = 64 << 20;
    let limits = Limits {
        max_bytes: CAPACITY,
        max_value_bytes: CAPACITY + 16,
        max_transaction_bytes: CAPACITY + 1024,
        ..Limits::default()
    };
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(
        disk.clone(),
        [7; 16],
        DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64),
    )
    .unwrap();
    let id = db.create_collection().unwrap();
    let revision = db.snapshot().revision();
    let stable = disk.durable_image().unwrap();
    let mut input = &b"x"[..];
    assert_eq!(
        db.put_blob(id, b"k", CAPACITY as u64, &mut input),
        Err(Error::Limit)
    );
    assert_eq!(input, b"x");
    assert_eq!(db.snapshot().revision(), revision);
    assert_eq!(disk.durable_image().unwrap(), stable);
    assert_eq!(db.put_blob(id, b"k", 1, &mut input), Ok(revision + 1));
}

#[test]
fn copying_packed_rows_preserves_sink_prefix_and_retained_values() {
    const SIZE: usize = 70_000;
    let (disk, bookmark) = fixture(SIZE, true);
    let db = Database::open_on(disk.clone(), Limits::default()).unwrap();
    let id = db.collection_id(1);
    let mut tx = db.begin();
    tx.put(id, b"small", &db.bytes(b"abc").unwrap()).unwrap();
    tx.put(id, b"int", &db.integer(7).unwrap()).unwrap();
    tx.commit().unwrap();
    drop(tx);
    drop(db);
    let image = disk.durable_image().unwrap();
    let db = ReadOnlyDatabase::open_on(disk.clone(), DatabaseOptions::default()).unwrap();
    let id = db.collection_id(1);
    let current = db.snapshot();
    let retained = db.retained_snapshot(bookmark).unwrap();
    for (snapshot, byte) in [(&current, 29), (&retained, 23)] {
        // End the sink within the second 64 KiB window, then retry from byte zero.
        let mut partial = vec![0; 65_539];
        assert_eq!(
            snapshot.copy_blob(id, b"a", partial.as_mut_slice()),
            Err(Error::Io)
        );
        assert_eq!(partial, vec![byte; partial.len()]);
        let mut full = Vec::new();
        assert_eq!(
            snapshot.copy_blob(id, b"a", &mut full),
            Ok(Some(SIZE as u64))
        );
        assert_eq!(full, vec![byte; SIZE]);
    }
    let mut partial = [0; 2];
    assert_eq!(
        current.copy_blob(id, b"small", &mut partial[..]),
        Err(Error::Io)
    );
    assert_eq!(&partial, b"ab");
    let mut full = Vec::new();
    assert_eq!(current.copy_blob(id, b"small", &mut full), Ok(Some(3)));
    assert_eq!(current.copy_blob(id, b"int", &mut full), Err(Error::Type));
    assert_eq!(retained.copy_blob(id, b"small", &mut full), Ok(None));
    assert_eq!(full, b"abc");
    assert_eq!(disk.durable_image().unwrap(), image);
}

#[test]
fn unrepresentable_blob_requests_preserve_current_and_retained_revisions() {
    let (disk, bookmark) = fixture(8000, true);
    let original = disk.durable_image().unwrap();
    let limits = Limits {
        max_bytes: isize::MAX as usize,
        max_value_bytes: isize::MAX as usize,
        ..Limits::default()
    };
    let db = Database::open_on(disk.clone(), limits).unwrap();
    let c = db.collection_id(1);
    let revision = db.snapshot().revision();
    for length in [isize::MAX as u64, isize::MAX as u64 + 1, u64::MAX] {
        let mut input = &b"unread"[..];
        disk.arm(0, storage::Fault::Error);
        assert_eq!(db.put_blob(c, b"a", length, &mut input), Err(Error::Limit));
        assert_eq!(input, b"unread");
        assert!(disk.trace().unwrap().is_empty());
        disk.clear_fault();
    }
    drop(db);
    assert_eq!(disk.durable_image().unwrap(), original);
    let db = Database::open_on(disk, limits).unwrap();
    let c = db.collection_id(1);
    assert_eq!(db.snapshot().revision(), revision);
    for (view, byte) in [
        (db.snapshot(), 29),
        (db.retained_snapshot(bookmark).unwrap(), 23),
    ] {
        let mut payload = Vec::new();
        assert_eq!(view.copy_blob(c, b"a", &mut payload), Ok(Some(8000)));
        assert_eq!(payload, vec![byte; 8000]);
    }
}

#[test]
fn compact_mixed_rows_relocates_every_blob_and_keeps_inline_neighbors() {
    let source = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(
        source.clone(),
        [73; 16],
        DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
    )
    .unwrap();
    let collection = db.create_collection().unwrap();
    let first_blob = vec![11; 8000];
    let retained_blob = vec![23; 9000];
    let replacement = vec![47; 10_000];
    let mut draft = db.begin();
    for (key, bytes) in [
        (b"a", b"left".as_slice()),
        (b"b", first_blob.as_slice()),
        (b"c", b"middle"),
        (b"d", retained_blob.as_slice()),
        (b"e", b"right"),
    ] {
        draft
            .put(collection, key, &db.bytes(bytes).unwrap())
            .unwrap();
    }
    draft.commit().unwrap();
    drop(draft);
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let mut draft = db.begin();
    draft
        .put(collection, b"d", &db.bytes(&replacement).unwrap())
        .unwrap();
    draft.commit().unwrap();
    drop(draft);
    drop(db);

    let target = SimulatedDisk::new().unwrap();
    storage::backup_on(source, Short(target.clone()), Limits::default()).unwrap();
    let db = ReadOnlyDatabase::open_on(target, Limits::default().into()).unwrap();
    db.check().unwrap();
    let collection = db.collection_id(1);
    for (snapshot, revision, last_blob) in [
        (db.snapshot(), 4, &replacement),
        (db.retained_snapshot(retained).unwrap(), 2, &retained_blob),
    ] {
        assert_eq!(snapshot.revision(), revision);
        assert_eq!(snapshot.count(collection), Ok(5));
        for (key, bytes) in [
            (b"a", b"left".as_slice()),
            (b"b", first_blob.as_slice()),
            (b"c", b"middle"),
            (b"d", last_blob.as_slice()),
            (b"e", b"right"),
        ] {
            let value = snapshot.get(collection, key).unwrap().unwrap();
            assert_eq!(value.as_bytes().unwrap(), bytes);
        }
    }
}

#[test]
fn metadata_and_shadowed_rows_never_materialize_an_oversized_blob() {
    let n = 2 << 20;
    let (disk, _) = fixture(n, false);
    let limits = Limits {
        max_live_bytes: 512 << 10,
        max_bytes: n,
        ..Limits::default()
    };
    let db = Database::open_on(disk, limits).unwrap();
    let c = db.collection_id(1);
    let mut tx = db.begin();
    assert_eq!(tx.contains(c, b"a"), Ok(true));
    assert_eq!(tx.count(c), Ok(1));
    assert_eq!(tx.get(c, b"a").err(), Some(Error::Limit));
    assert_eq!(tx.scan(c).err(), Some(Error::Limit));
    tx.delete(c, b"a").unwrap();
    assert_eq!(tx.contains(c, b"a"), Ok(false));
    assert_eq!(tx.count(c), Ok(0));
    assert!(tx.scan(c).unwrap().is_empty());
    let value = db.unsigned(7).unwrap();
    tx.put(c, b"a", &value).unwrap();
    assert_eq!(tx.contains(c, b"a"), Ok(true));
    assert_eq!(tx.count(c), Ok(1));
    assert_eq!(tx.scan(c).unwrap(), [(b"a".to_vec(), value.clone())]);
    let mut other = db.begin();
    other.put(c, b"b", &value).unwrap();
    other.commit().unwrap();
    assert_eq!(tx.commit(), Err(Error::Conflict));
    let mut point = db.begin();
    assert!(point.contains(c, b"a").unwrap());
    let mut edit = db.begin();
    edit.put(c, b"a", &value).unwrap();
    edit.commit().unwrap();
    assert_eq!(point.commit(), Err(Error::Conflict));
}
