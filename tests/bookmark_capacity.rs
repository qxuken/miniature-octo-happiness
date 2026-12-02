//! Native retained-history acceptance workload. Uses real file publication barriers.
#![cfg(any(target_os = "macos", target_os = "linux", windows))]
#[path = "support/bookmark_io.rs"]
mod bookmark_io;
use bookmark_io::Meter;
use std::{fs, path::Path, time::Instant};
use weekend_db::{
    Database, DatabaseOptions, Limits,
    storage::{FileCapacity, FileStore},
};

fn edit(db: &Database, value: u64) -> u64 {
    let mut draft = db.begin();
    draft
        .put(db.collection_id(1), b"k", &db.unsigned(value).unwrap())
        .unwrap();
    draft.commit().unwrap()
}

fn verify(path: &Path, limits: Limits, n: u64, distinct: bool, last: u64, rev: u64) -> usize {
    let meter = Meter::default();
    let start = Instant::now();
    let db = Database::open_on(meter.wrap(FileStore::open(path).unwrap()), limits).unwrap();
    meter.finish("reopen", start);
    let start = Instant::now();
    let c = db.collection_id(1);
    assert_eq!(db.snapshot().revision(), rev);
    assert_eq!(
        db.snapshot().get(c, b"k").unwrap().unwrap().as_u64(),
        Ok(last)
    );
    let ids = db.retained_ids().unwrap();
    assert_eq!(ids.len(), n as usize);
    for (i, id) in ids.into_iter().enumerate() {
        assert_eq!(id, i as u64 + 1);
        let old = db.retained_snapshot(id).unwrap();
        assert_eq!(old.revision(), if distinct { 3 + 2 * i as u64 } else { 2 });
        assert_eq!(
            old.get(c, b"k").unwrap().unwrap().as_u64(),
            Ok(if distinct { id } else { 0 })
        );
    }
    meter.finish("verify_ids_and_values", start);
    db.memory_usage().peak_bytes
}
fn workload(dir: &Path, n: u64, distinct: bool, compare_windows: bool) -> u64 {
    let src = dir.join("source");
    let dst = dir.join("copy");
    let limits = Limits {
        max_live_bytes: 64 << 20,
        ..Limits::default()
    };
    let start = Instant::now();
    let meter = Meter::default();
    let db = Database::create_on_with_options(
        meter.wrap(FileStore::create(&src).unwrap()),
        [31; 16],
        DatabaseOptions::from(limits).with_file_capacity(FileCapacity::Unbounded),
    )
    .unwrap();
    db.create_collection().unwrap();
    edit(&db, 0);
    let shared = db.snapshot();
    meter.finish("seed", start);
    let phase = Instant::now();
    let mut edit_time = std::time::Duration::ZERO;
    for id in 1..=n {
        if distinct {
            let t = Instant::now();
            edit(&db, id);
            edit_time += t.elapsed();
        }
        let snap = if distinct {
            db.snapshot()
        } else {
            shared.clone()
        };
        assert_eq!(db.retain_snapshot(&snap), Ok(id));
    }
    assert_eq!(meter.counts()[2], 3 * n * (1 + u64::from(distinct)));
    meter.finish("publish_edits_and_bookmarks", phase);
    println!("edit_ms={:.2}", edit_time.as_secs_f64() * 1000.);
    drop(shared);
    let before = db.storage_space().unwrap().committed_bytes;
    let rev = edit(&db, n + 1);
    let appended = db.storage_space().unwrap().committed_bytes - before;
    let writer = db.memory_usage().peak_bytes;
    drop(db);
    let reopened = verify(&src, limits, n, distinct, n + 1, rev);
    let phase = Instant::now();
    let meter = Meter::default();
    let mut db = Database::open_on(meter.wrap(FileStore::open(&src).unwrap()), limits).unwrap();
    meter.finish("open_for_compaction", phase);
    let phase = Instant::now();
    let dst_meter = Meter::default();
    let stats = db
        .compact_to(dst_meter.wrap(FileStore::create(&dst).unwrap()))
        .unwrap();
    assert_eq!(dst_meter.counts()[2], 3);
    meter.finish("compact_source", phase);
    dst_meter.finish("compact_destination", phase);
    let compact = db.memory_usage().peak_bytes;
    drop(db);
    let copied = verify(&dst, limits, n, distinct, n + 1, rev);
    for peak in [writer, reopened, compact, copied] {
        assert!(peak <= limits.max_live_bytes);
    }
    println!(
        "bookmarks={n} distinct={distinct} append={appended} bytes compacted={} writer_peak={writer} reopen_peak={reopened} compact_peak={compact} copy_reopen_peak={copied} elapsed={:?}",
        stats.after_bytes,
        start.elapsed()
    );
    if compare_windows {
        // Alternate order so warmed file caches do not consistently favor either mode.
        let original = fs::read(&dst).unwrap();
        let mut db = Database::open_file(&src, limits).unwrap();
        for window in [4096, 1 << 20, 1 << 20, 4096] {
            let path = dir.join("comparison");
            let meter = Meter::default();
            let output = meter.with_window(FileStore::create(&path).unwrap(), window);
            let start = Instant::now();
            db.compact_to(output).unwrap();
            assert_eq!(meter.counts()[2], 3);
            println!("comparison_window={window}");
            meter.finish("same_source_compaction", start);
            assert_eq!(fs::read(&path).unwrap(), original);
            fs::remove_file(path).unwrap();
            assert!(db.memory_usage().peak_bytes <= limits.max_live_bytes);
        }
    }
    fs::remove_file(src).unwrap();
    fs::remove_file(dst).unwrap();
    appended
}

#[test]
#[ignore = "30,000 native bookmark publications and 20,000 distinct data revisions"]
fn retained_roots_beyond_legacy_data_limit() {
    let dir = std::env::temp_dir().join(format!("wdb-bookmarks-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let zero = workload(&dir, 0, false, false);
    assert_eq!(workload(&dir, 10_000, false, false), zero);
    assert_eq!(workload(&dir, 20_000, true, false), zero);
    fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore = "short native publication and compaction I/O profile"]
fn profile_distinct_bookmarks() {
    let dir = std::env::temp_dir().join(format!("wdb-bookmark-profile-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    workload(&dir, 512, true, true);
    fs::remove_dir(dir).unwrap();
}

#[test]
fn compact_batches_only_contiguous_tail_bytes_before_publication() {
    let dir = std::env::temp_dir().join(format!("wdb-bookmark-batch-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("source");
    let mut db = Database::create_file_with_options(
        &source,
        DatabaseOptions::default().with_file_capacity(FileCapacity::Unbounded),
    )
    .unwrap();
    let collection = db.create_collection().unwrap();
    for i in 1..=32 {
        edit(&db, i);
        db.retain_snapshot(&db.snapshot()).unwrap();
    }
    let mut tx = db.begin();
    tx.put(collection, b"blob", &db.bytes(&[1; 8192]).unwrap())
        .unwrap();
    tx.commit().unwrap();
    drop(tx);
    let copy = |db: &mut Database, name, window| {
        let path = dir.join(name);
        let meter = Meter::default();
        db.compact_to(meter.with_window(FileStore::create(&path).unwrap(), window))
            .unwrap();
        (fs::read(path).unwrap(), meter.counts())
    };
    let (expected, narrow) = copy(&mut db, "narrow", 4096);
    let (actual, wide) = copy(&mut db, "wide", 1 << 20);
    assert_eq!(expected, actual);
    assert_eq!((narrow[2], wide[2]), (3, 3));
    assert!(
        wide[1] * 4 < narrow[1],
        "wide writes {}, narrow {}",
        wide[1],
        narrow[1]
    );
    drop(db);
    fs::remove_dir_all(dir).unwrap();
}
