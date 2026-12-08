#[path = "support/allocator.rs"]
pub mod allocator;
use weekend_db as allocator_engine;

use allocator::TestAllocator;
use std::{collections::BTreeMap, sync::Arc};
use support::Model;

mod support;
use weekend_db::{Database, DatabaseOptions, Error, Limits, TransactionState};

fn selected_database() -> (Arc<TestAllocator>, Database) {
    let allocator = Arc::new(TestAllocator::default());
    let options = DatabaseOptions::default().with_allocator(allocator.handle());
    (allocator, Database::with_options(options).unwrap())
}

#[test]
fn allocation_limits_reject_each_independent_invalid_configuration() {
    let valid = Limits {
        max_live_bytes: usize::MAX,
        max_depth: 64,
        max_entries: 1_000_000,
        max_collection_keys: 1_000_000,
        max_writes: 1_000_000,
        max_observations: 1_000_000,
        max_bytes: isize::MAX as usize,
        max_value_bytes: isize::MAX as usize,
        max_transaction_bytes: isize::MAX as usize,
    };
    assert!(Database::with_limits(valid).is_ok());
    for invalid in [
        Limits {
            max_depth: 0,
            ..valid
        },
        Limits {
            max_depth: 65,
            ..valid
        },
        Limits {
            max_entries: 1_000_001,
            ..valid
        },
        Limits {
            max_writes: 1_000_001,
            ..valid
        },
        Limits {
            max_observations: 1_000_001,
            ..valid
        },
        Limits {
            max_bytes: isize::MAX as usize + 1,
            ..valid
        },
        Limits {
            max_value_bytes: isize::MAX as usize + 1,
            ..valid
        },
        Limits {
            max_transaction_bytes: isize::MAX as usize + 1,
            ..valid
        },
    ] {
        assert!(
            matches!(Database::with_limits(invalid), Err(Error::Invalid)),
            "{invalid:?}"
        );
    }
    // Zero collection/key budgets are legal configuration values. They need
    // not permit every application operation.
    assert!(
        Database::with_limits(Limits {
            max_live_bytes: usize::MAX,
            max_depth: 1,
            max_entries: 0,
            max_collection_keys: 0,
            max_writes: 0,
            max_observations: 0,
            max_bytes: 0,
            max_value_bytes: 0,
            max_transaction_bytes: 0,
        })
        .is_ok()
    );
}

#[test]
fn every_nested_edit_allocation_can_fail_without_changing_inputs() {
    let (allocator, db) = selected_database();
    let item = db.bytes(b"original").unwrap();
    let number = db.integer(2).unwrap();
    let flag = db.boolean(false).unwrap();
    let list = db
        .list()
        .unwrap()
        .list_push(&item)
        .unwrap()
        .list_push(&number)
        .unwrap()
        .list_push(&flag)
        .unwrap();
    let map = db
        .map()
        .unwrap()
        .map_set(b"old", &list)
        .unwrap()
        .map_set(b"keep", &number)
        .unwrap()
        .map_set(b"flag", &flag)
        .unwrap();

    let list_items = [
        Model::Bytes(b"original".to_vec()),
        Model::Int(2),
        Model::Bool(false),
    ];
    let map_rows = BTreeMap::from([
        (b"old".to_vec(), Model::List(list_items.to_vec())),
        (b"keep".to_vec(), Model::Int(2)),
        (b"flag".to_vec(), Model::Bool(false)),
    ]);
    let original_list = Model::List(list_items.to_vec());
    let original_map = Model::Map(map_rows.clone());

    let baseline = (db.memory_usage().live_bytes, allocator.live_bytes());
    for operation in 0..7 {
        let mut expected_map = map_rows.clone();
        let mut expected_list = list_items.to_vec();
        let expected = match operation {
            0 => {
                expected_map.insert(b"new".to_vec(), list_items[0].clone());
                Model::Map(expected_map)
            }
            1 => {
                expected_map.remove(b"old".as_slice());
                Model::Map(expected_map)
            }
            2 => {
                expected_list[1] = original_map.clone();
                Model::List(expected_list)
            }
            3 => {
                expected_list.push(original_map.clone());
                Model::List(expected_list)
            }
            4 => {
                expected_list.insert(0, original_map.clone());
                Model::List(expected_list)
            }
            5 => {
                expected_list.remove(0);
                Model::List(expected_list)
            }
            _ => Model::Bytes(b"copied".to_vec()),
        };

        let mut completed = false;
        for allowance in 0..160 {
            let result = allocator.with_refusal(allowance, || match operation {
                0 => map.map_set(b"new", &item),
                1 => map.map_remove(b"old"),
                2 => list.list_set(1, &map),
                3 => list.list_push(&map),
                4 => list.list_insert(0, &map),
                5 => list.list_remove(0),
                _ => db.bytes(b"copied"),
            });
            match result {
                Ok(edited) => {
                    assert!(allowance > 0, "operation={operation}");
                    assert_eq!(Model::read(&edited), expected, "operation={operation}");
                    completed = true;
                }
                Err(e) => assert_eq!(e, Error::OutOfMemory),
            }
            assert_eq!(Model::read(&map), original_map);
            assert_eq!(Model::read(&list), original_list);
            assert_eq!(
                (db.memory_usage().live_bytes, allocator.live_bytes()),
                baseline
            );
            if completed {
                break;
            }
        }
        assert!(completed, "operation={operation}");
    }
}

#[test]
fn every_candidate_allocation_failure_leaves_all_records_and_history_unchanged() {
    let mut success = false;
    for budget in 0..256 {
        let (allocator, db) = selected_database();
        let a = db.create_collection().unwrap();
        let b = db.create_collection().unwrap();
        let mut seed = db.begin();
        seed.put(a, b"x", &db.integer(0).unwrap()).unwrap();
        seed.put(b, b"y", &db.integer(0).unwrap()).unwrap();
        seed.commit().unwrap();
        drop(seed);
        let old = db.snapshot();
        let rev = old.revision();
        let live = db.memory_usage().live_bytes;
        let allocated = allocator.live_bytes();
        let mut tx = db.begin();
        tx.put(a, b"x", &db.integer(1).unwrap()).unwrap();
        tx.put(b, b"y", &db.integer(2).unwrap()).unwrap();
        tx.delete(a, b"absent").unwrap();
        let result = allocator.with_refusal(budget, || tx.commit());
        assert_eq!(old.get(a, b"x").unwrap().unwrap().as_i64(), Ok(0));
        match result {
            Ok(_) => {
                assert!(budget > 0);
                assert_eq!(db.snapshot().get(a, b"x").unwrap().unwrap().as_i64(), Ok(1));
                assert_eq!(db.snapshot().get(b, b"y").unwrap().unwrap().as_i64(), Ok(2));
                success = true;
                break;
            }
            Err(e) => {
                assert_eq!(e, Error::OutOfMemory, "budget={budget}");
                assert_eq!(tx.state(), TransactionState::Failed);
                assert_eq!(db.snapshot().revision(), rev);
                assert_eq!(db.snapshot().get(a, b"x").unwrap().unwrap().as_i64(), Ok(0));
                assert_eq!(db.snapshot().get(b, b"y").unwrap().unwrap().as_i64(), Ok(0));
                assert_eq!(tx.commit(), Err(Error::Closed));
                drop(tx);
                assert_eq!(db.memory_usage().live_bytes, live);
                assert_eq!(allocator.live_bytes(), allocated);
            }
        }
    }
    assert!(success);
}

#[test]
fn observation_overlay_and_owned_scan_failures_never_publish() {
    for operation in 0..5 {
        let mut success = false;
        for budget in 0..160 {
            let (allocator, db) = selected_database();
            let c = db.create_collection().unwrap();
            let item = db.integer(7).unwrap();
            let mut seed = db.begin();
            seed.put(c, b"x", &item).unwrap();
            seed.commit().unwrap();
            let rev = db.snapshot().revision();
            let mut tx = db.begin();
            let baseline = (db.memory_usage().live_bytes, allocator.live_bytes());
            let result = allocator.with_refusal(budget, || match operation {
                0 => tx.get(c, b"x").map(|_| ()),
                1 => tx.put(c, b"new", &item),
                2 => tx.scan_iter(c).map(drop),
                3 => tx.delete(c, b"x"),
                _ => db.snapshot().scan_iter(c).map(drop),
            });
            if operation == 4 {
                assert_eq!(
                    baseline,
                    (db.memory_usage().live_bytes, allocator.live_bytes())
                );
            }
            assert_eq!(db.snapshot().revision(), rev);
            assert_eq!(db.snapshot().get(c, b"x").unwrap(), Some(item));
            match result {
                Ok(()) => {
                    success = true;
                    break;
                }
                Err(e) => assert_eq!(e, Error::OutOfMemory),
            }
        }
        assert!(success, "operation={operation}");
    }
}

#[test]
fn failed_collection_publication_is_atomic_and_ids_are_not_reused() {
    let mut failures = 0;
    let mut successes = 0;
    for budget in 0..12 {
        let (allocator, db) = selected_database();
        let c = db.create_collection().unwrap();
        let old = db.snapshot();
        let live = db.memory_usage().live_bytes;
        let result = allocator.with_refusal(budget, || db.drop_collection(c));
        if result.is_err() {
            failures += 1;
            assert_eq!(result, Err(Error::OutOfMemory));
            assert_eq!(db.snapshot().revision(), old.revision());
            assert_eq!(db.snapshot().count(c), Ok(0));
            assert_eq!(db.memory_usage().live_bytes, live);
        } else {
            successes += 1;
            assert_eq!(db.snapshot().count(c), Err(Error::NotFound));
        }
        let next = db.create_collection().unwrap();
        assert!(next.as_u64() > c.as_u64());
        assert_eq!(old.count(c), Ok(0));
    }
    assert!(failures > 0 && successes > 0);
}

#[test]
fn blob_replacement_survives_every_selected_allocator_refusal() {
    use weekend_db::storage::{Crash, FileCapacity, SimulatedDisk};
    for (size, populated) in [(12, true), (8000, true), (8000, false)] {
        let seed = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(
            seed.clone(),
            [13; 16],
            DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
        )
        .unwrap();
        let id = db.create_collection().unwrap();
        if populated {
            db.put_blob(id, b"k", 3, &b"old"[..]).unwrap();
        }
        let saved = db.snapshot().revision();
        let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
        if populated {
            db.put_blob(id, b"k", 3, &b"now"[..]).unwrap();
        }
        let previous = db.snapshot().revision();
        drop(db);
        let image = seed.durable_image().unwrap();
        let payload = vec![31; size];
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let allocator = Arc::new(TestAllocator::default());
        let db = Database::open_on_with_options(disk, allocator.options()).unwrap();
        let before = allocator.requests();
        db.put_blob(db.collection_id(1), b"k", size as u64, &payload[..])
            .unwrap();
        let requests = allocator.requests() - before;
        eprintln!(
            "streamed replacement size={size} populated={populated} allocator requests={requests}"
        );
        assert!(requests > 0);
        drop(db);
        assert_eq!(allocator.live(), 0);
        for allowed in 0..=requests {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let db = Database::open_on_with_options(disk.clone(), allocator.options()).unwrap();
            let id = db.collection_id(1);
            let result = allocator
                .with_refusal(allowed, || db.put_blob(id, b"k", size as u64, &payload[..]));
            let expected = if allowed == requests {
                Ok(previous + 1)
            } else {
                Err(Error::OutOfMemory)
            };
            assert_eq!(result, expected, "size={size} allowed={allowed}");
            assert_eq!(db.snapshot().revision(), result.unwrap_or(previous));
            drop(db);
            assert_eq!(allocator.live(), 0, "size={size} allowed={allowed}");
            disk.crash(Crash::DropAll).unwrap();
            let db = Database::open_on_with_options(disk, allocator.options()).unwrap();
            let id = db.collection_id(1);
            let current = db.snapshot();
            let retained = db.retained_snapshot(bookmark).unwrap();
            assert_eq!(current.revision(), result.unwrap_or(previous));
            assert_eq!(retained.revision(), saved);
            for (snapshot, bytes) in [
                (
                    current,
                    if result.is_ok() {
                        Some(&payload[..])
                    } else {
                        populated.then_some(b"now".as_slice())
                    },
                ),
                (retained, populated.then_some(b"old".as_slice())),
            ] {
                let mut actual = Vec::new();
                assert_eq!(
                    snapshot.copy_blob(id, b"k", &mut actual),
                    Ok(bytes.map(|v| v.len() as u64))
                );
                assert_eq!(actual, bytes.unwrap_or_default());
            }
            if result.is_err() {
                assert_eq!(
                    db.put_blob(id, b"k", size as u64, &payload[..]),
                    Ok(previous + 1)
                );
            }
            drop(db);
            assert_eq!(allocator.live(), 0);
        }
    }
}

#[test]
fn refused_packed_reopen_releases_lease_and_recovers_both_blob_revisions() {
    use weekend_db::storage::{FileCapacity, SimulatedDisk};
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(
        disk.clone(),
        [17; 16],
        DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
    )
    .unwrap();
    let id = db.create_collection().unwrap();
    let old = db.put_blob(id, b"k", 8000, std::io::repeat(11)).unwrap();
    let bookmark = db.retain_snapshot(&db.snapshot()).unwrap();
    let current = db.put_blob(id, b"k", 8000, std::io::repeat(47)).unwrap();
    drop(db);
    let original = disk.durable_image().unwrap();
    let allocator = Arc::new(TestAllocator::default());
    for paged in [false, true] {
        let options = || {
            let options = allocator.options();
            if paged {
                options.with_paged_reads()
            } else {
                options
            }
        };
        let open = |options| Database::open_on_with_options(disk.clone(), options);
        let selected = options();
        let before = allocator.requests();
        let db = open(selected).unwrap();
        let requests = allocator.requests() - before;
        assert!(requests > 0);
        drop(db);
        for allowed in 0..=requests {
            let selected = options();
            let result = allocator.with_refusal(allowed, || open(selected));
            let db = if allowed < requests {
                assert_eq!(result.err(), Some(Error::OutOfMemory));
                assert_eq!(allocator.live(), 0);
                open(options()).unwrap()
            } else {
                result.unwrap()
            };
            let id = db.collection_id(1);
            for (snapshot, revision, byte) in [
                (db.snapshot(), current, 47),
                (db.retained_snapshot(bookmark).unwrap(), old, 11),
            ] {
                let mut out = Vec::new();
                assert_eq!(snapshot.revision(), revision);
                assert_eq!(snapshot.copy_blob(id, b"k", &mut out), Ok(Some(8000)));
                assert_eq!(out, vec![byte; 8000]);
            }
            drop(db);
            assert_eq!(disk.durable_image().unwrap(), original);
            assert_eq!(allocator.live(), 0);
        }
        eprintln!("strict packed reopen paged={paged} allocator requests={requests}");
    }
}
