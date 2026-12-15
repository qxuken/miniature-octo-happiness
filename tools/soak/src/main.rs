use std::{
    collections::VecDeque,
    path::Path,
    sync::{
        Barrier,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use weekend_db::{Database, Limits, Snapshot, Value, storage};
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

fn payload(writer: u8, slot: u8, count: u64) -> [u8; 128] {
    let mut data = [0; 128];
    for (i, chunk) in data.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        chunk.copy_from_slice(&count.wrapping_add(i as u64).to_le_bytes());
    }
    data[126..].copy_from_slice(&[writer, slot]);
    data
}

fn record(db: &Database, writer: u8, slot: u8, count: u64, nested: bool) -> Value {
    if !nested {
        return db.unsigned(count).unwrap();
    }
    let leaf = db.bytes(&payload(writer, slot, count)).unwrap();
    db.map()
        .unwrap()
        .map_set(b"a", &leaf)
        .unwrap()
        .map_set(b"b", &leaf)
        .unwrap()
}

fn read_record(value: &Value, writer: u8, slot: u8, nested: bool) -> u64 {
    if !nested {
        return value.as_u64().unwrap();
    }
    assert_eq!(value.len().unwrap(), 2);
    let read = |key: &[u8]| {
        let leaf = value.map_get(key).unwrap().unwrap();
        let data = leaf.as_bytes().unwrap();
        let count = u64::from_le_bytes(data[..8].try_into().unwrap());
        assert_eq!(data, payload(writer, slot, count), "bad nested payload");
        count
    };
    let count = read(b"a");
    assert_eq!(count, read(b"b"), "nested counters disagree");
    count
}

fn pair(s: &Snapshot<'_>, db: &Database, writer: u8, slot: u64, nested: bool) -> u64 {
    let c = db.collection_id(1);
    let read = |side| {
        let v = s.get(c, &[writer, side, slot as u8]).unwrap().unwrap();
        read_record(&v, writer, slot as u8, nested)
    };
    let (a, b) = (read(0), read(1));
    assert_eq!(a, b, "torn paired-key transaction");
    a
}
fn verify_rows(s: &Snapshot<'_>, db: &Database, writes: u64, pairs: u64, nested: bool) {
    assert_eq!(s.scan(db.collection_id(1)).unwrap().len() as u64, 4 * pairs);
    for w in 0..2 {
        for slot in 0..pairs {
            assert_eq!(
                pair(s, db, w, slot, nested),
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
    nested: bool,
) {
    let s = db.snapshot();
    assert_eq!(s.revision(), revision);
    verify_rows(&s, db, writes, pairs, nested);
    assert_eq!(
        db.retained_ids().unwrap(),
        retained.iter().map(|r| r.0).collect::<Vec<_>>()
    );
    for &(id, value, rev) in retained {
        let old = db.retained_snapshot(id).unwrap();
        assert_eq!(old.revision(), rev);
        verify_rows(&old, db, value, pairs, nested);
    }
    let m = db.memory_usage();
    assert!(m.live_bytes <= m.peak_bytes && m.peak_bytes <= CAP);
}
// At the first eviction the full nested history opens with less than the
// normal budget, but the replacement graph cannot be built under it.
fn check_refusal(path: &Path, writes: u64, retained: &VecDeque<(u64, u64, u64)>, revision: u64) {
    use std::{fs::File, io::Read};
    let constrained = Limits {
        max_live_bytes: 4224 * 1024,
        ..limits()
    };
    let db = Database::open_file(path, constrained).unwrap();
    verify(&db, writes, retained, revision, 256, true);
    drop(db);
    let original = path.with_extension("before");
    let mut source = File::open(path).unwrap();
    let mut copy = File::create_new(&original).unwrap();
    let mut remaining = std::io::copy(&mut source, &mut copy).unwrap();
    drop((source, copy));
    assert!(matches!(
        Database::compact_file(path, constrained),
        Err(weekend_db::Error::Limit)
    ));
    let mut before = File::open(&original).unwrap();
    let mut after = File::open(path).unwrap();
    assert_eq!(after.metadata().unwrap().len(), remaining);
    let mut a = [0; 16384];
    let mut b = [0; 16384];
    while remaining > 0 {
        let n = remaining.min(a.len() as u64) as usize;
        before.read_exact(&mut a[..n]).unwrap();
        after.read_exact(&mut b[..n]).unwrap();
        assert!(a[..n] == b[..n], "failed compaction changed original bytes");
        remaining -= n as u64;
    }
    drop((before, after));
    let db = Database::open_file(path, constrained).unwrap();
    verify(&db, writes, retained, revision, 256, true);
    std::fs::remove_file(original).unwrap();
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        (4..=5).contains(&args.len()) || (args.len() == 6 && args[5] == "--nested"),
        "usage: soak NEW_DIRECTORY SECONDS MAX_ROUNDS [PAIRS_PER_WRITER [--nested]]"
    );
    let pairs = args.get(4).map_or(1, |s| s.parse::<u64>().unwrap());
    assert!((1..=256).contains(&pairs));
    let nested = args.len() == 6;
    let shape = if nested { r#","nested_bytes":128"# } else { "" };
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
        for slot in 0..pairs {
            let v = record(&db, w, slot as u8, 0, nested);
            for k in 0..2 {
                tx.put(c, &[w, k, slot as u8], &v).unwrap();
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
                                let value = pair(&s, &db, w, slot, nested);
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
                                let v = record(db, w, slot, old + n, nested);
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
            let result = writers.into_iter().try_for_each(|writer| writer.join());
            stop.store(true, Ordering::Release);
            if let Err(panic) = result {
                std::panic::resume_unwind(panic)
            }
            for reader in readers {
                reader.join().unwrap();
            }
        });
        let concurrent_ns = writers_started.elapsed().as_nanos();
        rounds += 1;
        total_reads += reads.load(Ordering::Relaxed);
        assert!(reads.load(Ordering::Relaxed) > 0);
        verify_rows(&pinned, &db, old, pairs, nested);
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
            verify_rows(&pinned, &db, value, pairs, nested);
            drop(pinned);
        }
        let revision = db.snapshot().revision();
        verify(&db, rounds * WRITES, &retained, revision, pairs, nested);
        let usage = db.memory_usage();
        drop(db);
        let before = std::fs::metadata(&path).unwrap().len();
        let refusal = if nested && pairs == 256 && rounds == 9 {
            check_refusal(&path, rounds * WRITES, &retained, revision);
            r#","refused_compaction_bytes":4325376"#
        } else {
            ""
        };
        let compact_started = Instant::now();
        Database::compact_file(&path, limits()).unwrap();
        let compact_ns = compact_started.elapsed().as_nanos();
        let after = std::fs::metadata(&path).unwrap().len();
        assert!(after <= before);
        assert!(before < 32 * 1024 * 1024);
        let reopen_started = Instant::now();
        let db = Database::open_file(&path, limits()).unwrap();
        verify(&db, rounds * WRITES, &retained, revision, pairs, nested);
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
            verify(&db, rounds * WRITES, &retained, revision, pairs, nested);
            drop(db);
        }
        std::fs::remove_file(&backup).unwrap();
        std::fs::remove_file(&restore).unwrap();
        let round_ns = round_started.elapsed().as_nanos();
        println!(
            "{{\"round\":{rounds},\"records\":{records}{shape}{refusal},\"elapsed_ms\":{},\"revision\":{revision},\"reads\":{total_reads},\"retained\":{},\"live_bytes\":{},\"peak_bytes\":{},\"append_bytes\":{before},\"compacted_bytes\":{after},\"timing_ns\":{{\"round\":{round_ns},\"concurrent\":{concurrent_ns},\"compact\":{compact_ns},\"reopen\":{reopen_ns},\"backup\":{backup_ns},\"restore\":{restore_ns}}}}}",
            start.elapsed().as_millis(),
            retained.len(),
            usage.live_bytes,
            usage.peak_bytes
        );
    }
    assert!(rounds > 0);
    println!(
        "{{\"complete\":true,\"records\":{records}{shape},\"rounds\":{rounds},\"elapsed_ms\":{},\"reads\":{total_reads}}}",
        start.elapsed().as_millis()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_checks_both_paths_and_key_identity() {
        let db = Database::new().unwrap();
        let good = record(&db, 1, 255, 42, true);
        assert_eq!(read_record(&good, 1, 255, true), 42);
        for (writer, slot, count) in [(0, 255, 42), (1, 0, 42), (1, 255, 43)] {
            let other = record(&db, writer, slot, count, true);
            let leaf = other.map_get(b"a").unwrap().unwrap();
            for key in [b"a", b"b"] {
                let bad = good.map_set(key, &leaf).unwrap();
                assert!(
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read_record(
                        &bad, 1, 255, true
                    )))
                    .is_err()
                );
            }
        }
    }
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
            verify_rows(&db.snapshot(), &db, 4, 3, false);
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
            verify_rows(&db.snapshot(), &db, 4, 3, false);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                verify(
                    &db,
                    4,
                    &VecDeque::from([(bookmark, 4, rev)]),
                    db.snapshot().revision(),
                    3,
                    false,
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
