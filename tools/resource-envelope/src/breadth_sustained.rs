//! Repeated native publication with uniform full-width writes and fresh readers.
use super::{
    CORE, FINAL, MIB, OFFSET, ROOTS, WRITES, complete, limits, retained_views, seed, seed_bits,
    verify_retained, verify_values,
};
use std::{
    fs,
    path::Path,
    sync::{Barrier, OnceLock},
    thread,
    time::{Duration, Instant},
};
use weekend_db::{
    CollectionId, Database, Snapshot,
    storage::{self, FileStore, MAX_IMAGE_BYTES},
};

const WRITERS: usize = 3;
const READERS: usize = 4;
const ROUNDS: u64 = 16;
const DEFAULT_CYCLES: u64 = 8;
const MAX_CYCLES: u64 = 32;
const SAMPLES: usize = 4096;
const ARRIVAL_WINDOW_US: u64 = 768_000;
const PACED_DELAY: Duration = Duration::from_micros(500);
const IDENTITY: [u8; 16] = *b"breadth-load-001";
const TAG: u64 = 0x5355_0000_0000_0000;

fn encoded(writer: usize, sequence: u64) -> u64 {
    TAG | ((writer as u64) << 32) | sequence
}

fn expected(key: u32, sequences: [u64; WRITERS]) -> u64 {
    let writer = (key / WRITES) as usize;
    match sequences.get(writer) {
        Some(&seq) if seq > 0 => encoded(writer, seq),
        _ => seed_bits(ROOTS, key),
    }
}

fn snapshot_sample(
    db: &Database,
    collection: CollectionId,
    start: Instant,
    scan: impl FnOnce(u64) -> bool,
) -> [u64; 5] {
    let snapshot = db.snapshot();
    let acquired = u64::try_from(start.elapsed().as_nanos()).unwrap();
    let revision = snapshot.revision();
    let mut sequences = [0; WRITERS];
    for (writer, sequence) in sequences.iter_mut().enumerate() {
        let key = writer as u32 * WRITES;
        let bits = read(&snapshot, collection, key);
        if bits != seed_bits(ROOTS, key) {
            let seq = bits & u64::from(u32::MAX);
            assert!((1..=ROUNDS * MAX_CYCLES).contains(&seq));
            assert_eq!(bits, encoded(writer, seq));
            *sequence = seq;
        }
        let last_key = key + WRITES - 1;
        let last_bits = if *sequence == 0 {
            seed_bits(ROOTS, last_key)
        } else {
            encoded(writer, *sequence)
        };
        assert_eq!(read(&snapshot, collection, last_key), last_bits);
    }
    assert_eq!(revision, FINAL + sequences.iter().sum::<u64>());
    if scan(revision) {
        let mut digest = OFFSET;
        verify_values(&snapshot, collection, &mut digest, |key| {
            expected(key, sequences)
        });
    }
    [revision, acquired, sequences[0], sequences[1], sequences[2]]
}

fn read(view: &Snapshot<'_>, collection: CollectionId, key: u32) -> u64 {
    view.get(collection, &key.to_be_bytes())
        .unwrap()
        .unwrap()
        .as_u64()
        .unwrap()
}

fn verify(db: &Database, sequence: u64) -> u64 {
    let current = db.snapshot();
    let revision = FINAL + WRITERS as u64 * sequence;
    assert_eq!(current.revision(), revision);
    assert_eq!(
        current.data_revision(),
        if sequence == 0 { FINAL - 1 } else { revision }
    );
    let collection = db.collection_id(1);
    let mut digest = OFFSET;
    verify_values(&current, collection, &mut digest, |key| {
        expected(key, [sequence; WRITERS])
    });
    verify_retained(&retained_views(db), collection, &mut digest);
    digest
}

struct Start {
    barrier: Barrier,
    clock: OnceLock<Instant>,
}

impl Start {
    fn wait(&self) -> Instant {
        if self.barrier.wait().is_leader() {
            self.clock.set(Instant::now()).unwrap();
        }
        *self.clock.wait()
    }
}

struct Samples<const N: usize> {
    writers: Vec<Vec<[u64; 4]>>,
    readers: Vec<Vec<[u64; N]>>,
}

fn run_cycle<const N: usize>(
    db: &Database,
    cycle: u64,
    writer_period_us: Option<u64>,
    reader: impl Fn(&Database, CollectionId, &Start, u64, u64) -> Vec<[u64; N]> + Sync,
) -> Samples<N> {
    let first = 1 + (cycle - 1) * ROUNDS;
    let last = cycle * ROUNDS;
    let start_revision = FINAL + WRITERS as u64 * (first - 1);
    let end_revision = FINAL + WRITERS as u64 * last;
    let collection = db.collection_id(1);
    let start = Start {
        barrier: Barrier::new(WRITERS + READERS),
        clock: OnceLock::new(),
    };
    thread::scope(|scope| {
        let writers: Vec<_> = (0..WRITERS)
            .map(|writer| {
                let start = &start;
                scope.spawn(move || {
                    let schedule =
                        writer_period_us.map(|us| (start.wait(), Duration::from_micros(us)));
                    let base = writer as u32 * WRITES;
                    let mut samples = Vec::new();
                    for seq in first..=last {
                        let began = schedule.map_or(0, |(epoch, period)| {
                            wait_for_arrival(epoch, period * (seq - first) as u32)
                                .duration_since(epoch)
                                .as_nanos()
                                .try_into()
                                .unwrap()
                        });
                        let mut draft = db.begin();
                        let value = db.unsigned(encoded(writer, seq)).unwrap();
                        for key in base..base + WRITES {
                            draft.put(collection, &key.to_be_bytes(), &value).unwrap();
                        }
                        if schedule.is_none() && seq == first {
                            start.wait();
                        }
                        let commit_start = Instant::now();
                        let revision = draft.commit().unwrap();
                        let completed = Instant::now();
                        let origin = schedule.map_or(commit_start, |(epoch, _)| epoch);
                        samples.push([
                            revision,
                            began,
                            commit_start
                                .duration_since(origin)
                                .as_nanos()
                                .try_into()
                                .unwrap(),
                            completed
                                .duration_since(origin)
                                .as_nanos()
                                .try_into()
                                .unwrap(),
                        ]);
                    }
                    samples
                })
            })
            .collect();
        let readers: Vec<_> = (0..READERS)
            .map(|_| {
                let start = &start;
                let reader = &reader;
                scope.spawn(move || reader(db, collection, start, start_revision, end_revision))
            })
            .collect();
        Samples {
            writers: writers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect(),
            readers: readers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect(),
        }
    })
}

fn completion_paced(
    db: &Database,
    collection: CollectionId,
    start: &Start,
    first: u64,
    last: u64,
) -> Vec<[u64; 5]> {
    let initial = snapshot_sample(db, collection, Instant::now(), |_| true);
    assert_eq!(initial[0], first);
    let mut samples = vec![initial];
    start.wait();
    while samples.last().unwrap()[0] < last {
        assert!(samples.len() < SAMPLES, "fresh snapshot sample limit");
        let previous = samples.last().unwrap()[0];
        let sample = snapshot_sample(db, collection, Instant::now(), |revision| {
            revision != previous
        });
        assert!(sample[0] >= previous);
        samples.push(sample);
        if sample[0] < last {
            thread::sleep(PACED_DELAY);
        }
    }
    assert_eq!(samples.last().unwrap()[0], last);
    samples
}

fn fixed_arrivals(
    db: &Database,
    collection: CollectionId,
    start: &Start,
    period_us: u64,
) -> Vec<[u64; 7]> {
    let epoch = start.wait();
    let period = Duration::from_micros(period_us);
    let arrivals = (ARRIVAL_WINDOW_US / period_us) as u32;
    (0..arrivals)
        .map(|index| {
            // Requests are scheduled by their ordinal. An overdue request
            // keeps its original deadline and is serviced in lane order.
            // One timestamp anchors dispatch and snapshot acquisition. Later
            // value checks count toward service but cannot change the snapshot.
            let start = wait_for_arrival(epoch, period * index);
            let [rev, acquire, a, b, c] =
                snapshot_sample(db, collection, start, |_| index.is_multiple_of(128));
            let began = u64::try_from(start.duration_since(epoch).as_nanos()).unwrap();
            let done = u64::try_from(epoch.elapsed().as_nanos()).unwrap();
            [rev, acquire, a, b, c, began, done]
        })
        .collect()
}

fn wait_for_arrival(epoch: Instant, due: Duration) -> Instant {
    loop {
        let now = Instant::now();
        let elapsed = now.duration_since(epoch);
        if elapsed >= due {
            return now;
        }
        thread::sleep(due - elapsed);
    }
}

pub(crate) fn run(
    dir: &Path,
    period_us: Option<u64>,
    writer_period_us: Option<u64>,
    cycles: Option<u64>,
) {
    if let Some(period_us) = period_us {
        assert!(
            (250..=1_000).contains(&period_us) && ARRIVAL_WINDOW_US.is_multiple_of(period_us),
            "arrival period must divide 768000 us and be between 250 and 1000 us"
        );
        assert!(writer_period_us.is_none_or(|us| (1_000..=48_000).contains(&us)));
        if let Some(count) = cycles {
            assert!(writer_period_us.is_some() && (DEFAULT_CYCLES..=MAX_CYCLES).contains(&count));
            assert!(count * (ARRIVAL_WINDOW_US / period_us) <= 24_576);
        }
        run_profile(
            dir,
            "breadth-arrivals",
            Some(period_us),
            writer_period_us,
            cycles,
            |db, collection, start, _, _| fixed_arrivals(db, collection, start, period_us),
        );
    } else {
        assert!(writer_period_us.is_none() && cycles.is_none());
        run_profile(dir, "breadth-sustained", None, None, None, completion_paced);
    }
}

fn run_profile<const N: usize>(
    dir: &Path,
    profile: &str,
    period_us: Option<u64>,
    writer_period_us: Option<u64>,
    cycles: Option<u64>,
    reader: impl Fn(&Database, CollectionId, &Start, u64, u64) -> Vec<[u64; N]> + Sync,
) {
    fs::create_dir(dir).unwrap();
    let seed_path = dir.join("seed.wdb");
    let active = dir.join("sustained.wdb");
    let db = Database::create_on(
        FileStore::create(&seed_path).unwrap(),
        IDENTITY,
        limits(CORE),
    )
    .unwrap();
    seed(&db);
    drop(db);
    Database::compact_file(&seed_path, limits(256 * MIB)).unwrap();
    fs::copy(&seed_path, &active).unwrap();
    let initial = Database::open_file(&active, limits(CORE)).unwrap();
    let digest = verify(&initial, 0);
    let space = initial.storage_space().unwrap();
    let size = space.physical_bytes;
    print!(
        "{{\"phase\":\"sustained_seed\",\"revision\":{FINAL},\"digest\":{digest},\"file_bytes\":{size}"
    );
    if let Some(period_us) = period_us {
        let arrivals = ARRIVAL_WINDOW_US / period_us;
        print!(
            ",\"arrival_period_us\":{period_us},\"arrivals_per_lane\":{arrivals},\"acquisition_origin\":\"request_start\""
        );
    }
    if let Some(writer_period_us) = writer_period_us {
        print!(",\"writer_period_us\":{writer_period_us},\"writes_per_lane\":{ROUNDS}");
    }
    if let Some(count) = cycles {
        print!(",\"cycles\":{count}");
    }
    println!("}}");
    drop(initial);
    for cycle in 1..=cycles.unwrap_or(DEFAULT_CYCLES) {
        let db = Database::open_file(&active, limits(CORE)).unwrap();
        let start = Instant::now();
        let samples = run_cycle(&db, cycle, writer_period_us, &reader);
        let workload_ns = start.elapsed().as_nanos();
        let digest = verify(&db, cycle * ROUNDS);
        let peak = db.memory_usage().peak_bytes;
        let before = db.storage_space().unwrap();
        assert!(before.physical_bytes <= MAX_IMAGE_BYTES as u64);
        drop(db);
        let start = Instant::now();
        let stats = Database::compact_file(&active, limits(256 * MIB)).unwrap();
        let maintenance_ns = start.elapsed().as_nanos();
        assert_eq!(stats.before_bytes, before.physical_bytes);
        let start = Instant::now();
        let reopened = Database::open_file(&active, limits(CORE)).unwrap();
        let reopen_ns = start.elapsed().as_nanos();
        assert_eq!(verify(&reopened, cycle * ROUNDS), digest);
        assert_eq!(
            stats.after_bytes,
            reopened.storage_space().unwrap().physical_bytes
        );
        assert_eq!(reopened.storage_identity(), Ok(IDENTITY));
        drop(reopened);
        let info = storage::inspect_file(&active, limits(CORE)).unwrap();
        assert!(info.witnessed);
        assert_eq!(info.revision, before.revision);
        let writers = if writer_period_us.is_some() {
            format!("{:?}", samples.writers)
        } else {
            let lanes: Vec<Vec<[u64; 2]>> = samples
                .writers
                .into_iter()
                .map(|lane| {
                    lane.into_iter()
                        .map(|[rev, _, _, done]| [rev, done])
                        .collect()
                })
                .collect();
            format!("{lanes:?}")
        };
        println!(
            "{{\"phase\":\"sustained_cycle\",\"cycle\":{cycle},\"revision\":{},\"digest\":{digest},\"file_bytes\":{},\"compact_bytes\":{},\"core_peak_bytes\":{peak},\"workload_ns\":{workload_ns},\"maintenance_ns\":{maintenance_ns},\"reopen_ns\":{reopen_ns},\"writers\":{writers},\"readers\":{:?}}}",
            before.revision, stats.before_bytes, stats.after_bytes, samples.readers
        );
    }
    complete(profile);
}

#[cfg(test)]
#[path = "breadth_batch.rs"]
mod batch;

#[cfg(test)]
#[test]
fn both_participants_share_an_epoch_and_arrivals_respect_it() {
    let start = Start {
        barrier: Barrier::new(2),
        clock: OnceLock::new(),
    };
    thread::scope(|scope| {
        let worker = scope.spawn(|| start.wait());
        let epoch = start.wait();
        assert_eq!(worker.join().unwrap(), epoch);
        assert!(wait_for_arrival(epoch, Duration::ZERO) >= epoch);
        let delay = Duration::from_millis(2);
        let now = Instant::now();
        assert!(wait_for_arrival(now, delay) >= now + delay);
    });
}
