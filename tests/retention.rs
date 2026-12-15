#[path = "support/allocator.rs"]
pub mod allocator;
use weekend_db as allocator_engine;

use allocator::TestAllocator;
use std::sync::Arc;
use weekend_db::{
    Database, DatabaseOptions, Error, Limits, Validation,
    storage::{Crash, Fault, IoKind, SimulatedDisk},
};
const ID: [u8; 16] = *b"retention-test-1";
fn fixture() -> Vec<u8> {
    fixture_with_options(DatabaseOptions::default())
}
fn fixture_with_options(options: DatabaseOptions) -> Vec<u8> {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), ID, options).unwrap();
    let c = db.create_collection().unwrap();
    let mut tx = db.begin();
    tx.put(c, b"a", &db.bytes(b"historical-only").unwrap())
        .unwrap();
    tx.commit().unwrap();
    drop(tx);
    let old = db.snapshot();
    assert_eq!(db.retain_snapshot(&old), Ok(1));
    let mut tx = db.begin();
    tx.put(c, b"a", &db.bytes(b"current").unwrap()).unwrap();
    tx.commit().unwrap();
    disk.durable_image().unwrap()
}
fn open(disk: &SimulatedDisk) -> Database {
    Database::open_on(disk.clone(), Limits::default()).unwrap()
}
fn bytes(snapshot: &weekend_db::Snapshot<'_>, db: &Database) -> Vec<u8> {
    snapshot
        .get(db.collection_id(1), b"a")
        .unwrap()
        .unwrap()
        .as_bytes()
        .unwrap()
        .to_vec()
}

#[test]
fn historical_retain_release_and_live_lifetimes_survive_reopening() {
    let disk = SimulatedDisk::from_image(&fixture()).unwrap();
    let db = open(&disk);
    let old = db.retained_snapshot(1).unwrap();
    let old_revision = old.revision();
    assert_eq!(bytes(&old, &db), b"historical-only");
    assert_eq!(bytes(&db.snapshot(), &db), b"current");
    let id = db.retain_snapshot(&old).unwrap();
    assert_eq!(id, 2);
    let data_revision = db.snapshot().data_revision();
    db.release_retained(1).unwrap();
    assert_eq!(db.snapshot().data_revision(), data_revision);
    assert_eq!(bytes(&old, &db), b"historical-only");
    drop(old);
    drop(db);
    disk.crash(Crash::DropAll).unwrap();
    let db = open(&disk);
    assert_eq!(db.retained_ids().unwrap(), vec![2]);
    let old = db.retained_snapshot(2).unwrap();
    assert_eq!(old.revision(), old_revision);
    assert_eq!(bytes(&old, &db), b"historical-only");
    db.release_retained(2).unwrap();
    assert_eq!(bytes(&old, &db), b"historical-only");
    drop(old);
    drop(db);
    let db = open(&disk);
    assert!(db.retained_ids().unwrap().is_empty());
    assert_eq!(db.release_retained(2), Err(Error::NotFound));
}

#[test]
fn retained_catalog_reads_preserve_state_when_listing_allocation_fails() {
    let image = fixture();
    let disk = SimulatedDisk::from_image(&image).unwrap();
    let allocator = Arc::new(TestAllocator::default());
    let options = DatabaseOptions::default().with_allocator(allocator.handle());
    let db = Database::open_on_with_options(disk.clone(), options).unwrap();
    let live = allocator.live_bytes();
    let revision = db.snapshot().revision();
    let operations = disk.trace().unwrap().len();
    let (result, requests) = allocator.count_with_refusal(0, || {
        assert_eq!(db.retained_snapshot(2).err(), Some(Error::NotFound));
        let historical = db.retained_snapshot(1).unwrap();
        assert_eq!(bytes(&historical, &db), b"historical-only");
        db.retained_ids()
    });
    assert_eq!(requests, 1);
    assert_eq!(result, Err(Error::OutOfMemory));
    assert_eq!(db.retained_ids().unwrap(), [1]);
    assert_eq!(allocator.live_bytes(), live);
    assert_eq!(db.snapshot().revision(), revision);
    assert_eq!(disk.trace().unwrap().len(), operations);
    assert_eq!(disk.durable_image().unwrap(), image);
    drop(db);
    assert_eq!(allocator.live(), 0);
    let db = open(&disk);
    assert_eq!(db.retained_ids().unwrap(), [1]);
    assert_eq!(bytes(&db.snapshot(), &db), b"current");
}

#[test]
fn allocation_failure_during_retain_leaves_the_acknowledged_image() {
    let image = fixture();
    let disk = SimulatedDisk::from_image(&image).unwrap();
    let allocator = Arc::new(TestAllocator::default());
    let options = DatabaseOptions::default().with_allocator(allocator.handle());
    let db = Database::open_on_with_options(disk.clone(), options).unwrap();
    let captured = db.snapshot();
    let baseline = db.memory_usage().live_bytes;
    let allocated = allocator.live_bytes();
    for allowance in 0..64 {
        disk.arm(usize::MAX, Fault::Error);
        let result = allocator.with_refusal(allowance, || db.retain_snapshot(&captured));
        if result == Ok(2) {
            assert!(allowance > 0);
            drop(captured);
            drop(db);
            assert_eq!(allocator.live(), 0);
            let db = open(&disk);
            assert_eq!(db.retained_ids().unwrap(), [1, 2]);
            assert_eq!(
                bytes(&db.retained_snapshot(1).unwrap(), &db),
                b"historical-only"
            );
            assert_eq!(bytes(&db.retained_snapshot(2).unwrap(), &db), b"current");
            return;
        }
        assert_eq!(result, Err(Error::OutOfMemory), "allocation {allowance}");
        assert!(
            disk.trace()
                .unwrap()
                .iter()
                .all(|event| !matches!(event.kind, IoKind::Write | IoKind::Sync)),
            "allocation {allowance}"
        );
        assert_eq!(disk.durable_image().unwrap(), image);
        assert_eq!(db.snapshot().revision(), captured.revision());
        assert_eq!(db.retained_ids().unwrap(), [1]);
        assert_eq!(db.memory_usage().live_bytes, baseline);
        assert_eq!(allocator.live_bytes(), allocated);
    }
    panic!("snapshot was not retained after the bounded allocation sweep");
}

#[test]
fn stale_record_commits_preserve_current_retention_without_resurrection() {
    let disk = SimulatedDisk::from_image(&fixture()).unwrap();
    let db = open(&disk);
    let c = db.collection_id(1);
    let old = db.snapshot();
    let mut tx = db.begin();
    tx.get(c, b"a").unwrap();
    let mut baseline = db.begin_with_validation(Validation::WholeDatabase);
    let id = db.retain_snapshot(&old).unwrap();
    tx.put(c, b"a", &db.bytes(b"changed").unwrap()).unwrap();
    tx.commit().unwrap();
    assert_eq!(baseline.commit(), Err(Error::Conflict));
    assert_eq!(db.retained_ids().unwrap(), vec![1, id]);
    let mut tx = db.begin();
    tx.put(c, b"new", &db.none().unwrap()).unwrap();
    db.release_retained(1).unwrap();
    tx.commit().unwrap();
    assert_eq!(db.retained_ids().unwrap(), vec![id]);
    drop(tx);
    drop(baseline);
    drop(old);
    drop(db);
    let db = open(&disk);
    assert_eq!(db.retained_ids().unwrap(), vec![id]);
}

#[test]
fn retention_limit_foreign_roots_and_monotonic_ids() {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on(disk.clone(), ID, Limits::default()).unwrap();
    let empty = db.snapshot();
    let foreign = Database::new().unwrap();
    assert_eq!(
        db.retain_snapshot(&foreign.snapshot()),
        Err(Error::ForeignStore)
    );
    for id in 1..=65 {
        assert_eq!(db.retain_snapshot(&empty), Ok(id as u64));
    }
    assert_eq!(db.retain_snapshot(&empty), Ok(66));
    drop(empty);
    drop(db);
    let db = open(&disk);
    assert_eq!(db.retained_ids().unwrap().len(), 66);
    let old = db.retained_snapshot(1).unwrap();
    db.release_retained(2).unwrap();
    assert_eq!(db.retain_snapshot(&old), Ok(67));
    assert_eq!(old.revision(), 0);
    let ids = db.retained_ids().unwrap();
    drop(old);
    drop(db);
    let exported = weekend_db::storage::export_logical_on(disk, Limits::default()).unwrap();
    let imported = SimulatedDisk::new().unwrap();
    weekend_db::storage::import_logical_on(&exported, imported.clone(), Limits::default()).unwrap();
    assert_eq!(open(&imported).retained_ids().unwrap(), ids);
}

#[test]
fn retained_graph_is_verified_but_released_garbage_is_not_a_root() {
    let image = fixture();
    let at = image
        .windows(b"historical-only".len())
        .position(|w| w == b"historical-only")
        .unwrap();
    let mut corrupt = image.clone();
    corrupt[at] ^= 1;
    assert!(matches!(
        Database::open_on(
            SimulatedDisk::from_image(&corrupt).unwrap(),
            Limits::default()
        ),
        Err(Error::Corrupt)
    ));
    let disk = SimulatedDisk::from_image(&image).unwrap();
    let db = open(&disk);
    db.release_retained(1).unwrap();
    drop(db);
    let mut image = disk.durable_image().unwrap();
    image[at] ^= 1;
    let db = open(&SimulatedDisk::from_image(&image).unwrap());
    assert!(db.retained_ids().unwrap().is_empty());
    assert_eq!(bytes(&db.snapshot(), &db), b"current");
}

#[test]
fn retain_release_faults_recover_whole_catalogs_at_every_io_boundary() {
    check_fault_boundaries(fixture());
    check_fault_boundaries(fixture_with_options(
        DatabaseOptions::default().with_file_capacity(weekend_db::storage::FileCapacity::MiB64),
    ));
}

fn check_fault_boundaries(image: Vec<u8>) {
    for releasing in [false, true] {
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let db = open(&disk);
        let snap = db.snapshot();
        disk.arm(usize::MAX, Fault::Error);
        if releasing {
            db.release_retained(1).unwrap();
        } else {
            db.retain_snapshot(&snap).unwrap();
        }
        let trace = disk.trace().unwrap();
        let expected = db.retained_ids().unwrap();
        drop(snap);
        drop(db);
        for step in 0..trace.len() {
            for policy in [
                Crash::DropAll,
                Crash::PersistAll,
                Crash::Mask(0x5555),
                Crash::Torn {
                    write: 0,
                    prefix: 63,
                },
            ] {
                let disk = SimulatedDisk::from_image(&image).unwrap();
                let db = open(&disk);
                let live = db.retained_snapshot(1).unwrap();
                let snap = db.snapshot();
                disk.arm(step, Fault::Error);
                let result = if releasing {
                    db.release_retained(1)
                } else {
                    db.retain_snapshot(&snap).map(|_| ())
                };
                let error = result.unwrap_err();
                assert!(matches!(error, Error::Io | Error::OutcomeUnknown));
                assert!(db.requires_recovery());
                let operations = disk.trace().unwrap().len();
                assert_eq!(db.release_retained(1), Err(Error::RecoveryRequired));
                assert_eq!(db.retain_snapshot(&snap), Err(Error::RecoveryRequired));
                assert_eq!(disk.trace().unwrap().len(), operations);
                assert_eq!(db.retained_ids().unwrap(), vec![1]);
                assert_eq!(bytes(&live, &db), b"historical-only");
                disk.crash(policy).unwrap();
                drop(live);
                drop(snap);
                drop(db);
                let db = open(&disk);
                let actual = db.retained_ids().unwrap();
                assert!(
                    actual == vec![1] || actual == expected,
                    "release={releasing}, step={step}, policy={policy:?}"
                );
                if error == Error::Io {
                    assert_eq!(actual, vec![1]);
                }
                assert_eq!(bytes(&db.snapshot(), &db), b"current");
                for id in actual {
                    assert_eq!(
                        bytes(&db.retained_snapshot(id).unwrap(), &db),
                        if id == 1 {
                            b"historical-only".as_slice()
                        } else {
                            b"current".as_slice()
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn retention_preparation_allocation_failures_are_atomic() {
    check_allocation_failures(fixture());
    check_allocation_failures(fixture_with_options(
        DatabaseOptions::default().with_file_capacity(weekend_db::storage::FileCapacity::MiB64),
    ));
}

fn check_allocation_failures(image: Vec<u8>) {
    #[derive(Clone, Copy, Debug)]
    enum Action {
        Retain,
        Release,
        CommitWithRedo,
    }
    for action in [Action::Retain, Action::Release, Action::CommitWithRedo] {
        let mut succeeded = false;
        for allowance in 0..512 {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let allocator = Arc::new(TestAllocator::default());
            let options = DatabaseOptions::default().with_allocator(allocator.handle());
            let db = Database::open_on_with_options(disk.clone(), options).unwrap();
            let snap = db.snapshot();
            let rev = snap.revision();
            let data_revision = snap.data_revision();
            let live = db.memory_usage().live_bytes;
            let allocated = allocator.live_bytes();
            let result = allocator.with_refusal(allowance, || match action {
                Action::Release => db.release_retained(1),
                Action::Retain => db.retain_snapshot(&snap).map(|id| assert_eq!(id, 2)),
                Action::CommitWithRedo => db
                    .begin()
                    .commit_retaining_previous()
                    .map(|pair| assert_eq!(pair, (rev + 1, 2))),
            });
            match result {
                Ok(()) => assert!(allowance > 0),
                Err(e) => {
                    assert_eq!(e, Error::OutOfMemory);
                    assert!(!db.requires_recovery());
                    assert_eq!(db.snapshot().revision(), rev);
                    assert_eq!(db.retained_ids().unwrap(), [1]);
                    assert_eq!(disk.durable_image().unwrap(), image);
                    assert_eq!(db.memory_usage().live_bytes, live);
                    assert_eq!(allocator.live_bytes(), allocated);
                }
            }
            drop(snap);
            drop(db);
            assert_eq!(allocator.live(), 0);
            let reopened = open(&disk);
            let expected: &[u64] = match (result, action) {
                (Ok(()), Action::Release) => &[],
                (Ok(()), _) => &[1, 2],
                (Err(_), _) => &[1],
            };
            assert_eq!(reopened.retained_ids().unwrap(), expected);
            assert_eq!(
                reopened.snapshot().revision(),
                rev + u64::from(result.is_ok())
            );
            assert_eq!(reopened.snapshot().data_revision(), data_revision);
            assert_eq!(bytes(&reopened.snapshot(), &reopened), b"current");
            for &id in expected {
                let payload: &[u8] = if id == 1 {
                    b"historical-only"
                } else {
                    b"current"
                };
                assert_eq!(
                    bytes(&reopened.retained_snapshot(id).unwrap(), &reopened),
                    payload
                );
            }
            if result.is_ok() {
                succeeded = true;
                break;
            }
        }
        assert!(succeeded, "{action:?}");
    }
}

#[test]
fn reopen_allocator_refusal_releases_the_lease_and_partial_graph() {
    let image = fixture();
    let allocator = Arc::new(TestAllocator::default());
    let handle = allocator.handle();
    let allocated = allocator.live_bytes();
    for allowance in 0..512 {
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let options = DatabaseOptions::default().with_allocator(handle.clone());
        disk.arm(usize::MAX, Fault::Error);
        let result = allocator.with_refusal(allowance, || {
            Database::open_on_with_options(disk.clone(), options)
        });
        let succeeded = match result {
            Ok(db) => {
                assert!(allowance > 0);
                assert_eq!(db.retained_ids().unwrap(), [1]);
                assert_eq!(bytes(&db.snapshot(), &db), b"current");
                assert_eq!(
                    bytes(&db.retained_snapshot(1).unwrap(), &db),
                    b"historical-only"
                );
                true
            }
            Err(e) => {
                assert_eq!(e, Error::OutOfMemory);
                assert!(
                    disk.trace()
                        .unwrap()
                        .iter()
                        .all(|event| !matches!(event.kind, IoKind::Write | IoKind::Sync))
                );
                false
            }
        };
        assert_eq!(allocator.live_bytes(), allocated);
        assert_eq!(disk.durable_image().unwrap(), image);
        let reopened = open(&disk);
        assert_eq!(bytes(&reopened.snapshot(), &reopened), b"current");
        assert_eq!(reopened.retained_ids().unwrap(), [1]);
        assert_eq!(
            bytes(&reopened.retained_snapshot(1).unwrap(), &reopened),
            b"historical-only"
        );
        if succeeded {
            drop(handle);
            assert_eq!(allocator.live(), 0);
            return;
        }
    }
    panic!("reopen did not finish within the allocation sweep");
}

#[test]
fn sparse_catalog_collapses_branches_and_preserves_order_on_reopen() {
    use weekend_db::storage::FileCapacity;
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(
        disk.clone(),
        ID,
        DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
    )
    .unwrap();
    let root = db.snapshot();
    for _ in 0..100 {
        db.retain_snapshot(&root).unwrap();
    }
    for id in (1..=100).filter(|id| ![32, 64, 96].contains(id)) {
        db.release_retained(id).unwrap();
    }
    drop(root);
    drop(db);
    let db = open(&disk);
    assert_eq!(db.retained_ids().unwrap(), [32, 64, 96]);
    for id in [64, 96, 32] {
        let held = db.retained_snapshot(id).unwrap();
        db.release_retained(id).unwrap();
        assert_eq!(db.retained_snapshot(id).err(), Some(Error::NotFound));
        assert_eq!(held.revision(), 0);
    }
    assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(101));
    drop(db);
    assert_eq!(open(&disk).retained_ids().unwrap(), [101]);
}

#[test]
fn catalog_path_allocation_failure_preserves_multileaf_root() {
    let allocator = Arc::new(TestAllocator::default());
    let db = Database::with_options(DatabaseOptions::default().with_allocator(allocator.handle()))
        .unwrap();
    let held = db.snapshot();
    for _ in 0..40 {
        db.retain_snapshot(&held).unwrap();
    }
    let ids = db.retained_ids().unwrap();
    let revision = db.snapshot().revision();
    for release in [false, true] {
        let result = allocator.with_refusal(0, || {
            if release {
                db.release_retained(9)
            } else {
                db.retain_snapshot(&held).map(|_| ())
            }
        });
        assert_eq!(result, Err(Error::OutOfMemory));
        assert_eq!(db.retained_ids().unwrap(), ids);
        assert_eq!(db.snapshot().revision(), revision);
    }
    db.release_retained(9).unwrap();
    assert_eq!(db.retain_snapshot(&held), Ok(41));
}

#[test]
fn checked_read_only_catalog_lists_then_opens_the_same_root_under_refusal() {
    use weekend_db::ReadOnlyDatabase;
    let image = fixture();
    let disk = SimulatedDisk::from_image(&image).unwrap();
    let allocator = Arc::new(TestAllocator::default());
    let open = || {
        let db = ReadOnlyDatabase::open_on(disk.clone(), allocator.options()).unwrap();
        db.check().unwrap();
        db
    };
    let db = open();
    let (ids, requests) = allocator.count_with_refusal(0, || db.retained_ids());
    assert_eq!(ids, Err(Error::OutOfMemory));
    assert_eq!(requests, 1);
    let ids = db.retained_ids().unwrap();
    assert_eq!(ids, [1]);
    disk.arm(0, Fault::Error);
    let (opened, requests) = allocator.count_with_refusal(0, || db.retained_snapshot(ids[0]));
    let old = opened.unwrap();
    assert_eq!(requests, 0);
    assert!(disk.trace().unwrap().is_empty());
    let c = db.collection_id(1);
    let get = |snapshot: &weekend_db::Snapshot<'_>| snapshot.get(c, b"a");
    assert_eq!(get(&old).err(), Some(Error::Io));
    let trace = disk.trace().unwrap();
    assert_eq!(trace.len(), 1);
    assert_eq!(trace[0].kind, IoKind::Read);
    disk.clear_fault();
    assert_eq!(
        get(&old).unwrap().unwrap().as_bytes().unwrap(),
        b"historical-only"
    );
    assert_eq!(
        get(&db.snapshot()).unwrap().unwrap().as_bytes().unwrap(),
        b"current"
    );
    assert_eq!(db.retained_snapshot(2).err(), Some(Error::NotFound));
    drop(old);
    drop(db);
    assert_eq!(allocator.live(), 0);
    assert_eq!(disk.durable_image().unwrap(), image);
    let reopened = open();
    assert_eq!(reopened.retained_ids().unwrap(), [1]);
    assert_eq!(reopened.retained_snapshot(1).unwrap().revision(), 2);
    assert_eq!(reopened.snapshot().revision(), 4);
}

#[test]
fn commit_with_redo_recovers_both_effects_or_neither() {
    for options in [
        DatabaseOptions::default(),
        DatabaseOptions::default().with_file_capacity(weekend_db::storage::FileCapacity::MiB64),
    ] {
        let image = fixture_with_options(options);
        fn change(db: &Database) -> weekend_db::Transaction<'_> {
            let mut tx = db.begin();
            tx.put(db.collection_id(1), b"a", &db.bytes(b"restored").unwrap())
                .unwrap();
            tx
        }
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let db = open(&disk);
        let mut tx = change(&db);
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(tx.commit_retaining_previous(), Ok((5, 2)));
        let trace = disk.trace().unwrap();
        assert_eq!(trace.iter().filter(|e| e.kind == IoKind::Sync).count(), 3);
        for step in 0..trace.len() {
            for policy in [Crash::DropAll, Crash::PersistAll] {
                let disk = SimulatedDisk::from_image(&image).unwrap();
                {
                    let db = open(&disk);
                    let mut tx = change(&db);
                    disk.arm(step, Fault::Error);
                    assert!(matches!(
                        tx.commit_retaining_previous(),
                        Err(Error::Io | Error::OutcomeUnknown)
                    ));
                    assert_eq!(db.snapshot().revision(), 4);
                    assert_eq!(db.retained_ids().unwrap(), [1]);
                }
                disk.crash(policy).unwrap();
                let db = open(&disk);
                assert_eq!(
                    bytes(&db.retained_snapshot(1).unwrap(), &db),
                    b"historical-only"
                );
                match db.snapshot().revision() {
                    4 => {
                        assert_eq!(bytes(&db.snapshot(), &db), b"current");
                        assert_eq!(db.retained_ids().unwrap(), [1]);
                    }
                    5 => {
                        assert_eq!(bytes(&db.snapshot(), &db), b"restored");
                        assert_eq!(db.retained_ids().unwrap(), [1, 2]);
                        let redo = db.retained_snapshot(2).unwrap();
                        assert_eq!(redo.revision(), 4);
                        assert_eq!(bytes(&redo, &db), b"current");
                    }
                    n => panic!("unexpected revision {n}"),
                }
            }
        }
    }
}
