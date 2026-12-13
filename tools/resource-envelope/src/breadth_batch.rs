//! Fixed-rate application edits. Only the transaction boundaries vary.
use super::*;
use std::io::Write;

const CHUNK: u32 = WRITES / 4;
const READ_PERIOD_US: u64 = 500;
const READ_COUNT: u64 = ARRIVAL_WINDOW_US / READ_PERIOD_US;
const EDITS: u64 = ROUNDS * DEFAULT_CYCLES;

// Every fourth edit replaces the same quarter of this writer's keys.
fn bits(key: u32, completed: [u64; WRITERS]) -> u64 {
    let writer = (key / WRITES) as usize;
    if let Some(&last) = completed.get(writer) {
        let first = u64::from(key % WRITES / CHUNK) + 1;
        if last >= first {
            return encoded(writer, first + 4 * ((last - first) / 4));
        }
    }
    seed_bits(ROOTS, key)
}

fn inspect(view: &Snapshot<'_>, collection: CollectionId, batch: u64) -> [u64; WRITERS] {
    let completed = std::array::from_fn(|writer| {
        let base = writer as u32 * WRITES;
        (0..4)
            .map(|part| {
                let key = base + part * CHUNK;
                let value = read(view, collection, key);
                if value == seed_bits(ROOTS, key) {
                    0
                } else {
                    value & u64::from(u32::MAX)
                }
            })
            .max()
            .unwrap()
    });
    for (writer, &seq) in completed.iter().enumerate() {
        assert!(seq <= EDITS && seq.is_multiple_of(batch));
        for part in 0..4 {
            let key = writer as u32 * WRITES + part * CHUNK;
            for edge in [key, key + CHUNK - 1] {
                assert_eq!(read(view, collection, edge), bits(edge, completed));
            }
        }
    }
    assert_eq!(
        view.revision(),
        FINAL + completed.iter().sum::<u64>() / batch
    );
    completed
}

fn verify_all(db: &Database, batch: u64, cycle: u64) -> u64 {
    let view = db.snapshot();
    let collection = db.collection_id(1);
    let state = inspect(&view, collection, batch);
    assert_eq!(state, [cycle * ROUNDS; WRITERS]);
    let mut digest = OFFSET;
    verify_values(&view, collection, &mut digest, |key| bits(key, state));
    verify_retained(&retained_views(db), collection, &mut digest);
    digest
}

// Partition each edit's latency from its own due time, without counting
// the preceding transaction's service twice while this batch fills.
fn delays(due: u64, full: u64, previous: u64, began: u64, done: u64) -> [u64; 4] {
    let ready = full.max(previous);
    assert!(due <= full && ready <= began && began <= done);
    [full - due, ready - full, began - ready, done - began]
}

#[test]
fn latency_charges_fill_before_queue_and_service() {
    assert_eq!(delays(0, 30, 20, 31, 40), [30, 0, 1, 9]);
    assert_eq!(delays(10, 30, 35, 36, 40), [20, 5, 1, 4]);
    assert_eq!(delays(30, 30, 30, 30, 40), [0, 0, 0, 10]);
}

#[test]
fn rotating_updates_preserve_untouched_quarters() {
    for (seq, expected) in [
        (1, [1, 0, 0, 0]),
        (4, [1, 2, 3, 4]),
        (6, [5, 6, 3, 4]),
        (128, [125, 126, 127, 128]),
    ] {
        for (part, n) in expected.into_iter().enumerate() {
            let key = WRITES + part as u32 * CHUNK;
            let value = if n == 0 {
                seed_bits(ROOTS, key)
            } else {
                encoded(1, n)
            };
            assert_eq!(bits(key, [0, seq, 0]), value);
        }
    }
}

fn ns(epoch: Instant, at: Instant) -> u64 {
    (at - epoch).as_nanos().try_into().unwrap()
}

fn cycle(db: &Database, batch: u64, period_us: u64, index: u64) -> Samples<7> {
    let collection = db.collection_id(1);
    let start = &Start {
        barrier: Barrier::new(WRITERS + READERS),
        clock: OnceLock::new(),
    };
    thread::scope(|scope| {
        let writers: Vec<_> = (0..WRITERS)
            .map(|writer| {
                scope.spawn(move || {
                    let mut samples = Vec::with_capacity((ROUNDS / batch) as usize);
                    let epoch = start.wait();
                    for group in 0..ROUNDS / batch {
                        let first = group * batch;
                        let full = (first + batch - 1) * period_us;
                        let began = wait_for_arrival(epoch, Duration::from_micros(full));
                        let mut tx = db.begin();
                        for edit in first..first + batch {
                            let sequence = index * ROUNDS + edit + 1;
                            let value = db.unsigned(encoded(writer, sequence)).unwrap();
                            let base = writer as u32 * WRITES + (edit % 4) as u32 * CHUNK;
                            for key in base..base + CHUNK {
                                tx.put(collection, &key.to_be_bytes(), &value).unwrap();
                            }
                        }
                        let commit = Instant::now();
                        let revision = tx.commit().unwrap();
                        let done = Instant::now();
                        samples.push([
                            revision,
                            ns(epoch, began),
                            ns(epoch, commit),
                            ns(epoch, done),
                        ]);
                    }
                    samples
                })
            })
            .collect();
        let readers: Vec<_> = (0..READERS)
            .map(|_| {
                scope.spawn(move || {
                    let mut samples = Vec::with_capacity(READ_COUNT as usize);
                    let epoch = start.wait();
                    for i in 0..READ_COUNT {
                        let began =
                            wait_for_arrival(epoch, Duration::from_micros(i * READ_PERIOD_US));
                        let snapshot = db.snapshot();
                        let acquired = Instant::now();
                        let state = inspect(&snapshot, collection, batch);
                        if i.is_multiple_of(128) {
                            let mut digest = OFFSET;
                            verify_values(&snapshot, collection, &mut digest, |key| {
                                bits(key, state)
                            });
                        }
                        samples.push([
                            snapshot.revision(),
                            ns(began, acquired),
                            state[0],
                            state[1],
                            state[2],
                            ns(epoch, began),
                            ns(epoch, Instant::now()),
                        ]);
                    }
                    samples
                })
            })
            .collect();
        Samples {
            writers: writers.into_iter().map(|t| t.join().unwrap()).collect(),
            readers: readers.into_iter().map(|t| t.join().unwrap()).collect(),
        }
    })
}

// Replay revisions after the timed work. A read constrains the publication
// window at snapshot acquisition, even if checking the values takes longer.
fn verify_history(samples: &Samples<7>, batch: u64, index: u64, wall: u64) {
    let initial = FINAL + index * ROUNDS * WRITERS as u64 / batch;
    let mut writes = Vec::new();
    for (lane, log) in samples.writers.iter().enumerate() {
        assert_eq!(log.len() as u64, ROUNDS / batch);
        assert!(log.windows(2).all(|pair| pair[0][0] < pair[1][0]));
        for &[revision, _, commit, done] in log {
            writes.push((revision, lane, commit, done));
        }
    }
    writes.sort_unstable();
    let mut state = [index * ROUNDS; WRITERS];
    let mut states = vec![state];
    for (i, &(revision, lane, _, _)) in writes.iter().enumerate() {
        assert_eq!(revision, initial + i as u64 + 1);
        state[lane] += batch;
        states.push(state);
    }
    let mut windows = vec![(0, u64::MAX); states.len()];
    for log in &samples.readers {
        let mut previous = initial;
        let mut ready = 0;
        assert_eq!(log.len() as u64, READ_COUNT);
        for (i, &[revision, took, a, b, c, began, done]) in log.iter().enumerate() {
            assert!(revision >= previous);
            assert!(began >= ready.max(i as u64 * READ_PERIOD_US * 1000));
            assert!(began <= done && done <= wall && took <= done - began);
            let offset = (revision - initial) as usize;
            assert_eq!(states[offset], [a, b, c]);
            let (latest_start, earliest_end) = &mut windows[offset];
            *latest_start = (*latest_start).max(began);
            *earliest_end = (*earliest_end).min(began + took);
            previous = revision;
            ready = done;
        }
    }
    let mut published = 0;
    for (i, &(_, _, commit, done)) in writes.iter().enumerate() {
        published = published.max(windows[i].0).max(commit);
        assert!(published <= done && published <= windows[i + 1].1);
    }
}

fn quantiles(mut values: Vec<u64>) -> [u64; 3] {
    values.sort_unstable();
    [50, 95, 99].map(|q| values[(values.len() * q).div_ceil(100) - 1])
}

#[test]
#[ignore = "native application batching benchmark, needs a fresh output path"]
fn scheduled_batches() {
    let dir = std::path::PathBuf::from(std::env::var_os("WEEKEND_BATCH_OUTPUT").unwrap());
    let parse = |name| std::env::var(name).unwrap().parse::<u64>().unwrap();
    let batch = parse("WEEKEND_BATCH_SIZE");
    let period = parse("WEEKEND_EDIT_US");
    assert!(matches!(batch, 1 | 2 | 4) && matches!(period, 16000 | 40000));
    fs::create_dir(&dir).unwrap();
    let mut log = fs::File::create_new(dir.join("samples.jsonl")).unwrap();
    let path = dir.join("store.wdb");
    let db =
        Database::create_on(FileStore::create(&path).unwrap(), IDENTITY, limits(CORE)).unwrap();
    seed(&db);
    drop(db);
    Database::compact_file(&path, limits(256 * MIB)).unwrap();
    let mut response = vec![];
    let mut service = vec![];
    let mut queue = vec![];
    let mut fill = vec![];
    for index in 0..DEFAULT_CYCLES {
        let db = Database::open_file(&path, limits(CORE)).unwrap();
        verify_all(&db, batch, index);
        let base = db.storage_space().unwrap().physical_bytes;
        let start = Instant::now();
        let samples = cycle(&db, batch, period, index);
        let wall = ns(start, Instant::now());
        verify_history(&samples, batch, index, wall);
        let peak = db.memory_usage().peak_bytes;
        let digest = verify_all(&db, batch, index + 1);
        let written = db.storage_space().unwrap().physical_bytes;
        assert!(written > base && written <= MAX_IMAGE_BYTES as u64);
        drop(db);
        let start = Instant::now();
        let stats = Database::compact_file(&path, limits(256 * MIB)).unwrap();
        let compact = ns(start, Instant::now());
        assert_eq!(stats.before_bytes, written);
        let start = Instant::now();
        let reopened = Database::open_file(&path, limits(CORE)).unwrap();
        let reopen = ns(start, Instant::now());
        assert_eq!(verify_all(&reopened, batch, index + 1), digest);
        assert_eq!(
            reopened.storage_space().unwrap().physical_bytes,
            stats.after_bytes
        );
        drop(reopened);
        let info = storage::inspect_file(&path, limits(CORE)).unwrap();
        assert!(info.witnessed);
        assert_eq!(
            info.revision,
            FINAL + (index + 1) * ROUNDS * WRITERS as u64 / batch
        );
        for lane in &samples.writers {
            let mut previous = 0;
            for (group, &[_, began, commit, done]) in lane.iter().enumerate() {
                assert!(began <= commit && commit <= done && done <= wall);
                let first = group as u64 * batch;
                let full = (first + batch - 1) * period * 1000;
                service.push(done - began);
                for edit in first..first + batch {
                    let due = edit * period * 1000;
                    let times = delays(due, full, previous, began, done);
                    assert_eq!(times.iter().sum::<u64>(), done - due);
                    response.push(done - due);
                    fill.push(times[0]);
                    queue.push(times[1]);
                }
                previous = done;
            }
        }
        writeln!(log, r#"{{"cycle":{},"batch":{batch},"period_us":{period},"revision":{},"digest":{digest},"core_peak":{peak},"base":{base},"written":{written},"compacted":{},"workload_ns":{wall},"compact_ns":{compact},"reopen_ns":{reopen},"writers":{:?},"readers":{:?}}}"#,index+1,info.revision,stats.after_bytes,samples.writers,samples.readers).unwrap();
    }
    assert_eq!(response.len(), EDITS as usize * WRITERS);
    assert_eq!(service.len(), response.len() / batch as usize);
    writeln!(log, r#"{{"edits":{},"transactions":{},"response_ns":{:?},"queue_ns":{:?},"fill_ns":{:?},"service_ns":{:?}}}"#,response.len(),service.len(),quantiles(response),quantiles(queue),quantiles(fill),quantiles(service)).unwrap();
}
