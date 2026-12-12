use super::*;
use crate::storage::SimulatedDisk;

fn reopened_rows(options: DatabaseOptions) -> (SimulatedDisk, Database, CollectionId, u64) {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [3; 16], options).unwrap();
    let id = db.create_collection().unwrap();
    let mut tx = db.begin();
    for (key, value) in [(b'b', 2), (b'd', 4), (b'f', 6), (b'h', 8)] {
        tx.put(id, &[key], &db.unsigned(value).unwrap()).unwrap();
    }
    let original = tx.commit().unwrap();
    drop(tx);
    drop(db);

    let db =
        Database::open_on_with_options(disk.clone(), DatabaseOptions::default().with_paged_reads())
            .unwrap();
    let id = db.collection_id(id.as_u64());
    (disk, db, id, original)
}

#[test]
fn merged_rows_stop_at_each_visitor_error_and_preserve_the_backing() {
    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, original) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let mut draft = base.clone();
        let revision = original + 1;
        for (key, value) in [(b'z', 26), (b'd', 40), (b'a', 1), (b'e', 5)] {
            draft
                .edit(
                    &db.mem,
                    &[key],
                    Some(&db.unsigned(value).unwrap()),
                    revision,
                )
                .unwrap();
        }
        draft.edit(&db.mem, b"f", None, revision).unwrap();
        let expected = [
            (b'a', 1, revision),
            (b'b', 2, original),
            (b'd', 40, revision),
            (b'e', 5, revision),
            (b'h', 8, original),
            (b'z', 26, revision),
        ];
        assert_eq!(draft.len(), expected.len());
        let mut values = Vec::new();
        draft
            .visit_values(&db.mem, |key, value| {
                values.push((key[0], value.as_u64()?));
                Ok(())
            })
            .unwrap();
        assert_eq!(values, expected.map(|(k, v, _)| (k, v)));
        let before = disk.durable_image().unwrap();
        let no_scratch = Memory::new(Limits {
            max_live_bytes: 0,
            ..Limits::default()
        })
        .unwrap();
        assert_eq!(
            draft.visit_paged(&no_scratch, |_, _| panic!("unexpected visit")),
            Err(Error::Limit)
        );
        let empty = Collection {
            base: None,
            records: Map::new(),
            revision: original,
        };
        assert_eq!(
            empty.visit_paged(&db.mem, |_, _| panic!("unexpected visit")),
            Err(Error::Invalid)
        );
        for stop in 1..=expected.len() + 1 {
            let mut seen = Vec::new();
            let outcome = draft.visit_paged(&db.mem, |key, row| {
                assert_eq!(key.len(), 1);
                seen.push((key[0], row.load(&db.mem)?.as_u64()?, row.revision()));
                if seen.len() == stop {
                    return Err(Error::Conflict);
                }
                Ok(())
            });
            assert_eq!(seen, expected[..stop.min(expected.len())]);
            assert_eq!(
                outcome,
                if stop <= expected.len() {
                    Err(Error::Conflict)
                } else {
                    Ok(())
                }
            );
        }
        assert_eq!(base.len(), 4);
        assert_eq!(base.lookup(&db.mem, b"f").unwrap().unwrap().as_u64(), Ok(6));
        assert_eq!(disk.durable_image().unwrap(), before);
    }
}
#[test]
fn edits_at_capacity_preserve_cardinality_values_and_record_revisions() {
    use std::collections::BTreeMap;
    let mem = Memory::new(Limits::default()).unwrap();
    let empty = Collection {
        records: Map::new(),
        base: None,
        revision: 1,
    };
    assert_eq!(empty.record_revision(&mem, b"a"), Ok(None));
    assert!(empty.lookup(&mem, b"a").unwrap().is_none());
    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, original) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let mut draft = base.clone();
        let mem = Memory::new(Limits {
            max_collection_keys: 4,
            ..Limits::default()
        })
        .unwrap();
        let bytes = disk.durable_image().unwrap();
        let mut expected = BTreeMap::from([
            (b'b', (2, original)),
            (b'd', (4, original)),
            (b'f', (6, original)),
            (b'h', (8, original)),
        ]);
        for (n, (key, value)) in [
            (b'a', Some(1)),
            (b'b', Some(20)),
            (b'b', Some(21)),
            (b'b', None),
            (b'b', None),
            (b'b', Some(22)),
            (b'b', None),
            (b'x', None),
            (b'a', Some(1)),
            (b'a', Some(2)),
            (b'a', None),
            (b'z', Some(26)),
        ]
        .into_iter()
        .enumerate()
        {
            let revision = original + n as u64 + 1;
            let v = value.map(|v| db.unsigned(v).unwrap());
            let actual = draft.edit(&mem, &[key], v.as_ref(), revision);
            if let Some(v) = value {
                if expected.len() == 4 && !expected.contains_key(&key) {
                    assert_eq!(actual, Err(Error::Limit));
                } else {
                    actual.unwrap();
                    expected.insert(key, (v, revision));
                }
            } else {
                actual.unwrap();
                expected.remove(&key);
            }
            assert_eq!(draft.len(), expected.len());
            for key in b"abdfhxz" {
                let wanted = expected.get(key);
                assert_eq!(
                    draft.record_revision(&mem, &[*key]).unwrap(),
                    wanted.map(|r| r.1)
                );
                assert_eq!(
                    draft
                        .lookup(&mem, &[*key])
                        .unwrap()
                        .map(|v| v.as_u64().unwrap()),
                    wanted.map(|r| r.0)
                );
            }
            let mut visited = Vec::new();
            draft
                .visit_paged(&mem, |key, row| {
                    visited.push((key[0], (row.load(&mem)?.as_u64()?, row.revision())));
                    Ok(())
                })
                .unwrap();
            assert_eq!(
                visited,
                expected.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>()
            );
        }
        assert_eq!(disk.durable_image().unwrap(), bytes);
        assert_eq!(base.lookup(&db.mem, b"b").unwrap().unwrap().as_u64(), Ok(2));
    }
}
#[test]
fn materialization_checks_the_total_before_copy_and_preserves_key_errors() {
    use std::cell::Cell;

    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, revision) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let original = disk.durable_image().unwrap();
        // Inject an internal cardinality that cannot fit a materialized row array.
        let mut oversized = base.clone();
        oversized.base.as_mut().unwrap().len = usize::MAX;
        assert!(matches!(
            oversized.paged_rows::<u8>(&db.mem, |_| panic!("copied despite size overflow")),
            Err(Error::Limit)
        ));
        let row_bytes = 4 * std::mem::size_of::<(Vec<u8>, Value)>();
        let budget = |max_transaction_bytes| {
            Memory::new(Limits {
                max_transaction_bytes,
                ..Limits::default()
            })
            .unwrap()
        };
        for limit in [row_bytes - 1, row_bytes, row_bytes + 3] {
            let mem = budget(limit);
            assert!(matches!(
                base.paged_rows::<u8>(&mem, |_| panic!("copied before checking all keys")),
                Err(Error::Limit)
            ));
            assert!(matches!(base.rows(&mem), Err(Error::Limit)));
            assert!(matches!(base.rows_owned(&mem), Err(Error::Limit)));
            assert_eq!(mem.usage().0, 0);
        }
        let mem = budget(row_bytes + 4);
        for rejected in 0..4 {
            let copied = Cell::new(0);
            let result = base.paged_rows(&mem, |k| {
                let i = copied.get();
                assert_eq!(k, &b"bdfh"[i..i + 1]);
                copied.set(i + 1);
                if i == rejected {
                    Err(Error::Closed)
                } else {
                    Ok(k[0])
                }
            });
            assert!(matches!(result, Err(Error::Closed)));
            assert_eq!(copied.get(), rejected + 1);
            assert_eq!(mem.usage().0, 0);
        }
        let expected = [(b'b', 2), (b'd', 4), (b'f', 6), (b'h', 8)];
        let owned = base.rows_owned(&mem).unwrap();
        let external = base.rows(&mem).unwrap();
        assert_eq!(owned.len(), expected.len());
        assert_eq!(external.len(), expected.len());
        for (((owned_key, owned_value), (key, value)), (k, v)) in
            owned.as_slice().iter().zip(&external).zip(expected)
        {
            assert_eq!(owned_key.as_slice(), &[k]);
            assert_eq!(key, &[k]);
            assert_eq!(owned_value.as_u64(), Ok(v));
            assert_eq!(value.as_u64(), Ok(v));
        }
        let mut plain = Collection {
            base: None,
            records: Map::new(),
            revision,
        };
        plain
            .edit(&db.mem, b"p", Some(&db.unsigned(17).unwrap()), revision)
            .unwrap();
        let plain_owned = plain.rows_owned(&db.mem).unwrap();
        let plain_external = plain.rows(&db.mem).unwrap();
        assert_eq!(plain_owned.len(), 1);
        assert_eq!(plain_owned[0].0.as_slice(), b"p");
        assert_eq!(plain_owned[0].1.as_u64(), Ok(17));
        assert_eq!(plain_external[0].0, b"p");
        assert_eq!(plain_external[0].1.as_u64(), Ok(17));
        let mut empty = base.clone();
        for key in b"bdfh" {
            empty.edit(&db.mem, &[*key], None, revision + 1).unwrap();
        }
        assert!(empty.rows(&budget(0)).unwrap().is_empty());
        assert_eq!(disk.durable_image().unwrap(), original);
    }
}
#[test]
fn consecutive_disk_aliases_share_one_read_and_revisit_after_a_different_value() {
    use crate::storage::{Fault, IoKind};
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on(disk.clone(), [9; 16], Limits::default()).unwrap();
    let id = db.create_collection().unwrap();
    let a = db.unsigned(7).unwrap();
    let b = db.unsigned(8).unwrap();
    let mut tx = db.begin();
    for (key, value) in [(b'a', &a), (b'b', &a), (b'c', &b), (b'd', &a)] {
        tx.put(id, &[key], value).unwrap();
    }
    tx.commit().unwrap();
    drop(tx);
    let snapshot = db.snapshot();
    let eager = collection(&snapshot.head, id).unwrap();
    let mut count = 0;
    assert_eq!(
        eager.visit_values(&db.mem, |_, _| {
            count += 1;
            Err(Error::Closed)
        }),
        Err(Error::Closed)
    );
    assert_eq!(count, 1);
    let no_scan = Memory::new(Limits {
        max_transaction_bytes: 0,
        ..Limits::default()
    })
    .unwrap();
    assert_eq!(
        eager.visit_values(&no_scan, |_, _| panic!("visit after budget refusal")),
        Err(Error::Limit)
    );
    drop(snapshot);
    drop(db);
    let db =
        Database::open_on_with_options(disk.clone(), DatabaseOptions::default().with_paged_reads())
            .unwrap();
    let snapshot = db.snapshot();
    let c = collection(&snapshot.head, db.collection_id(id.as_u64())).unwrap();
    let offset = |key| match c.row(&db.mem, &[key]).unwrap().unwrap() {
        Row::Disk { offset, .. } => offset,
        _ => panic!("expected a legacy disk row"),
    };
    let a_offset = offset(b'a');
    let b_offset = offset(b'c');
    assert_ne!(a_offset, b_offset);
    assert_eq!(offset(b'b'), a_offset);
    assert_eq!(offset(b'd'), a_offset);

    let visit = || {
        let mut seen = Vec::new();
        let result = c.visit_values(&db.mem, |key, value| {
            seen.push((key[0], value.as_u64()?));
            Ok(())
        });
        (result, seen)
    };
    disk.arm(usize::MAX, Fault::Error);
    let expected = [(b'a', 7), (b'b', 7), (b'c', 8), (b'd', 7)];
    assert_eq!(visit(), (Ok(()), expected.to_vec()));
    let trace = disk.trace().unwrap();
    let reads: Vec<_> = trace
        .iter()
        .enumerate()
        .filter(|(_, event)| {
            event.kind == IoKind::Read && [a_offset, b_offset].contains(&event.offset)
        })
        .collect();
    assert_eq!(
        reads
            .iter()
            .map(|(_, event)| event.offset)
            .collect::<Vec<_>>(),
        [a_offset, b_offset, a_offset]
    );
    let before = disk.durable_image().unwrap();
    for ((step, _), prefix) in reads.into_iter().zip([0, 2, 3]) {
        disk.arm(step, Fault::Error);
        assert_eq!(visit(), (Err(Error::Io), expected[..prefix].to_vec()));
        disk.clear_fault();
    }
    let mut seen = Vec::new();
    assert_eq!(
        c.visit_values(&db.mem, |key, _| {
            seen.push(key[0]);
            Err(Error::Closed)
        }),
        Err(Error::Closed)
    );
    assert_eq!(seen, b"a");
    assert_eq!(visit(), (Ok(()), expected.to_vec()));
    assert_eq!(disk.durable_image().unwrap(), before);
}

#[test]
fn inline_blob_admission_consumption_and_snapshot_results() {
    use crate::storage::codec::packed::LEAF_BYTES;

    let db = Database::new().unwrap();
    let id = db.create_collection().unwrap();
    let initial = db.snapshot();
    let payload = vec![0x56; LEAF_BYTES + 1];
    let mut input = payload.as_slice();
    let first = db
        .put_blob(id, b"b", LEAF_BYTES as u64, &mut input)
        .unwrap();
    assert_eq!(input, &[0x56]);
    let saved = db.snapshot();
    let revision = saved.revision();
    assert_eq!(revision, first);
    let mut too_long = payload.as_slice();
    assert_eq!(
        db.put_blob(id, b"b", payload.len() as u64, &mut too_long),
        Err(Error::UnsupportedFormat)
    );
    assert_eq!(too_long, payload);
    let mut short = &b"x"[..];
    assert_eq!(db.put_blob(id, b"b", 2, &mut short), Err(Error::Io));
    assert!(short.is_empty());
    let foreign = Database::new().unwrap();
    let mut untouched = &b"x"[..];
    for (collection, error) in [
        (foreign.collection_id(1), Error::ForeignStore),
        (db.collection_id(99), Error::NotFound),
    ] {
        assert_eq!(db.put_blob(collection, b"b", 1, &mut untouched), Err(error));
        assert_eq!(untouched, b"x");
    }
    assert_eq!(db.snapshot().revision(), revision);
    let mut unchanged = vec![9];
    assert_eq!(initial.copy_blob(id, b"b", &mut unchanged), Ok(None));
    assert_eq!(unchanged, [9]);
    assert_eq!(db.put_blob(id, b"b", 0, &mut untouched), Ok(first + 1));
    assert_eq!(untouched, b"x");
    assert_eq!(
        db.snapshot().copy_blob(id, b"b", &mut unchanged),
        Ok(Some(0))
    );
    assert_eq!(unchanged, [9]);
    let mut prefix = [0; 2];
    assert_eq!(saved.copy_blob(id, b"b", &mut prefix[..]), Err(Error::Io));
    assert_eq!(prefix, [0x56; 2]);
    let mut full = Vec::new();
    assert_eq!(
        saved.copy_blob(id, b"b", &mut full),
        Ok(Some(LEAF_BYTES as u64))
    );
    assert_eq!(full, payload[..LEAF_BYTES]);
}

#[test]
fn blob_limits_and_read_errors_preserve_the_source_and_sink() {
    for limits in [
        Limits {
            max_writes: 0,
            ..Limits::default()
        },
        Limits {
            max_value_bytes: 16,
            ..Limits::default()
        },
        Limits {
            max_transaction_bytes: std::mem::size_of::<(CollectionId, u64)>(),
            ..Limits::default()
        },
    ] {
        let db = Database::with_limits(limits).unwrap();
        let id = db.create_collection().unwrap();
        let revision = db.snapshot().revision();
        let mut input = &b"x"[..];
        assert_eq!(db.put_blob(id, b"", 1, &mut input), Err(Error::Limit));
        assert_eq!(input, b"x");
        assert_eq!(db.snapshot().revision(), revision);
        assert_eq!(db.snapshot().get(id, b"").unwrap(), None);
    }
    let db = Database::with_limits(Limits {
        max_bytes: 1,
        ..Limits::default()
    })
    .unwrap();
    let foreign = Database::new().unwrap();
    let id = db.create_collection().unwrap();
    let mut tx = db.begin();
    tx.put(id, b"n", &db.unsigned(1).unwrap()).unwrap();
    tx.commit().unwrap();
    let s = db.snapshot();
    for (collection, key, expected) in [
        (
            foreign.collection_id(1),
            b"n".as_slice(),
            Error::ForeignStore,
        ),
        (db.collection_id(99), b"n", Error::NotFound),
        (id, b"nn", Error::Limit),
        (id, b"n", Error::Type),
    ] {
        let mut output = vec![7];
        assert_eq!(s.copy_blob(collection, key, &mut output), Err(expected));
        assert_eq!(output, [7]);
    }
}

#[test]
fn final_streamed_blob_revision_reopens_and_exhaustion_consumes_no_input() {
    use crate::storage::{Fault, FileCapacity, FileFormat, IoKind, codec::packed::LEAF_BYTES};

    let seed = Database::new().unwrap();
    let c = seed.create_collection().unwrap();
    seed.put_blob(c, b"key", 3, &b"old"[..]).unwrap();
    let bookmark = seed.retain_snapshot(&seed.snapshot()).unwrap();
    let disk = SimulatedDisk::new().unwrap();
    {
        let state = seed.read_state();
        // Create a witnessed image at the penultimate revision with the normal offline encoder.
        let head = Head {
            revision: u64::MAX - 1,
            data_revision: state.head.data_revision,
            collections: state.head.collections.clone(),
        };
        Storage::create_format(
            disk.clone(),
            &seed.mem,
            &head,
            state.next_collection,
            [23; 16],
            &state.retention,
            FileFormat::Extended(FileCapacity::MiB64),
        )
        .unwrap();
    }
    let open = || Database::open_on(disk.clone(), Limits::default()).unwrap();
    let db = open();
    let c = db.collection_id(c.as_u64());
    assert_eq!(db.snapshot().revision(), u64::MAX - 1);
    let bytes = [0x71; LEAF_BYTES + 1];
    assert_eq!(
        db.put_blob(c, b"key", bytes.len() as u64, &bytes[..]),
        Ok(u64::MAX)
    );
    drop(db);
    let image = disk.durable_image().unwrap();
    let db = open();
    let c = db.collection_id(c.as_u64());
    disk.arm(usize::MAX, Fault::Error);
    let mut input = &bytes[..];
    let live = db.memory_usage().live_bytes;
    assert_eq!(
        db.put_blob(c, b"key", bytes.len() as u64, &mut input),
        Err(Error::Exhausted)
    );
    assert_eq!(input, bytes);
    assert!(
        disk.trace()
            .unwrap()
            .iter()
            .all(|e| !matches!(e.kind, IoKind::Write | IoKind::Sync))
    );
    assert_eq!(db.memory_usage().live_bytes, live);
    assert_eq!(disk.durable_image().unwrap(), image);
    drop(db);
    let db = open();
    let c = db.collection_id(c.as_u64());
    let current = db.snapshot();
    let retained = db.retained_snapshot(bookmark).unwrap();
    assert_eq!(current.revision(), u64::MAX);
    assert_eq!(retained.revision(), 2);
    for (snap, expected) in [(current, &bytes[..]), (retained, &b"old"[..])] {
        let mut out = Vec::new();
        assert_eq!(
            snap.copy_blob(c, b"key", &mut out),
            Ok(Some(expected.len() as u64))
        );
        assert_eq!(out, expected);
    }
}

#[test]
fn legacy_and_packed_point_read_failures_stop_lookup_and_edit_before_changes() {
    use crate::storage::{Fault, IoKind};

    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, revision) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let original = disk.durable_image().unwrap();
        let assert_first_read = |operation: &mut dyn FnMut() -> Result<()>| {
            disk.arm(0, Fault::Error);
            assert_eq!(operation(), Err(Error::Io));
            let trace = disk.trace().unwrap();
            assert_eq!(trace.len(), 1);
            assert_eq!(trace[0].kind, IoKind::Read);
            disk.clear_fault();
        };
        assert_first_read(&mut || base.record_revision(&db.mem, b"b").map(drop));
        assert_first_read(&mut || base.lookup(&db.mem, b"b").map(drop));
        let mut draft = base.clone();
        assert_first_read(&mut || draft.edit(&db.mem, b"b", None, revision + 1));
        assert_eq!(draft.len(), 4);
        assert_eq!(draft.record_revision(&db.mem, b"b"), Ok(Some(revision)));
        assert_eq!(
            draft.lookup(&db.mem, b"b").unwrap().unwrap().as_u64(),
            Ok(2)
        );
        draft.edit(&db.mem, b"b", None, revision + 1).unwrap();
        assert_eq!(draft.len(), 3);
        assert!(draft.lookup(&db.mem, b"b").unwrap().is_none());
        assert_eq!(snapshot.get(id, b"b").unwrap().unwrap().as_u64(), Ok(2));
        assert_eq!(disk.durable_image().unwrap(), original);
    }
}

#[test]
fn edit_reads_backing_only_when_it_can_change_key_membership() {
    use crate::storage::{Fault, IoKind};

    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, revision) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let image = disk.durable_image().unwrap();
        let value = db.unsigned(99).unwrap();
        // Key, prior edit (true for put), requested put, first read required, final count.
        for (key, setup, put, reads, count) in [
            (b"b", None, true, true, 4),
            (b"b", Some(true), true, false, 4),
            (b"b", Some(true), false, true, 3),
            (b"b", Some(false), false, false, 3),
            (b"b", None, false, true, 3),
            (b"b", Some(false), true, false, 4),
            (b"c", None, true, true, 5),
        ] {
            let mut draft = base.clone();
            if let Some(replace) = setup {
                draft
                    .edit(&db.mem, key, replace.then_some(&value), revision + 1)
                    .unwrap();
            }
            let before = draft.len();
            disk.arm(0, Fault::Error);
            let result = draft.edit(&db.mem, key, put.then_some(&value), revision + 2);
            let trace = disk.trace().unwrap();
            disk.clear_fault();
            if reads {
                assert_eq!(result, Err(Error::Io));
                assert_eq!(trace.len(), 1);
                assert_eq!(trace[0].kind, IoKind::Read);
                assert_eq!(draft.len(), before);
                draft
                    .edit(&db.mem, key, put.then_some(&value), revision + 2)
                    .unwrap();
            } else {
                result.unwrap();
                assert!(trace.is_empty());
            }
            assert_eq!(draft.len(), count);
            assert_eq!(
                draft.record_revision(&db.mem, key),
                Ok(put.then_some(revision + 2))
            );
            assert_eq!(
                draft
                    .lookup(&db.mem, key)
                    .unwrap()
                    .map(|v| v.as_u64().unwrap()),
                put.then_some(99)
            );
        }
        assert_eq!(snapshot.get(id, b"b").unwrap().unwrap().as_u64(), Ok(2));
        assert_eq!(disk.durable_image().unwrap(), image);
    }
}

#[test]
fn refused_paged_edit_and_scan_allocations_release_scratch_and_allow_retry() {
    use crate::memory::test_allocator::TestAllocator;
    use std::sync::Arc;

    for options in [
        DatabaseOptions::default().with_paged_reads(),
        DatabaseOptions::default().with_packed_pages(),
    ] {
        let (disk, db, id, revision) = reopened_rows(options);
        let snapshot = db.snapshot();
        let base = collection(&snapshot.head, id).unwrap();
        let image = disk.durable_image().unwrap();
        let value = db.unsigned(42).unwrap();
        let allocator = Arc::new(TestAllocator::default());
        let mem = Memory::with_allocator(Limits::default(), allocator.handle()).unwrap();
        let mut hidden = base.clone();
        for key in b"bdfh" {
            hidden.edit(&mem, &[*key], None, revision + 1).unwrap();
        }
        let sweep = |operation: &mut dyn FnMut() -> Result<()>| {
            let live = (mem.usage().0, allocator.live_bytes());
            let start = allocator.requests();
            operation().unwrap();
            let requests = allocator.requests() - start;
            assert!(requests > 0);
            for allowed in 0..=requests {
                let result = allocator.with_refusal(allowed, &mut *operation);
                assert_eq!(
                    result,
                    if allowed == requests {
                        Ok(())
                    } else {
                        Err(Error::OutOfMemory)
                    }
                );
                assert_eq!((mem.usage().0, allocator.live_bytes()), live);
            }
        };
        for (source, replacement, expected_len) in [(base, None, 3), (&hidden, Some(&value), 1)] {
            sweep(&mut || {
                // As in scan_records and publish, an error drops the private clone.
                let mut draft = source.clone();
                draft.edit(&mem, b"b", replacement, revision + 2)?;
                assert_eq!(draft.len(), expected_len);
                assert_eq!(
                    draft.records.get(b"b").map(|r| r.revision),
                    replacement.map(|_| revision + 2)
                );
                Ok(())
            });
        }
        sweep(&mut || {
            let rows = base.rows_owned(&mem)?;
            assert_eq!(rows.len(), 4);
            for ((key, value), expected) in rows.as_slice().iter().zip(b"bdfh") {
                assert_eq!(key.as_slice(), &[*expected]);
                assert_eq!(value.as_u64(), Ok(u64::from(*expected - b'a' + 1)));
            }
            Ok(())
        });
        assert_eq!(hidden.len(), 0);
        assert_eq!(snapshot.get(id, b"b").unwrap().unwrap().as_u64(), Ok(2));
        assert_eq!(disk.durable_image().unwrap(), image);
    }
}
