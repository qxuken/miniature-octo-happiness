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
fn workload(dir: &Path, n: u64, distinct: bool) -> u64 {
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
    fs::remove_file(src).unwrap();
    fs::remove_file(dst).unwrap();
    appended
}

#[test]
#[ignore = "30,000 native bookmark publications and 20,000 distinct data revisions"]
fn retained_roots_beyond_legacy_data_limit() {
    let dir = std::env::temp_dir().join(format!("wdb-bookmarks-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let zero = workload(&dir, 0, false);
    assert_eq!(workload(&dir, 10_000, false), zero);
    assert_eq!(workload(&dir, 20_000, true), zero);
    fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore = "short native publication and compaction I/O profile"]
fn profile_distinct_bookmarks() {
    let dir = std::env::temp_dir().join(format!("wdb-bookmark-profile-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    workload(&dir, 512, true);
    fs::remove_dir(dir).unwrap();
}
