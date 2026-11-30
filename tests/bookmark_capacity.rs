//! Native retained-history acceptance workload. Uses real file publication barriers.
#![cfg(any(target_os = "macos", target_os = "linux", windows))]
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
    let db = Database::open_file(path, limits).unwrap();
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
    let db = Database::create_file_with_options(
        &src,
        DatabaseOptions::from(limits).with_file_capacity(FileCapacity::Unbounded),
    )
    .unwrap();
    db.create_collection().unwrap();
    edit(&db, 0);
    let shared = db.snapshot();
    for id in 1..=n {
        if distinct {
            edit(&db, id);
        }
        let snap = if distinct {
            db.snapshot()
        } else {
            shared.clone()
        };
        assert_eq!(db.retain_snapshot(&snap), Ok(id));
    }
    drop(shared);
    let before = db.storage_space().unwrap().committed_bytes;
    let rev = edit(&db, n + 1);
    let appended = db.storage_space().unwrap().committed_bytes - before;
    let writer = db.memory_usage().peak_bytes;
    drop(db);
    let reopened = verify(&src, limits, n, distinct, n + 1, rev);
    let mut db = Database::open_file(&src, limits).unwrap();
    let stats = db.compact_to(FileStore::create(&dst).unwrap()).unwrap();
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
