use std::{
    collections::VecDeque,
    path::Path,
    sync::{
        Barrier,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use weekend_db::{Database, Limits, Snapshot, storage};
const CAP: usize = 16 * 1024 * 1024;
const WRITES: u64 = 32;
fn limits() -> Limits {
    Limits {
        max_live_bytes: CAP,
        ..Limits::default()
    }
}
// The first update visits slot zero. Unvisited slots still contain the seed.
fn expected(writes: u64, slot: u64, pairs: u64) -> u64 {
    if writes <= slot {
        0
    } else {
        writes - (writes - slot - 1) % pairs
    }
}

fn pair(s: &Snapshot<'_>, db: &Database, writer: u8, slot: u64) -> u64 {
    let c = db.collection_id(1);
    let read = |side| {
        s.get(c, &[writer, side, slot as u8])
            .unwrap()
            .unwrap()
            .as_u64()
            .unwrap()
    };
    let (a, b) = (read(0), read(1));
    assert_eq!(a, b, "torn paired-key transaction");
    a
}
fn verify_rows(s: &Snapshot<'_>, db: &Database, writes: u64, pairs: u64) {
    assert_eq!(s.scan(db.collection_id(1)).unwrap().len() as u64, 4 * pairs);
    for w in 0..2 {
        for slot in 0..pairs {
            assert_eq!(
                pair(s, db, w, slot),
                expected(writes, slot, pairs),
                "writer {w}, slot {slot}"
            );
        }
    }
}
fn verify(
    db: &Database,
    writes: u64,
    retained: &VecDeque<(u64, u64, u64)>,
    revision: u64,
    pairs: u64,
) {
    let s = db.snapshot();
    assert_eq!(s.revision(), revision);
    verify_rows(&s, db, writes, pairs);
    assert_eq!(
        db.retained_ids().unwrap(),
        retained.iter().map(|r| r.0).collect::<Vec<_>>()
    );
    for &(id, value, rev) in retained {
        let old = db.retained_snapshot(id).unwrap();
        assert_eq!(old.revision(), rev);
        verify_rows(&old, db, value, pairs);
    }
    let m = db.memory_usage();
    assert!(m.live_bytes <= m.peak_bytes && m.peak_bytes <= CAP);
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        (4..=5).contains(&args.len()),
        "usage: soak NEW_DIRECTORY SECONDS MAX_ROUNDS [PAIRS_PER_WRITER]"
    );
    let pairs = args.get(4).map_or(1, |s| s.parse::<u64>().unwrap());
    assert!((1..=256).contains(&pairs));
    let records = 4 * pairs;
    let seconds: u64 = args[2].parse().unwrap();
    let max_rounds: u64 = args[3].parse().unwrap();
    assert!((1..=86400).contains(&seconds) && (1..=100000).contains(&max_rounds));
    let dir = Path::new(&args[1]);
    std::fs::create_dir(dir).expect("output must be new");
    let path = dir.join("live.db");
    let backup = dir.join("backup.db");
    let restore = dir.join("restore.db");
    let db = Database::create_file(&path, limits()).unwrap();
    let c = db.create_collection().unwrap();
    let mut tx = db.begin();
    for w in 0..2 {
        for k in 0..2 {
            for slot in 0..pairs {
                tx.put(c, &[w, k, slot as u8], &db.unsigned(0).unwrap())
                    .unwrap();
            }
        }
    }
    tx.commit().unwrap();
    drop(tx);
    drop(db);
    let start = Instant::now();
    let mut retained = VecDeque::new();
    let mut rounds = 0;
    let mut total_reads = 0;
    while rounds < max_rounds && start.elapsed() < Duration::from_secs(seconds) {
        let round_started = Instant::now();
        let db = Database::open_file(&path, limits()).unwrap();
        let pinned = db.snapshot();
        let old = rounds * WRITES;
        let barrier = Barrier::new(5);
        let stop = AtomicBool::new(false);
        let reads = AtomicU64::new(0);
        let writers_started = Instant::now();
        std::thread::scope(|scope| {
            let readers: Vec<_> = (0..2)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        let mut slot = old % pairs;
                        loop {
                            let s = db.snapshot();
                            for w in 0..2 {
                                let value = pair(&s, &db, w, slot);
                                assert!(
                                    (expected(old, slot, pairs)
                                        ..=expected(old + WRITES, slot, pairs))
                                        .contains(&value)
                                );
                                assert!(value == 0 || (value - 1) % pairs == slot);
                            }
                            slot = (slot + 1) % pairs;
                            reads.fetch_add(1, Ordering::Relaxed);
                            if stop.load(Ordering::Acquire) {
                                break;
                            }
                        }
                    })
                })
                .collect();
            let writers: Vec<_> = (0..2)
                .map(|w| {
                    scope.spawn({
                        let db = &db;
                        let barrier = &barrier;
                        move || {
                            barrier.wait();
                            for n in 1..=WRITES {
                                let slot = ((old + n - 1) % pairs) as u8;
                                let v = db.unsigned(old + n).unwrap();
                                let mut tx = db.begin();
                                for k in 0..2 {
                                    tx.put(db.collection_id(1), &[w, k, slot], &v).unwrap();
                                }
                                tx.commit().unwrap();
                            }
                        }
                    })
                })
                .collect();
            barrier.wait();
            for writer in writers {
                writer.join().unwrap();
            }
            stop.store(true, Ordering::Release);
            for reader in readers {
                reader.join().unwrap();
            }
        });
        let concurrent_ns = writers_started.elapsed().as_nanos();
        rounds += 1;
        total_reads += reads.load(Ordering::Relaxed);
        assert!(reads.load(Ordering::Relaxed) > 0);
        verify_rows(&pinned, &db, old, pairs);
        drop(pinned);
        let snap = db.snapshot();
        let rev = snap.revision();
        let id = db.retain_snapshot(&snap).unwrap();
        drop(snap);
        retained.push_back((id, rounds * WRITES, rev));
        if retained.len() > 8 {
            let (id, value, _) = retained.pop_front().unwrap();
            let pinned = db.retained_snapshot(id).unwrap();
            db.release_retained(id).unwrap();
            verify_rows(&pinned, &db, value, pairs);
            drop(pinned);
        }
        let revision = db.snapshot().revision();
        verify(&db, rounds * WRITES, &retained, revision, pairs);
        let usage = db.memory_usage();
        drop(db);
        let before = std::fs::metadata(&path).unwrap().len();
        let compact_started = Instant::now();
        Database::compact_file(&path, limits()).unwrap();
        let compact_ns = compact_started.elapsed().as_nanos();
        let after = std::fs::metadata(&path).unwrap().len();
        assert!(after <= before);
        assert!(before < 32 * 1024 * 1024);
        let reopen_started = Instant::now();
        let db = Database::open_file(&path, limits()).unwrap();
        verify(&db, rounds * WRITES, &retained, revision, pairs);
        drop(db);
        let reopen_ns = reopen_started.elapsed().as_nanos();
        let backup_started = Instant::now();
        storage::backup_file(&path, &backup, limits()).unwrap();
        let backup_ns = backup_started.elapsed().as_nanos();
        let restore_started = Instant::now();
        storage::restore_file(&backup, &restore, limits()).unwrap();
        let restore_ns = restore_started.elapsed().as_nanos();
        for file in [&backup, &restore] {
            let db = Database::open_file(file, limits()).unwrap();
            verify(&db, rounds * WRITES, &retained, revision, pairs);
            drop(db);
        }
        std::fs::remove_file(&backup).unwrap();
        std::fs::remove_file(&restore).unwrap();
        let round_ns = round_started.elapsed().as_nanos();
        println!(
            "{{\"round\":{rounds},\"records\":{records},\"elapsed_ms\":{},\"revision\":{revision},\"reads\":{total_reads},\"retained\":{},\"live_bytes\":{},\"peak_bytes\":{},\"append_bytes\":{before},\"compacted_bytes\":{after},\"timing_ns\":{{\"round\":{round_ns},\"concurrent\":{concurrent_ns},\"compact\":{compact_ns},\"reopen\":{reopen_ns},\"backup\":{backup_ns},\"restore\":{restore_ns}}}}}",
            start.elapsed().as_millis(),
            retained.len(),
            usage.live_bytes,
            usage.peak_bytes
        );
    }
    assert!(rounds > 0);
    println!(
        "{{\"complete\":true,\"records\":{records},\"rounds\":{rounds},\"elapsed_ms\":{},\"reads\":{total_reads}}}",
        start.elapsed().as_millis()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_rows_detect_stale_or_torn_pairs_even_after_head_repair() {
        for torn in [false, true] {
            let db = Database::new().unwrap();
            let c = db.create_collection().unwrap();
            let mut seed = db.begin();
            for writer in 0..2 {
                for side in 0..2 {
                    for (slot, value) in [4, 2, 3].into_iter().enumerate() {
                        seed.put(c, &[writer, side, slot as u8], &db.unsigned(value).unwrap())
                            .unwrap();
                    }
                }
            }
            seed.commit().unwrap();
            verify_rows(&db.snapshot(), &db, 4, 3);
            let mut bad = db.begin();
            for side in 0..if torn { 1 } else { 2 } {
                bad.put(c, &[1, side, 0], &db.unsigned(1).unwrap()).unwrap();
            }
            bad.commit().unwrap();
            let rev = db.snapshot().revision();
            let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
            let mut repair = db.begin();
            for side in 0..2 {
                repair
                    .put(c, &[1, side, 0], &db.unsigned(4).unwrap())
                    .unwrap();
            }
            repair.commit().unwrap();
            verify_rows(&db.snapshot(), &db, 4, 3);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                verify(
                    &db,
                    4,
                    &VecDeque::from([(bookmark, 4, rev)]),
                    db.snapshot().revision(),
                    3,
                );
            }));
            let error = result.unwrap_err();
            let message = error.downcast_ref::<String>().unwrap();
            assert!(message.contains(if torn {
                "torn paired-key"
            } else {
                "writer 1, slot 0"
            }));
        }
    }

    #[test]
    fn rotating_oracle_matches_sequential_updates_across_wrap_and_release() {
        for pairs in [1, 3, 31, 32, 33, 255, 256] {
            let mut actual = vec![0; pairs];
            for writes in 0..=10 * WRITES {
                for (slot, value) in actual.iter().enumerate() {
                    assert_eq!(expected(writes, slot as u64, pairs as u64), *value);
                }
                actual[writes as usize % pairs] = writes + 1;
            }
        }
    }
}
