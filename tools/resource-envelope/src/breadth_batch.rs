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

fn write_batch(
    db: &Database,
    writer: usize,
    first: u64,
    batch: u64,
    epoch: Instant,
    began: Instant,
) -> [u64; 4] {
    let collection = db.collection_id(1);
    let mut tx = db.begin();
    for edit in first..first + batch {
        let sequence = edit + 1;
        let value = db.unsigned(encoded(writer, sequence)).unwrap();
        let base = writer as u32 * WRITES + (edit % 4) as u32 * CHUNK;
        for key in base..base + CHUNK {
            tx.put(collection, &key.to_be_bytes(), &value).unwrap();
        }
    }
    let commit = Instant::now();
    let revision = tx.commit().unwrap();
    let done = Instant::now();
    [
        revision,
        ns(epoch, began),
        ns(epoch, commit),
        ns(epoch, done),
    ]
}

fn read_sample(db: &Database, batch: u64, i: u64, epoch: Instant, began: Instant) -> [u64; 7] {
    let snapshot = db.snapshot();
    let acquired = Instant::now();
    let collection = db.collection_id(1);
    let state = inspect(&snapshot, collection, batch);
    if i.is_multiple_of(128) {
        let mut digest = OFFSET;
        verify_values(&snapshot, collection, &mut digest, |key| bits(key, state));
    }
    [
        snapshot.revision(),
        ns(began, acquired),
        state[0],
        state[1],
        state[2],
        ns(epoch, began),
        ns(epoch, Instant::now()),
    ]
}

fn cycle(db: &Database, batch: u64, period_us: u64, index: u64) -> Samples<7> {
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
                        samples.push(write_batch(
                            db,
                            writer,
                            index * ROUNDS + first,
                            batch,
                            epoch,
                            began,
                        ));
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
                        samples.push(read_sample(db, batch, i, epoch, began));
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
fn verify_history(
    samples: &Samples<7>,
    batch: u64,
    index: u64,
    rounds: u64,
    reads: u64,
    wall: u64,
) {
    assert_eq!(samples.writers.len(), WRITERS);
    assert_eq!(samples.readers.len(), READERS);
    let initial = FINAL + index * ROUNDS * WRITERS as u64 / batch;
    let mut writes = Vec::new();
    for (lane, log) in samples.writers.iter().enumerate() {
        assert_eq!(log.len() as u64, rounds / batch);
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
        assert_eq!(log.len() as u64, reads);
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
    let mut timings = Timings::default();
    for index in 0..DEFAULT_CYCLES {
        let db = Database::open_file(&path, limits(CORE)).unwrap();
        verify_all(&db, batch, index);
        let base = db.storage_space().unwrap().physical_bytes;
        let start = Instant::now();
        let samples = cycle(&db, batch, period, index);
        let wall = ns(start, Instant::now());
        verify_history(&samples, batch, index, ROUNDS, READ_COUNT, wall);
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
        timings.record(&samples, batch, wall, |edit| edit * period);
        writeln!(log, r#"{{"cycle":{},"batch":{batch},"period_us":{period},"revision":{},"digest":{digest},"core_peak":{peak},"base":{base},"written":{written},"compacted":{},"workload_ns":{wall},"compact_ns":{compact},"reopen_ns":{reopen},"writers":{:?},"readers":{:?}}}"#,index+1,info.revision,stats.after_bytes,samples.writers,samples.readers).unwrap();
    }
    timings.write(&mut log, batch);
}

#[derive(Default)]
struct Timings {
    response: Vec<u64>,
    service: Vec<u64>,
    queue: Vec<u64>,
    fill: Vec<u64>,
}

impl Timings {
    fn record(&mut self, samples: &Samples<7>, batch: u64, wall: u64, due: impl Fn(u64) -> u64) {
        for lane in &samples.writers {
            let mut previous = 0;
            for (group, &[_, begin, commit, done]) in lane.iter().enumerate() {
                let first = group as u64 * batch;
                let full = due(first + batch - 1) * 1000;
                assert!(begin <= commit && commit < done && done <= wall);
                self.service.push(done - begin);
                for edit in first..first + batch {
                    let arrival = due(edit) * 1000;
                    let parts = delays(arrival, full, previous, begin, done);
                    assert_eq!(parts.iter().sum::<u64>(), done - arrival);
                    self.fill.push(parts[0]);
                    self.queue.push(parts[1]);
                    self.response.push(done - arrival);
                }
                previous = done;
            }
        }
    }

    fn write(self, log: &mut fs::File, batch: u64) {
        let Self {
            response,
            service,
            queue,
            fill,
        } = self;
        assert_eq!(response.len(), EDITS as usize * WRITERS);
        assert_eq!(service.len(), response.len() / batch as usize);
        writeln!(log,
            r#"{{"edits":{},"transactions":{},"response_ns":{:?},"queue_ns":{:?},"fill_ns":{:?},"service_ns":{:?}}}"#,
            response.len(), service.len(), quantiles(response), quantiles(queue),
            quantiles(fill), quantiles(service)
        ).unwrap();
    }
}

// Each four arrivals span two short and two long intervals, keeping
// the same mean rate. The ordinal never restarts after maintenance.
fn due_us(edit: u64, period: u64) -> u64 {
    (edit / 4) * 4 * period + [0, 1, 2, 5][edit as usize % 4] * (period / 2)
}

#[test]
fn arrivals_cross_maintenance_without_resetting_the_clock() {
    let due = |i| due_us(i, 40_000);
    assert_eq!(
        [0, 1, 2, 3, 4, 15, 16, 17].map(due),
        [
            0, 20_000, 40_000, 100_000, 160_000, 580_000, 640_000, 660_000
        ]
    );
    // Batch 9 was full during the pause. Charge the whole delay once.
    assert_eq!(
        delays(due(16), due(17), 615_000, 1_500_000, 1_510_000),
        [20_000, 0, 840_000, 10_000]
    );
}

#[test]
#[ignore = "continuous application arrivals through offline compaction"]
fn continuous_batches() {
    use std::sync::RwLock;
    let dir = std::path::PathBuf::from(std::env::var_os("WEEKEND_BATCH_OUTPUT").unwrap());
    let parse = |name| std::env::var(name).unwrap().parse::<u64>().unwrap();
    let batch = parse("WEEKEND_BATCH_SIZE");
    let period = parse("WEEKEND_EDIT_US");
    assert!(matches!(batch, 1 | 2 | 4) && matches!(period, 40_000 | 80_000));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("store.wdb");
    let db =
        Database::create_on(FileStore::create(&path).unwrap(), IDENTITY, limits(CORE)).unwrap();
    seed(&db);
    drop(db);
    Database::compact_file(&path, limits(256 * MIB)).unwrap();
    let db = Database::open_file(&path, limits(CORE)).unwrap();
    verify_all(&db, batch, 0);
    // The application must release all snapshots and close the database
    // for offline compaction. Readers keep their original due times.
    let slot = RwLock::new(Some(db));
    let reads = EDITS * period / READ_PERIOD_US;
    let start = Start {
        barrier: Barrier::new(READERS + 1),
        clock: OnceLock::new(),
    };
    let mut writers = vec![Vec::new(); WRITERS];
    let mut maintenance = Vec::new();
    let (epoch, readers) = thread::scope(|scope| {
        let readers: Vec<_> = (0..READERS)
            .map(|_| {
                scope.spawn(|| {
                    let mut log = Vec::with_capacity(reads as usize);
                    let epoch = start.wait();
                    for i in 0..reads {
                        let began =
                            wait_for_arrival(epoch, Duration::from_micros(i * READ_PERIOD_US));
                        let guard = slot.read().unwrap();
                        log.push(read_sample(guard.as_ref().unwrap(), batch, i, epoch, began));
                    }
                    log
                })
            })
            .collect();
        let epoch = start.wait();
        for wave in 0..DEFAULT_CYCLES {
            {
                let guard = slot.read().unwrap();
                let db = guard.as_ref().unwrap();
                thread::scope(|workers| {
                    for (writer, log) in writers.iter_mut().enumerate() {
                        workers.spawn(move || {
                            for group in 0..ROUNDS / batch {
                                let first = wave * ROUNDS + group * batch;
                                let due = due_us(first + batch - 1, period);
                                let began = wait_for_arrival(epoch, Duration::from_micros(due));
                                log.push(write_batch(db, writer, first, batch, epoch, began));
                            }
                        });
                    }
                });
            }
            let now = || ns(epoch, Instant::now());
            let requested = now();
            let mut guard = slot.write().unwrap();
            let exclusive = now();
            let db = guard.take().unwrap();
            let peak = db.memory_usage().peak_bytes as u64;
            let revision = db.snapshot().revision();
            assert_eq!(
                revision,
                FINAL + (wave + 1) * ROUNDS * WRITERS as u64 / batch
            );
            drop(db);
            let closed = now();
            let stats = Database::compact_file(&path, limits(256 * MIB)).unwrap();
            let compacted = now();
            let db = Database::open_file(&path, limits(CORE)).unwrap();
            assert_eq!(db.snapshot().revision(), revision);
            *guard = Some(db);
            let resumed = now();
            drop(guard);
            maintenance.push([
                requested,
                exclusive,
                closed,
                compacted,
                resumed,
                revision,
                stats.before_bytes,
                stats.after_bytes,
                peak,
            ]);
        }
        (
            epoch,
            readers
                .into_iter()
                .map(|reader| reader.join().unwrap())
                .collect(),
        )
    });
    let wall = ns(epoch, Instant::now());
    let samples = Samples { writers, readers };
    verify_history(&samples, batch, 0, EDITS, reads, wall);
    let db = slot.into_inner().unwrap().unwrap();
    let digest = verify_all(&db, batch, DEFAULT_CYCLES);
    drop(db);
    let info = storage::inspect_file(&path, limits(CORE)).unwrap();
    assert!(info.witnessed);
    assert_eq!(info.revision, FINAL + EDITS * WRITERS as u64 / batch);

    let mut timings = Timings::default();
    timings.record(&samples, batch, wall, |edit| due_us(edit, period));
    let mut log = fs::File::create_new(dir.join("samples.jsonl")).unwrap();
    writeln!(log,
        r#"{{"batch":{batch},"period_us":{period},"digest":{digest},"wall_ns":{wall},"maintenance":{maintenance:?},"writers":{:?},"readers":{:?}}}"#,
        samples.writers, samples.readers
    ).unwrap();
    timings.write(&mut log, batch);
}
