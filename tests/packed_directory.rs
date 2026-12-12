use std::time::Instant;
use weekend_db::{
    Database, DatabaseOptions, Error, Limits, ReadOnlyDatabase,
    storage::{self, SimulatedDisk},
};

fn limits() -> Limits {
    Limits {
        max_entries: 1_000_000,
        max_collection_keys: 1_000_000,
        max_live_bytes: 64 << 20,
        max_writes: 2048,
        ..Limits::default()
    }
}
fn options() -> DatabaseOptions {
    DatabaseOptions::from(limits()).with_packed_pages()
}
fn payload(k: u32) -> [u8; 16] {
    let mut b = [0; 16];
    b[..4].copy_from_slice(&k.to_be_bytes());
    b[4..8].copy_from_slice(&(!k).to_be_bytes());
    b[8..].copy_from_slice(&(u64::from(k) * 714025).to_le_bytes());
    b
}
fn fill(db: &Database, n: u32) {
    let c = db.create_collection().unwrap();
    for first in (0..n).step_by(2048) {
        let mut t = db.begin();
        for k in first..(first + 2048).min(n) {
            t.put(c, &k.to_be_bytes(), &db.bytes(&payload(k)).unwrap())
                .unwrap();
        }
        t.commit().unwrap();
    }
}
fn check_all(s: &weekend_db::Snapshot<'_>, c: weekend_db::CollectionId, n: u32, edited: bool) {
    assert_eq!(s.count(c).unwrap(), n as usize);
    let mut seen = 0u32;
    s.visit(c, |key, v| {
        assert_eq!(key, seen.to_be_bytes());
        if edited && seen == n / 2 {
            assert_eq!(v.as_bytes()?, b"changed");
        } else {
            assert_eq!(v.as_bytes()?, payload(seen));
        }
        seen += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(seen, n);
}
#[test]
fn retained_packed_rows_reopen_after_inserts_deletes_and_size_changes() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [27; 16], options()).unwrap();
    fill(&db, 1000);
    let c = db.collection_id(1);
    let old = db.snapshot();
    let id = db.retain_snapshot(&old).unwrap();
    let big = db.bytes(&[77; 16384]).unwrap();
    let nested = db
        .map()
        .unwrap()
        .map_set(b"list", &db.list().unwrap().list_push(&big).unwrap())
        .unwrap();
    let mut t = db.begin();
    t.put(c, &500u32.to_be_bytes(), &nested).unwrap();
    t.delete(c, &250u32.to_be_bytes()).unwrap();
    t.put(c, b"", &db.none().unwrap()).unwrap();
    t.put(c, b"zz", &big).unwrap();
    t.commit().unwrap();
    check_all(&old, c, 1000, false);
    drop(t);
    drop(old);
    drop(db);
    let db = Database::open_on(disk.clone(), limits()).unwrap();
    let c = db.collection_id(1);
    check_all(&db.retained_snapshot(id).unwrap(), c, 1000, false);
    let current = db.snapshot();
    assert_eq!(current.count(c), Ok(1001));
    assert!(current.get(c, &250u32.to_be_bytes()).unwrap().is_none());
    assert_eq!(
        current.get(c, &500u32.to_be_bytes()).unwrap().unwrap(),
        nested
    );
    assert_eq!(current.get(c, b"zz").unwrap().unwrap(), big);
    drop(current);
    drop(db);
    assert_eq!(
        storage::inspect_on_with_options(disk, options())
            .unwrap()
            .format_version,
        3
    );
}
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
#[ignore = "native million-key capacity measurement; run in release mode"]
fn million_distinct_packed_values() {
    measure_native(1_000_000, options(), true)
}
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
#[ignore = "native ten-million-key capacity measurement; run in release mode"]
fn ten_million_distinct_packed_values() {
    let limits = Limits {
        max_collection_keys: 10_000_000,
        max_entries: 8,
        ..limits()
    };
    measure_native(
        10_000_000,
        DatabaseOptions::from(limits).with_file_capacity(storage::FileCapacity::Unbounded),
        false,
    )
}
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn measure_native(n: u32, opts: DatabaseOptions, maintenance: bool) {
    let policy = opts.limits;
    let path = std::env::temp_dir().join(format!("wdb-packed-{n}-{}.db", std::process::id()));
    let db = Database::create_file_with_options(&path, opts).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let _cleanup = Cleanup(path.clone());
    let t = Instant::now();
    fill(&db, n);
    let fill = t.elapsed();
    let writer_peak = db.memory_usage().peak_bytes;
    drop(db);
    let t = Instant::now();
    let db = Database::open_file(&path, policy).unwrap();
    let open = t.elapsed();
    let c = db.collection_id(1);
    let orig = db.snapshot().revision();
    let retained_id = db.retain_snapshot(&db.snapshot()).unwrap();
    let before = std::fs::metadata(&path).unwrap().len();
    let mut tx = db.begin();
    tx.put(c, &(n / 2).to_be_bytes(), &db.bytes(b"changed").unwrap())
        .unwrap();
    let t = Instant::now();
    let rev = tx.commit().unwrap();
    let commit = t.elapsed();
    let after = std::fs::metadata(&path).unwrap().len();
    let append = after - before;
    assert_eq!(append, if maintenance { 4 * 4096 } else { 5 * 4096 });
    drop(tx);
    drop(db);
    let t = Instant::now();
    let view = ReadOnlyDatabase::open_file(&path, policy.into()).unwrap();
    let reopen = t.elapsed();
    let c = view.collection_id(1);
    let t = Instant::now();
    view.check().unwrap();
    let full = t.elapsed();
    let old = view.retained_snapshot(retained_id).unwrap();
    assert_eq!(old.revision(), orig);
    assert_eq!(view.snapshot().revision(), rev);
    let current = view.snapshot();
    let mut times = Vec::with_capacity(1001);
    let mut k = n / 2;
    for _ in 0..1001 {
        let key = k.to_be_bytes();
        let t = Instant::now();
        let value = current.get(c, &key).unwrap().unwrap();
        times.push(t.elapsed());
        if k == n / 2 {
            assert_eq!(value.as_bytes().unwrap(), b"changed");
        } else {
            assert_eq!(value.as_bytes().unwrap(), payload(k));
        }
        assert_eq!(
            old.get(c, &key).unwrap().unwrap().as_bytes().unwrap(),
            payload(k)
        );
        k = (k + 65537) % n;
    }
    drop(current);
    times.sort_unstable();
    println!(
        "packed point reads p50={:?} p95={:?} p99={:?}",
        times[500], times[950], times[990]
    );
    let t = Instant::now();
    check_all(&old, c, n, false);
    check_all(&view.snapshot(), c, n, true);
    let scans = t.elapsed();
    let usage = view.memory_usage();
    assert!(usage.peak_bytes <= 64 << 20);
    println!(
        "packed rows={n} before={before} after={after} append={append} fill={fill:?} open={open:?} commit={commit:?} reopen={reopen:?} check={full:?} both_scans={scans:?} reader_live={} reader_peak={} writer_peak={writer_peak} old_rev={orig} new_rev={rev}",
        usage.live_bytes, usage.peak_bytes
    );
    drop(old);
    drop(view);
    if !maintenance {
        return;
    }
    let copy = path.with_extension("backup");
    let t = Instant::now();
    let stats = storage::backup_file(&path, &copy, limits()).unwrap();
    let _copy_cleanup = Cleanup(copy.clone());
    assert!(stats.after_bytes < before);
    let verified = ReadOnlyDatabase::open_file(&copy, options()).unwrap();
    let c = verified.collection_id(1);
    check_all(&verified.snapshot(), c, n, true);
    check_all(
        &verified.retained_snapshot(retained_id).unwrap(),
        c,
        n,
        false,
    );
    println!(
        "packed verified backup bytes={} elapsed={:?}",
        stats.after_bytes,
        t.elapsed()
    );
    drop(verified);
    #[cfg(feature = "replication")]
    {
        let area = path.with_extension("follower-test");
        capacity_follower::roundtrip(
            &path,
            &area,
            limits(),
            retained_id,
            64 << 20,
            |view, c, edited| check_all(view, c, n, edited),
        );
        std::fs::remove_dir_all(area).unwrap();
    }
}

#[test]
fn paged_commit_cuts_publish_one_complete_generation() {
    use storage::{Crash, Fault, IoKind};
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [10; 16], options()).unwrap();
    fill(&db, 300);
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let before = db.snapshot().revision();
    drop(db);
    let base = disk.durable_image().unwrap();
    let run = |cut: usize| {
        let disk = SimulatedDisk::from_image(&base).unwrap();
        let db = Database::open_on(disk.clone(), limits()).unwrap();
        let c = db.collection_id(1);
        let mut tx = db.begin();
        tx.put(c, &150u32.to_be_bytes(), &db.bytes(b"changed").unwrap())
            .unwrap();
        disk.arm(cut, Fault::Error);
        let commit = tx.commit();
        let trace = disk.trace().unwrap();
        drop(tx);
        drop(db);
        disk.crash(Crash::DropAll).unwrap();
        let view = ReadOnlyDatabase::open_on(disk, options()).unwrap();
        let c = view.collection_id(1);
        let rev = view.snapshot().revision();
        check_all(&view.retained_snapshot(retained).unwrap(), c, 300, false);
        check_all(&view.snapshot(), c, 300, rev != before);
        (commit, rev, trace)
    };
    let (ok, _, trace) = run(usize::MAX);
    assert_eq!(ok, Ok(before + 1));
    let barriers: Vec<_> = trace
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == IoKind::Sync)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(barriers.len(), 3);
    for cut in 0..trace.len() {
        let (result, rev, _) = run(cut);
        assert!(result.is_err());
        assert_eq!(rev, before + u64::from(cut > barriers[1]), "cut {cut}");
    }
}
#[test]
fn corrupt_retained_only_leaf_is_rejected_before_exposing_current() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [11; 16], options()).unwrap();
    fill(&db, 600);
    db.retain_snapshot(&db.snapshot()).unwrap();
    let c = db.collection_id(1);
    let mut t = db.begin();
    t.put(c, &100u32.to_be_bytes(), &db.unsigned(42).unwrap())
        .unwrap();
    t.commit().unwrap();
    drop(t);
    drop(db);
    let mut image = disk.durable_image().unwrap();
    let needle = payload(100);
    let found: Vec<_> = image
        .windows(16)
        .enumerate()
        .filter_map(|(i, b)| (b == needle).then_some(i))
        .collect();
    assert_eq!(found.len(), 1);
    image[found[0]] ^= 1;
    let disk = SimulatedDisk::from_image(&image).unwrap();
    assert_eq!(
        Database::open_on(disk.clone(), limits()).err(),
        Some(Error::Corrupt)
    );
    assert_eq!(
        ReadOnlyDatabase::open_on(disk, options()).err(),
        Some(Error::Corrupt)
    );
}

#[test]
fn one_replacement_appends_only_the_path_in_a_multibranch_directory() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [12; 16], options()).unwrap();
    fill(&db, 17_000);
    let c = db.collection_id(1);
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let before = db.storage_space().unwrap().physical_bytes as usize;
    let mut t = db.begin();
    t.put(c, &8500u32.to_be_bytes(), &db.bytes(b"changed").unwrap())
        .unwrap();
    t.commit().unwrap();
    drop(t);
    drop(db);
    let image = disk.durable_image().unwrap();
    assert_eq!(image.len() - before, 16384);
    let kinds: Vec<_> = image[before..]
        .as_chunks::<4096>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(b[8..12].try_into().unwrap()))
        .collect();
    assert_eq!(kinds, [4, 5, 2, 3]);
    let info = storage::inspect_on(disk.clone(), limits()).unwrap();
    assert_eq!(info.format_version, 3);
    let view = ReadOnlyDatabase::open_on(disk, options()).unwrap();
    let c = view.collection_id(1);
    check_all(&view.snapshot(), c, 17_000, true);
    check_all(&view.retained_snapshot(retained).unwrap(), c, 17_000, false);
}
#[test]
fn resealed_branch_cannot_repeat_a_leaf_or_point_into_an_object() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [13; 16], options()).unwrap();
    fill(&db, 600);
    drop(db);
    let image = disk.durable_image().unwrap();
    let off = image
        .as_chunks::<4096>()
        .0
        .iter()
        .position(|p| &p[..8] == b"WDBOBJ01" && p[8..12] == 5u32.to_le_bytes())
        .unwrap()
        * 4096;
    let first = u64::from_le_bytes(image[off + 64..off + 72].try_into().unwrap());
    for replacement in [first, first + 1, off as u64] {
        let mut bytes = image.clone();
        let page = &mut bytes[off..off + 4096];
        page[72..80].copy_from_slice(&replacement.to_le_bytes());
        page[48..56].fill(0);
        let mut crc = 0u64;
        for &v in page.iter() {
            crc ^= u64::from(v) << 56;
            for _ in 0..8 {
                crc = (crc << 1) ^ (0x42f0e1eba9ea3693 & 0u64.wrapping_sub(crc >> 63));
            }
        }
        page[48..56].copy_from_slice(&crc.to_le_bytes());
        let bad = SimulatedDisk::from_image(&bytes).unwrap();
        assert_eq!(
            ReadOnlyDatabase::open_on(bad, options()).err(),
            Some(Error::Corrupt)
        );
    }
}

use weekend_db as allocator_engine;
#[path = "support/allocator.rs"]
pub mod allocator;

#[test]
fn allocation_refusal_while_copying_a_path_preserves_old_pages_and_retries() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [14; 16], options()).unwrap();
    fill(&db, 250);
    let id = db.retain_snapshot(&db.snapshot()).unwrap();
    drop(db);
    let image = disk.durable_image().unwrap();
    let allocator = std::sync::Arc::new(allocator::TestAllocator::default());
    let db =
        Database::open_on_with_options(disk.clone(), options().with_allocator(allocator.handle()))
            .unwrap();
    let c = db.collection_id(1);
    for allowed in 0..1000 {
        let mut tx = db.begin();
        tx.put(c, &125u32.to_be_bytes(), &db.bytes(b"changed").unwrap())
            .unwrap();
        match allocator.with_refusal(allowed, || tx.commit()) {
            Ok(_) => {
                assert!(allowed > 10);
                check_all(&db.snapshot(), c, 250, true);
                check_all(&db.retained_snapshot(id).unwrap(), c, 250, false);
                return;
            }
            Err(e) => assert_eq!(e, Error::OutOfMemory),
        }
        assert!(disk.durable_image().unwrap() == image);
        assert_eq!(
            db.snapshot()
                .get(c, &125u32.to_be_bytes())
                .unwrap()
                .unwrap()
                .as_bytes()
                .unwrap(),
            payload(125)
        );
    }
    panic!("no successful retry");
}

#[test]
fn packed_encoding_round_trips_each_value_kind_and_oversize_keys() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [15; 16], options()).unwrap();
    let c = db.create_collection().unwrap();
    let empty = db.create_collection().unwrap();
    let floats = [0x8000_0000_0000_0000, 0x7ff8_0000_0000_0017];
    let mut t = db.begin();
    let long = vec![0xff; 8192];
    let inner = db
        .list()
        .unwrap()
        .list_push(&db.boolean(false).unwrap())
        .unwrap()
        .list_push(&db.integer(i64::MIN).unwrap())
        .unwrap();
    let values = [
        db.none().unwrap(),
        db.boolean(true).unwrap(),
        db.integer(i64::MAX).unwrap(),
        db.unsigned(u64::MAX).unwrap(),
        db.bytes(b"\0\xff").unwrap(),
        inner.clone(),
        db.map().unwrap().map_set(b"\xff", &inner).unwrap(),
    ];
    for (i, v) in values.iter().enumerate() {
        t.put(c, &[i as u8], v).unwrap();
    }
    for (i, bits) in floats.iter().enumerate() {
        t.put(
            c,
            &[10 + i as u8],
            &db.float(f64::from_bits(*bits)).unwrap(),
        )
        .unwrap();
    }
    t.put(c, &long, &inner).unwrap();
    t.commit().unwrap();
    drop(t);
    drop(db);
    let db = Database::open_on(disk, limits()).unwrap();
    let s = db.snapshot();
    let c = db.collection_id(c.as_u64());
    assert_eq!(s.count(db.collection_id(empty.as_u64())), Ok(0));
    for (i, v) in values.iter().enumerate() {
        assert_eq!(s.get(c, &[i as u8]).unwrap().as_ref(), Some(v));
    }
    for (i, bits) in floats.iter().enumerate() {
        assert_eq!(
            s.get(c, &[10 + i as u8])
                .unwrap()
                .unwrap()
                .as_f64()
                .unwrap()
                .to_bits(),
            *bits
        );
    }
    assert_eq!(s.get(c, &long).unwrap(), Some(inner));
}

#[cfg(all(
    feature = "replication",
    any(target_os = "linux", target_os = "macos", windows)
))]
#[path = "support/capacity_follower.rs"]
mod capacity_follower;

#[test]
fn collection_cardinality_and_value_breadth_are_independent() {
    let limits = Limits {
        max_entries: 1,
        max_collection_keys: 3,
        ..Limits::default()
    };
    for options in [
        DatabaseOptions::from(limits),
        DatabaseOptions::from(limits).with_packed_pages(),
        DatabaseOptions::from(limits).with_file_capacity(storage::FileCapacity::Unbounded),
    ] {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(disk.clone(), [81; 16], options).unwrap();
        let c = db.create_collection().unwrap();
        let v = db.none().unwrap();
        let list = db.list().unwrap().list_push(&v).unwrap();
        assert_eq!(list.list_push(&v).err(), Some(Error::Limit));
        let map = db.map().unwrap().map_set(b"x", &list).unwrap();
        assert_eq!(map.map_set(b"y", &v).err(), Some(Error::Limit));
        let mut tx = db.begin();
        for key in [b"a", b"b", b"c"] {
            tx.put(c, key, &map).unwrap();
        }
        tx.commit().unwrap();
        drop(tx);
        let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
        let mut tx = db.begin();
        tx.put(c, b"d", &v).unwrap();
        assert_eq!(tx.commit(), Err(Error::Limit));
        drop(tx);
        let mut tx = db.begin();
        tx.delete(c, b"a").unwrap();
        tx.put(c, b"d", &v).unwrap();
        tx.commit().unwrap();
        drop(tx);
        drop(db);
        let smaller = Limits {
            max_collection_keys: 2,
            max_entries: 100,
            ..limits
        };
        assert_eq!(
            Database::open_on(disk.clone(), smaller).err(),
            Some(Error::Limit)
        );
        let db = Database::open_on(disk.clone(), limits).unwrap();
        let c = db.collection_id(1);
        assert_eq!(db.snapshot().count(c), Ok(3));
        assert_eq!(db.snapshot().get(c, b"a").unwrap(), None);
        assert_eq!(
            db.retained_snapshot(bookmark)
                .unwrap()
                .get(c, b"a")
                .unwrap(),
            Some(map)
        );
        drop(db);
        let wire = storage::export_logical_on(disk, limits).unwrap();
        let copy = SimulatedDisk::new().unwrap();
        assert_eq!(
            storage::import_logical_on(&wire, copy.clone(), smaller),
            Err(Error::Limit)
        );
        storage::import_logical_on(&wire, copy, limits).unwrap();
    }
    let db = Database::with_limits(Limits {
        max_entries: 3,
        max_collection_keys: 0,
        ..limits
    })
    .unwrap();
    let c = db.create_collection().unwrap();
    let value = db.list().unwrap().list_push(&db.none().unwrap()).unwrap();
    let mut tx = db.begin();
    tx.put(c, b"x", &value).unwrap();
    assert_eq!(tx.commit(), Err(Error::Limit));
}

#[test]
fn validation_read_failure_aborts_before_publication() {
    use weekend_db::{TransactionState, Validation, storage::Fault};

    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [37; 16], options()).unwrap();
    fill(&db, 1);
    drop(db);

    let db = Database::open_on(disk.clone(), limits()).unwrap();
    let collection = db.collection_id(1);
    let key = 0u32.to_be_bytes();
    let before = disk.durable_image().unwrap();
    let revision = db.snapshot().revision();
    let mut draft = db.begin_with_validation(Validation::Records);
    draft.delete(collection, &key).unwrap();
    disk.arm(0, Fault::Error);
    assert_eq!(draft.commit(), Err(Error::Io));
    assert_eq!(draft.state(), TransactionState::Aborted);
    assert_eq!(draft.commit(), Err(Error::Closed));
    disk.clear_fault();
    assert!(!db.requires_recovery());
    assert_eq!(disk.durable_image().unwrap(), before);
    assert_eq!(db.snapshot().revision(), revision);
    let mut retry = db.begin_with_validation(Validation::Records);
    retry.delete(collection, &key).unwrap();
    assert_eq!(retry.commit(), Ok(revision + 1));
    drop(retry);
    drop(draft);
    drop(db);
    let db = Database::open_on(disk, limits()).unwrap();
    assert_eq!(db.snapshot().revision(), revision + 1);
    assert_eq!(db.snapshot().get(db.collection_id(1), &key), Ok(None));
}

#[test]
fn failed_packed_observation_keeps_prior_edits_and_adds_no_dependency() {
    use weekend_db::{Validation, storage::Fault};

    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [37; 16], options()).unwrap();
    fill(&db, 2);
    drop(db);

    let db = Database::open_on(disk.clone(), limits()).unwrap();
    let c = db.collection_id(1);
    let staged = 0u32.to_be_bytes();
    let observed = 1u32.to_be_bytes();
    let mut draft = db.begin_with_validation(Validation::Records);
    draft.put(c, &staged, &db.unsigned(20).unwrap()).unwrap();
    disk.arm(0, Fault::Error);
    assert_eq!(draft.get(c, &observed), Err(Error::Io));
    disk.clear_fault();

    let mut retry = db.begin_with_validation(Validation::Records);
    disk.arm(0, Fault::Error);
    assert_eq!(retry.get(c, &observed), Err(Error::Io));
    disk.clear_fault();
    assert_eq!(
        retry.get(c, &observed).unwrap().unwrap().as_bytes(),
        Ok(payload(1).as_slice())
    );
    let mut concurrent = db.begin();
    concurrent
        .put(c, &observed, &db.unsigned(21).unwrap())
        .unwrap();
    concurrent.commit().unwrap();
    assert_eq!(retry.commit(), Err(Error::Conflict));
    draft.commit().unwrap();
    for (key, value) in [(staged, 20), (observed, 21)] {
        assert_eq!(
            db.snapshot().get(c, &key).unwrap().unwrap().as_u64(),
            Ok(value)
        );
    }
}

#[test]
fn packed_copy_keeps_unchanged_updated_and_deleted_rows_distinct() {
    let disk = SimulatedDisk::new().unwrap();
    let mut db = Database::create_on_with_options(disk.clone(), [27; 16], options()).unwrap();
    fill(&db, 3);
    let changed = db.collection_id(1);
    let untouched = db.create_collection().unwrap();
    let mut tx = db.begin();
    tx.put(untouched, b"fixed", &db.unsigned(42).unwrap())
        .unwrap();
    tx.commit().unwrap();
    drop(tx);
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let mut tx = db.begin();
    tx.put(changed, &0u32.to_be_bytes(), &db.bytes(b"new").unwrap())
        .unwrap();
    tx.commit().unwrap();
    drop(tx);
    let mut tx = db.begin();
    tx.delete(changed, &1u32.to_be_bytes()).unwrap();
    tx.commit().unwrap();
    drop(tx);

    let copy = SimulatedDisk::new().unwrap();
    db.compact_to(copy.clone()).unwrap();
    drop(db);
    // Physical sizes from the original packed writer for this exact edit history.
    assert_eq!(disk.durable_image().unwrap().len(), 114688);
    assert_eq!(copy.durable_image().unwrap().len(), 57344);
    for store in [disk, copy] {
        let db = Database::open_on(store, limits()).unwrap();
        let changed = db.collection_id(1);
        let untouched = db.collection_id(2);
        let current = db.snapshot();
        let old = db.retained_snapshot(retained).unwrap();
        check_all(&old, changed, 3, false);
        assert_eq!(current.count(changed), Ok(2));
        assert_eq!(
            current
                .get(changed, &0u32.to_be_bytes())
                .unwrap()
                .unwrap()
                .as_bytes(),
            Ok(&b"new"[..])
        );
        assert!(current.get(changed, &1u32.to_be_bytes()).unwrap().is_none());
        for view in [old, current] {
            assert_eq!(
                view.get(untouched, b"fixed").unwrap().unwrap().as_u64(),
                Ok(42)
            );
        }
    }
}

#[test]
fn publication_installs_the_directory_returned_by_the_writer() {
    for packed in [false, true] {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(
            disk.clone(),
            [42; 16],
            if packed { options() } else { limits().into() },
        )
        .unwrap();
        let c = db.create_collection().unwrap();
        let before = db.snapshot();
        let mut tx = db.begin();
        let value = db.integer(37).unwrap();
        tx.put(c, b"key", &value).unwrap();
        let revision = tx.commit().unwrap();

        // An unmodified reader must go through the new packed directory.
        // The eager format keeps the same value directly in the published head.
        disk.arm(usize::MAX, storage::Fault::Error);
        assert_eq!(db.snapshot().get(c, b"key"), Ok(Some(value.clone())));
        let reads = disk.trace().unwrap();
        assert_eq!(
            reads.iter().any(|e| e.kind == storage::IoKind::Read),
            packed
        );
        disk.clear_fault();
        assert_eq!(before.get(c, b"key"), Ok(None));
        assert_eq!(db.snapshot().revision(), revision);
        drop(tx);
        drop(before);
        drop(db);
        let reopened = Database::open_on(disk, limits()).unwrap();
        assert_eq!(reopened.snapshot().revision(), revision);
        assert_eq!(
            reopened.snapshot().get(reopened.collection_id(1), b"key"),
            Ok(Some(value))
        );
    }
}

#[test]
fn packed_leaf_rewrite_merges_prefix_equal_gap_and_trailing_edits() {
    use std::collections::BTreeMap;

    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [43; 16], options()).unwrap();
    let c = db.create_collection().unwrap();
    // Two of these rows fit in a leaf. The third starts the next leaf.
    let original: BTreeMap<u8, Vec<u8>> = (1..=7).map(|i| (i * 32, vec![i; 1400])).collect();
    let mut tx = db.begin();
    for (&key, bytes) in original.iter().rev() {
        tx.put(c, &[key], &db.bytes(bytes).unwrap()).unwrap();
    }
    tx.commit().unwrap();
    drop(tx);
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let before = disk.durable_image().unwrap();
    let leaf_count = |bytes: &[u8]| {
        let (regions, tail) = bytes.as_chunks::<4096>();
        assert!(tail.is_empty());
        regions
            .iter()
            .filter(|block| block[8..12] == 4u32.to_le_bytes())
            .count()
    };
    assert_eq!(leaf_count(&before), 4);

    let mut expected = original.clone();
    let mut tx = db.begin();
    // Insert after the final key, delete a leaf's first row, add a prefix,
    // replace an existing row, and insert between rows in the first leaf.
    for (key, byte) in [
        (255, Some(9)),
        (160, None),
        (0, Some(10)),
        (64, Some(11)),
        (48, Some(12)),
    ] {
        if let Some(byte) = byte {
            tx.put(c, &[key], &db.bytes(&[byte]).unwrap()).unwrap();
            expected.insert(key, vec![byte]);
        } else {
            tx.delete(c, &[key]).unwrap();
            expected.remove(&key);
        }
    }
    tx.commit().unwrap();
    drop(tx);
    drop(db);

    let after = disk.durable_image().unwrap();
    assert_eq!(leaf_count(&after[before.len()..]), 3);
    let db = Database::open_on(disk, limits()).unwrap();
    let c = db.collection_id(1);
    for (snapshot, model) in [
        (db.snapshot(), expected),
        (db.retained_snapshot(retained).unwrap(), original),
    ] {
        let actual: Vec<_> = snapshot
            .scan(c)
            .unwrap()
            .into_iter()
            .map(|(key, value)| (key, value.as_bytes().unwrap().to_vec()))
            .collect();
        let ordered: Vec<_> = model.into_iter().map(|(k, v)| (vec![k], v)).collect();
        assert_eq!(actual, ordered);
    }
}

#[test]
fn writer_splits_only_past_leaf_payload_and_branch_fanout_limits() {
    // One byte of key, plus 16 bytes of row framing and five bytes of byte-value framing.
    const ROW_OVERHEAD: usize = 22;
    const PAYLOAD: usize = 4096 - 64;

    let check = |sizes: &[usize], expected_leaves: &[usize], expected_branches: &[usize]| {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(disk.clone(), [61; 16], options()).unwrap();
        let c = db.create_collection().unwrap();
        let empty = db.retain_snapshot(&db.snapshot()).unwrap();
        let start = disk.durable_image().unwrap().len();
        let mut tx = db.begin();
        for (key, size) in sizes.iter().copied().enumerate() {
            let key = u8::try_from(key).unwrap();
            tx.put(c, &[key], &db.bytes(&vec![key; size]).unwrap())
                .unwrap();
        }
        tx.commit().unwrap();
        drop(tx);
        // The live tree uses fence keys built by the writer. Reopen reconstructs them.
        assert_eq!(
            db.snapshot()
                .get(c, &[0])
                .unwrap()
                .unwrap()
                .as_bytes()
                .unwrap(),
            vec![0; sizes[0]]
        );
        drop(db);

        let image = disk.durable_image().unwrap();
        let (regions, tail) = image[start..].as_chunks::<4096>();
        assert!(tail.is_empty());
        let lengths = |kind: u32| -> Vec<usize> {
            regions
                .iter()
                .filter(|b| &b[..8] == b"WDBOBJ01" && b[8..12] == kind.to_le_bytes())
                .map(|b| {
                    usize::try_from(u64::from_le_bytes(b[16..24].try_into().unwrap())).unwrap()
                })
                .collect()
        };
        assert_eq!(lengths(4), expected_leaves);
        assert_eq!(
            lengths(5),
            expected_branches.iter().map(|n| n * 8).collect::<Vec<_>>()
        );

        let db = ReadOnlyDatabase::open_on(disk, options()).unwrap();
        db.check().unwrap();
        let c = db.collection_id(1);
        assert_eq!(db.retained_snapshot(empty).unwrap().count(c), Ok(0));
        let current = db.snapshot();
        assert_eq!(current.count(c), Ok(sizes.len()));
        for (key, size) in sizes.iter().copied().enumerate() {
            let key = u8::try_from(key).unwrap();
            let row = current.get(c, &[key]).unwrap().unwrap();
            assert_eq!(row.as_bytes().unwrap(), vec![key; size]);
        }
    };

    let exact = PAYLOAD - 2 * ROW_OVERHEAD;
    check(&[0, exact], &[PAYLOAD], &[1]);
    check(
        &[0, exact + 1],
        &[ROW_OVERHEAD, PAYLOAD - ROW_OVERHEAD + 1],
        &[2],
    );
    check(&[PAYLOAD + 1 - ROW_OVERHEAD], &[PAYLOAD + 1], &[1]);
    for (count, branches) in [(128, &[128][..]), (129, &[128, 1][..])] {
        check(
            &vec![PAYLOAD - ROW_OVERHEAD; count],
            &vec![PAYLOAD; count],
            branches,
        );
    }
}

fn retry_packed_commit_after_each_refusal(
    disk: &SimulatedDisk,
    revision: u64,
    prepare: impl Fn(&Database, &mut weekend_db::Transaction<'_>),
) {
    let image = disk.durable_image().unwrap();
    let allocator = std::sync::Arc::new(allocator::TestAllocator::default());
    let open = |disk: &SimulatedDisk| {
        Database::open_on_with_options(disk.clone(), options().with_allocator(allocator.handle()))
            .unwrap()
    };
    let edit = |db: &Database, allowance| {
        let mut tx = db.begin();
        prepare(db, &mut tx);
        let before = allocator.requests();
        let result = match allowance {
            Some(n) => allocator.with_refusal(n, || tx.commit()),
            None => tx.commit(),
        };
        (result, allocator.requests() - before)
    };
    let reference = SimulatedDisk::from_image(&image).unwrap();
    let db = open(&reference);
    let (result, requests) = edit(&db, None);
    assert_eq!(result, Ok(revision + 1));
    assert!(requests > 0);
    drop(db);
    let expected = reference.durable_image().unwrap();
    let db = open(disk);
    for allowed in 0..requests {
        assert_eq!(
            edit(&db, Some(allowed)).0,
            Err(Error::OutOfMemory),
            "allocation {allowed}"
        );
        assert_eq!(db.snapshot().revision(), revision);
        assert!(disk.durable_image().unwrap() == image);
    }
    assert_eq!(edit(&db, Some(requests)).0, Ok(revision + 1));
    drop(db);
    assert!(disk.durable_image().unwrap() == expected);
}

#[test]
fn packed_catalog_growth_refusals_leave_the_file_exactly_retryable() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [39; 16], options()).unwrap();
    // DATA starts with three words. Each collection takes four more, plus
    // one pointer for a nonempty collection in this fixture. At 8, 16, 32
    // and 64 words the next field is an ID, branch count, row count or pointer.
    let populated = [
        true, true, false, false, false, true, true, true, true, true, true, true, true,
    ];
    for present in populated {
        let c = db.create_collection().unwrap();
        if present {
            let mut tx = db.begin();
            tx.put(c, b"key", &db.bytes(b"before").unwrap()).unwrap();
            tx.commit().unwrap();
        }
    }
    let old = db.retain_snapshot(&db.snapshot()).unwrap();
    let revision = db.snapshot().revision();
    drop(db);
    retry_packed_commit_after_each_refusal(&disk, revision, |db, tx| {
        tx.put(db.collection_id(13), b"key", &db.bytes(b"after").unwrap())
            .unwrap();
    });
    let db = Database::open_on_with_options(disk, options()).unwrap();
    for (snapshot, last) in [
        (db.snapshot(), b"after".as_slice()),
        (db.retained_snapshot(old).unwrap(), b"before"),
    ] {
        for (i, &present) in populated.iter().enumerate() {
            let c = db.collection_id(i as u64 + 1);
            assert_eq!(snapshot.count(c), Ok(usize::from(present)));
            if present {
                let bytes = if i + 1 == populated.len() {
                    last
                } else {
                    b"before"
                };
                assert_eq!(
                    snapshot
                        .get(c, b"key")
                        .unwrap()
                        .unwrap()
                        .as_bytes()
                        .unwrap(),
                    bytes
                );
            }
        }
    }
}

#[test]
fn packed_edit_refusals_preserve_shared_branches_and_retry_prefix_and_tail_rows() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [40; 16], options()).unwrap();
    let many = db.create_collection().unwrap();
    let single = db.create_collection().unwrap();
    let empty = db.create_collection().unwrap();
    let wide = [0x51; 4000];
    let mut tx = db.begin();
    // One row per leaf, with the last key alone in the second branch.
    let value = db.bytes(&wide).unwrap();
    for i in 0..129u16 {
        tx.put(many, &i.to_be_bytes(), &value).unwrap();
    }
    tx.put(single, b"m", &db.bytes(b"middle").unwrap()).unwrap();
    tx.commit().unwrap();
    drop(tx);
    let old = db.retain_snapshot(&db.snapshot()).unwrap();
    let revision = db.snapshot().revision();
    drop(db);
    let prefix = [0xa1; 4010];
    let tail = [0xb2; 4011];
    retry_packed_commit_after_each_refusal(&disk, revision, |db, tx| {
        for (id, key, bytes) in [
            (
                many.as_u64(),
                128u16.to_be_bytes().as_slice(),
                b"changed".as_slice(),
            ),
            (single.as_u64(), b"a", prefix.as_slice()),
            (single.as_u64(), b"z", tail.as_slice()),
            (empty.as_u64(), b"first", b"inserted"),
        ] {
            tx.put(db.collection_id(id), key, &db.bytes(bytes).unwrap())
                .unwrap();
        }
    });
    let db = Database::open_on_with_options(disk, options()).unwrap();
    for (snapshot, changed) in [
        (db.snapshot(), true),
        (db.retained_snapshot(old).unwrap(), false),
    ] {
        let many = db.collection_id(many.as_u64());
        let single = db.collection_id(single.as_u64());
        let empty = db.collection_id(empty.as_u64());
        assert_eq!(snapshot.count(many), Ok(129));
        for i in 0..129u16 {
            let expected = if changed && i == 128 {
                b"changed".as_slice()
            } else {
                wide.as_slice()
            };
            assert_eq!(
                snapshot
                    .get(many, &i.to_be_bytes())
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                expected
            );
        }
        for (id, key, expected) in [
            (single, b"m".as_slice(), Some(b"middle".as_slice())),
            (single, b"a", changed.then_some(prefix.as_slice())),
            (single, b"z", changed.then_some(tail.as_slice())),
            (empty, b"first", changed.then_some(b"inserted")),
        ] {
            let found = snapshot.get(id, key).unwrap();
            assert_eq!(found.as_ref().map(|v| v.as_bytes().unwrap()), expected);
        }
    }
}

#[test]
fn refusal_during_first_branch_split_preserves_full_retained_branch() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [41; 16], options()).unwrap();
    let collection = db.create_collection().unwrap();
    let original = [0x65; 4000];
    let value = db.bytes(&original).unwrap();
    let mut tx = db.begin();
    for key in 0..128u16 {
        tx.put(collection, &key.to_be_bytes(), &value).unwrap();
    }
    tx.commit().unwrap();
    drop(tx);
    let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
    let revision = db.snapshot().revision();
    drop(db);

    let added = [0x76; 4000];
    retry_packed_commit_after_each_refusal(&disk, revision, |db, tx| {
        tx.put(
            db.collection_id(collection.as_u64()),
            &128u16.to_be_bytes(),
            &db.bytes(&added).unwrap(),
        )
        .unwrap();
    });
    let db = Database::open_on_with_options(disk, options()).unwrap();
    let collection = db.collection_id(collection.as_u64());
    for (snapshot, count) in [
        (db.snapshot(), 129),
        (db.retained_snapshot(bookmark).unwrap(), 128),
    ] {
        assert_eq!(snapshot.count(collection), Ok(count));
        for key in 0..128u16 {
            assert_eq!(
                snapshot
                    .get(collection, &key.to_be_bytes())
                    .unwrap()
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                original
            );
        }
        let last = snapshot.get(collection, &128u16.to_be_bytes()).unwrap();
        assert_eq!(
            last.as_ref().map(|v| v.as_bytes().unwrap()),
            (count == 129).then_some(added.as_slice())
        );
    }
}

#[test]
fn one_key_edit_uses_the_selected_directory_encoding() {
    for packed in [false, true] {
        let disk = SimulatedDisk::new().unwrap();
        let opts = if packed { options() } else { limits().into() };
        let db = Database::create_on_with_options(disk.clone(), [86; 16], opts).unwrap();
        let c = db.create_collection().unwrap();
        let empty = db.retain_snapshot(&db.snapshot()).unwrap();
        let start = disk.durable_image().unwrap().len();
        let mut tx = db.begin();
        tx.put(c, b"k", &db.unsigned(42).unwrap()).unwrap();
        tx.commit().unwrap();
        drop(tx);
        drop(db);

        let image = disk.durable_image().unwrap();
        let (regions, tail) = image[start..].as_chunks::<{ storage::REGION }>();
        assert!(tail.is_empty());
        let kinds: Vec<_> = regions
            .iter()
            .map(|region| {
                assert_eq!(&region[..8], b"WDBOBJ01");
                u32::from_le_bytes(region[8..12].try_into().unwrap())
            })
            .collect();
        // Packed rows inline the scalar in a leaf and branch. V2 emits a VALUE.
        let expected: &[u32] = if packed { &[4, 5, 2, 3] } else { &[1, 2, 3] };
        assert_eq!(kinds, expected, "packed={packed}");
        let view = ReadOnlyDatabase::open_on(disk, limits().into()).unwrap();
        view.check().unwrap();
        let c = view.collection_id(1);
        assert_eq!(
            view.snapshot().get(c, b"k").unwrap().unwrap().as_u64(),
            Ok(42)
        );
        assert_eq!(
            view.retained_snapshot(empty).unwrap().get(c, b"k").unwrap(),
            None
        );
    }
}
