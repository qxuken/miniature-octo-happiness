#[path = "../../../tests/support/allocator.rs"]
pub mod allocator;
use allocator::TestAllocator;
use std::sync::Arc;
use weekend_db_typed::engine as allocator_engine;
use weekend_db_typed::{
    Error, Model, Presence, Result, Store, Table,
    engine::{self, storage::MemoryStore},
};

#[derive(Model, Debug, PartialEq)]
#[weekend(type_id = 100, version = 1)]
struct OldTask {
    #[weekend(id = 1, unique)]
    slug: String,
    #[weekend(id = 2)]
    title: String,
    #[weekend(id = 3)]
    done: bool,
}
#[derive(Model, Debug, PartialEq)]
#[weekend(type_id = 100, version = 2)]
struct Task {
    #[weekend(id = 1, unique)]
    slug: String,
    #[weekend(id = 2)]
    title: String,
    #[weekend(id = 3)]
    done: bool,
    #[weekend(id=4,default=Vec::new())]
    tags: Vec<String>,
    #[weekend(id = 5)]
    note: Option<String>,
    #[weekend(id = 6, default = 0)]
    priority: u8,
    #[weekend(id = 7)]
    detail: Presence<String>,
}
fn old(slug: &str) -> OldTask {
    OldTask {
        slug: slug.into(),
        title: "Read docs".into(),
        done: false,
    }
}

#[test]
fn typed_crud_lookup_unknown_fields_history_restore_and_reopen() -> Result<()> {
    let backend = MemoryStore::new()?;
    let mut store = Store::create_on(backend.clone(), [1; 16], engine::Limits::default())?;
    let legacy = store.table::<OldTask>("tasks")?;
    store.write(|w| {
        w.insert(&legacy, 1, &old("first"))?;
        w.insert(&legacy, 2, &old("second"))
    })?;
    let old_id = store.checkpoint()?;
    let tasks = store.table::<Task>("tasks")?;
    assert_eq!(store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().priority))?, 0);
    assert_eq!(
        store.write(|w| w.update(&tasks, 1, |t| {
            t.done = true;
            Ok(())
        })),
        Err(Error::MigrationRequired)
    );
    assert_eq!(
        store.write(|w| w.migrate(&tasks, |_, task| {
            task.priority = 2;
            task.tags.push("reading".into());
            Ok(())
        }))?,
        2
    );
    store.write(|w| {
        w.update(&tasks, 1, |t| {
            t.note = Some("future field".into());
            t.detail = Presence::Null;
            Ok(())
        })
    })?;
    let v2_id = store.checkpoint()?;
    // An older Rust model patches known fields of a v2 envelope.
    store.write(|w| {
        w.update(&legacy, 1, |t| {
            t.title = "Read carefully".into();
            t.slug = "renamed".into();
            Ok(())
        })
    })?;
    store.read(|r| {
        assert!(r.find(&tasks, Task::SLUG, &"first".to_owned())?.is_none());
        let task = r.find(&tasks, Task::SLUG, &"renamed".to_owned())?.unwrap();
        assert_eq!(task.version(), 2);
        assert_eq!(task.note.as_deref(), Some("future field"));
        assert_eq!(task.tags, vec!["reading"]);
        assert_eq!(task.detail, Presence::Null);
        Ok(())
    })?;
    store.restore_table(&tasks, v2_id)?;
    assert!(
        store
            .read(|r| r.find(&tasks, Task::SLUG, "first"))?
            .is_some()
    );
    store.restore_table(&tasks, old_id)?;
    assert_eq!(store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().version()))?, 1);
    assert_eq!(store.write(|w| w.migrate(&tasks, |_, _| Ok(())))?, 2);
    drop(store);
    let mut store = Store::open_on(backend, engine::Limits::default())?;
    let tasks = store.table::<Task>("tasks")?;
    assert_eq!(store.read(|r| Ok(r.list(&tasks)?.len()))?, 2);
    assert_eq!(
        store.read_retained(v2_id, |r| Ok(r.get(&tasks, 1)?.unwrap().note.clone()))?,
        Some("future field".into())
    );
    Ok(())
}

#[test]
fn ignored_write_errors_and_caught_panics_abort_every_preceding_change() -> Result<()> {
    let mut store = Store::memory()?;
    let tasks = store.table::<OldTask>("tasks")?;
    store.write(|w| {
        w.insert(&tasks, 1, &old("a"))?;
        w.insert(&tasks, 2, &old("b"))
    })?;
    let error = store.write(|w| {
        w.update(&tasks, 1, |t| {
            t.title = "must roll back".into();
            Ok(())
        })?;
        assert_eq!(
            w.update(&tasks, 2, |t| {
                t.slug = "a".into();
                Ok(())
            }),
            Err(Error::UniqueViolation(1))
        );
        Ok(())
    });
    assert_eq!(error, Err(Error::Engine(engine::Error::Closed)));
    let error = store.write(|w| {
        w.update(&tasks, 1, |t| {
            t.title = "also rolls back".into();
            Ok(())
        })?;
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            w.update(&tasks, 2, |_| panic!("intentional callback panic"))
        }));
        assert!(panic.is_err());
        Ok(())
    });
    assert_eq!(error, Err(Error::Engine(engine::Error::Closed)));
    assert_eq!(
        store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().title.clone()))?,
        "Read docs"
    );
    assert!(
        store
            .read(|r| r.find(&tasks, OldTask::SLUG, "b"))?
            .is_some()
    );
    Ok(())
}

#[test]
fn overlapping_transactions_conflict_and_unique_claims_never_diverge() -> Result<()> {
    use std::{sync::Barrier, thread};
    let mut store = Store::memory()?;
    let tasks = store.table::<OldTask>("tasks")?;
    let ready = Barrier::new(2);
    let results = thread::scope(|s| {
        let workers: Vec<_> = (1..=2)
            .map(|id| {
                s.spawn({
                    let (store, tasks, ready) = (&store, &tasks, &ready);
                    move || {
                        store.write(|w| {
                            w.insert(tasks, id, &old("one-owner"))?;
                            ready.wait();
                            Ok(())
                        })
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| **r == Err(Error::Engine(engine::Error::Conflict)))
            .count(),
        1
    );
    store.read(|r| {
        assert_eq!(r.list(&tasks)?.len(), 1);
        assert!(r.find(&tasks, OldTask::SLUG, "one-owner")?.is_some());
        Ok(())
    })?;
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 200, version = 1)]
struct Years {
    #[weekend(id = 1, unique)]
    name: String,
    #[weekend(id = 2)]
    years: u64,
}
#[derive(Model)]
#[weekend(type_id = 200, version = 2, reserved(2))]
struct Months {
    #[weekend(id = 1, unique)]
    name: String,
    #[weekend(id = 3, default = 0)]
    months: u64,
}
#[test]
fn semantic_migration_retires_ids_and_failure_rolls_back_every_record() -> Result<()> {
    let mut store = Store::memory()?;
    let old = store.table::<Years>("ages")?;
    store.write(|w| {
        w.insert(
            &old,
            1,
            &Years {
                name: "a".into(),
                years: 25,
            },
        )?;
        w.insert(
            &old,
            2,
            &Years {
                name: "b".into(),
                years: u64::MAX,
            },
        )
    })?;
    let new = store.table::<Months>("ages")?;
    let migrate = |record: &weekend_db_typed::Record, months: &mut Months| -> Result<()> {
        months.months = record
            .field(2)?
            .unwrap()
            .as_u64()?
            .checked_mul(12)
            .ok_or(Error::Schema(engine::schema::Error::MigrationOverflow))?;
        Ok(())
    };
    assert_eq!(
        store.write(|w| w.migrate(&new, migrate)),
        Err(Error::Schema(engine::schema::Error::MigrationOverflow))
    );
    assert_eq!(store.read(|r| Ok(r.get(&old, 1)?.unwrap().version()))?, 1);
    store.write(|w| {
        w.update(&old, 2, |v| {
            v.years = 30;
            Ok(())
        })
    })?;
    assert_eq!(store.write(|w| w.migrate(&new, migrate))?, 2);
    store.read(|r| {
        let row = r.find(&new, Months::NAME, "a")?.unwrap();
        assert_eq!(row.months, 300);
        assert!(row.record().field(2)?.is_none());
        Ok(())
    })?;
    Ok(())
}

#[test]
fn prospective_known_id_collision_is_never_silently_overwritten() -> Result<()> {
    let mut store = Store::memory()?;
    let old = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&old, 1, &old_task()))?;
    let record = store.read(|r| Ok(r.get(&old, 1)?.unwrap().record().clone()))?;
    let raw = record.set(6, &store.database().bytes(b"future-but-different")?)?;
    let mut tx = store.database().begin();
    tx.put(old.collection(), &1u64.to_le_bytes(), raw.as_value())?;
    tx.commit()?;
    drop(tx);
    let table = store.table::<Task>("tasks")?;
    assert_eq!(
        store.write(|w| w.migrate(&table, |_, _| Ok(()))),
        Err(Error::Schema(engine::schema::Error::MigrationCollision))
    );
    assert_eq!(
        store.read(|r| Ok(r
            .get(&old, 1)?
            .unwrap()
            .record()
            .field(6)?
            .unwrap()
            .as_bytes()?
            .to_vec()))?,
        b"future-but-different"
    );
    Ok(())
}
fn old_task() -> OldTask {
    old("task")
}

#[derive(Model)]
#[weekend(type_id = 300, version = 1)]
struct DefaultsV1 {
    #[weekend(id=1,default=Some("old".to_owned()))]
    note: Option<String>,
    #[weekend(id = 2)]
    detail: Presence<String>,
    #[weekend(id = 3)]
    number: u8,
}
#[derive(Model)]
#[weekend(type_id = 300, version = 2)]
struct DefaultsV2 {
    #[weekend(id=1,default=Some("new".to_owned()))]
    note: Option<String>,
    #[weekend(id = 2)]
    detail: Presence<String>,
    #[weekend(id = 3)]
    number: u8,
}
#[test]
fn defaults_belong_to_stored_schema_and_presence_range_and_envelope_survive() -> Result<()> {
    let mut store = Store::memory()?;
    let old = store.table::<DefaultsV1>("defaults")?;
    store.write(|w| {
        w.insert(
            &old,
            1,
            &DefaultsV1 {
                note: None,
                detail: Presence::Missing,
                number: 3,
            },
        )
    })?;
    let record = store.read(|r| Ok(r.get(&old, 1)?.unwrap().record().clone()))?;
    let raw = record
        .remove(1)?
        .as_value()
        .map_set(b"extension", &store.database().bytes(b"keep")?)?;
    let mut tx = store.database().begin();
    tx.put(old.collection(), &1u64.to_le_bytes(), &raw)?;
    tx.commit()?;
    drop(tx);
    let new = store.table::<DefaultsV2>("defaults")?;
    store.read(|r| {
        let row = r.get(&new, 1)?.unwrap();
        assert_eq!(row.note.as_deref(), Some("old"));
        assert_eq!(row.detail, Presence::Missing);
        assert_eq!(row.number, 3);
        Ok(())
    })?;
    store.write(|w| w.migrate(&new, |_, _| Ok(())))?;
    store.write(|w| {
        w.update(&new, 1, |v| {
            v.detail = Presence::Null;
            Ok(())
        })
    })?;
    store.read(|r| {
        let row = r.get(&new, 1)?.unwrap();
        assert_eq!(row.detail, Presence::Null);
        assert_eq!(
            row.record()
                .as_value()
                .map_get(b"extension")?
                .unwrap()
                .as_bytes()?,
            b"keep"
        );
        Ok(())
    })?;
    let record = store.read(|r| {
        Ok(r.get(&new, 1)?
            .unwrap()
            .record()
            .set(3, &store.database().unsigned(256)?)?)
    })?;
    let mut tx = store.database().begin();
    tx.put(new.collection(), &1u64.to_le_bytes(), record.as_value())?;
    tx.commit()?;
    drop(tx);
    assert!(matches!(
        store.read(|r| r.get(&new, 1)),
        Err(Error::InvalidField { id: 3, .. })
    ));
    Ok(())
}

#[test]
fn metadata_validation_context_safety_compaction_and_inconsistent_index_detection() -> Result<()> {
    let store_bytes = MemoryStore::new()?;
    let mut store = Store::create_on(store_bytes, [7; 16], engine::Limits::default())?;
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&table, 1, &old("a")))?;
    assert!(matches!(
        store.read(|r| r.find(&table, weekend_db_typed::Index::<OldTask, u64>::new(1), &42)),
        Err(Error::InvalidField { id: 1, .. })
    ));
    assert!(matches!(
        store.table::<Years>("tasks"),
        Err(Error::TypeMismatch)
    ));
    let checkpoint = store.checkpoint()?;
    let target = MemoryStore::new()?;
    store.compact_to(target.clone())?;
    let mut copy = Store::open_on(target, engine::Limits::default())?;
    assert!(matches!(
        copy.read(|r| r.get(&table, 1)),
        Err(Error::Engine(engine::Error::ForeignStore))
    ));
    let copied = copy.table::<OldTask>("tasks")?;
    assert!(
        copy.read_retained(checkpoint, |r| r.find(&copied, OldTask::SLUG, "a"))?
            .is_some()
    );
    let mut tx = copy.database().begin();
    tx.delete(copied.collection(), &1u64.to_le_bytes())?;
    tx.commit()?;
    drop(tx);
    assert!(matches!(
        copy.read(|r| r.find(&copied, OldTask::SLUG, "a")),
        Err(Error::IndexInconsistent)
    ));
    assert_eq!(
        copy.write(|w| w.insert(&copied, 1, &old("a"))),
        Err(Error::IndexInconsistent)
    );
    Ok(())
}

#[test]
fn callbacks_execute_once_and_schema_reads_are_conflict_dependencies() -> Result<()> {
    let mut store = Store::memory()?;
    let tasks = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&tasks, 1, &old("a")))?;
    let mut calls = 0;
    let result = store.write(|w| {
        calls += 1;
        w.update(&tasks, 1, |t| {
            t.done = true;
            Ok(())
        })?;
        let db = store.database();
        let mut inner = db.begin();
        let key = engine::schema::descriptor_key(100, 1);
        let schema = inner.get(db.collection_id(2), &key)?.unwrap();
        inner.put(db.collection_id(2), &key, &schema)?;
        inner.commit()?;
        Ok(())
    });
    assert_eq!(result, Err(Error::Engine(engine::Error::Conflict)));
    assert_eq!(calls, 1);
    assert!(!store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().done))?);
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 401, version = 1)]
struct RawPresence {
    #[weekend(id=1,default=Presence::Value("fallback".to_owned()))]
    value: Presence<String>,
}
#[test]
fn presence_keeps_missing_even_when_the_descriptor_supplies_a_default() -> Result<()> {
    let mut store = Store::memory()?;
    let table = store.table::<RawPresence>("presence")?;
    store.write(|w| {
        w.insert(
            &table,
            1,
            &RawPresence {
                value: Presence::Missing,
            },
        )
    })?;
    store.read(|r| {
        let doc = r.get(&table, 1)?.unwrap();
        assert_eq!(doc.value, Presence::Missing);
        assert_eq!(
            doc.schema()
                .read_field(doc.record(), 1)?
                .unwrap()
                .as_bytes()?,
            b"fallback"
        );
        Ok(())
    })?;
    store.write(|w| w.update(&table, 1, |_| Ok(())))?;
    assert!(store.read(|r| Ok(r.get(&table, 1)?.unwrap().record().field(1)?.is_none()))?);
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 402, version = 1)]
struct ShadowingNames {
    #[weekend(id = 8)]
    version: u64,
    #[weekend(id = 9)]
    type_id: u64,
}
#[test]
fn generated_field_constants_never_shadow_model_identity_in_expansions() -> Result<()> {
    let mut store = Store::memory()?;
    let table = store.table::<ShadowingNames>("shadow")?;
    store.write(|w| {
        w.insert(
            &table,
            1,
            &ShadowingNames {
                version: 50,
                type_id: 60,
            },
        )
    })?;
    store.read(|r| {
        let row = r.get(&table, 1)?.unwrap();
        assert_eq!(row.version, 50);
        assert_eq!(row.type_id, 60);
        assert_eq!(row.version(), 1);
        Ok(())
    })?;
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 435, version = 1, reserved(9, 4))]
struct DescriptorGolden {
    #[weekend(id = 3, unique, name = "code-v1")]
    code: u64,
    #[weekend(id = 7)]
    comment: Option<String>,
    #[weekend(id = 1, default = 7)]
    priority: u8,
}

#[test]
fn emitted_model_schema_matches_the_golden_descriptor_after_reopen() -> Result<()> {
    use engine::storage::SimulatedDisk;

    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [43; 16], engine::Limits::default())?;
    store.table::<DescriptorGolden>("descriptor")?;
    let db = store.database();
    let mut fields = db.map()?;
    for (id, name, kind, required, nullable, default) in [
        (1u64, "priority", 3, true, false, Some(7)),
        (3, "code-v1", 3, true, false, None),
        (7, "comment", 5, false, true, None),
    ] {
        let mut field = db
            .map()?
            .map_set(b"name", &db.bytes(name.as_bytes())?)?
            .map_set(b"kind", &db.unsigned(kind)?)?
            .map_set(b"required", &db.boolean(required)?)?
            .map_set(b"nullable", &db.boolean(nullable)?)?;
        if let Some(default) = default {
            field = field.map_set(b"default", &db.unsigned(default)?)?;
        }
        fields = fields.map_set(&id.to_le_bytes(), &field)?;
    }
    let reserved = db
        .list()?
        .list_push(&db.unsigned(9)?)?
        .list_push(&db.unsigned(4)?)?;
    let expected = db
        .map()?
        .map_set(b"type", &db.unsigned(435)?)?
        .map_set(b"version", &db.unsigned(1)?)?
        .map_set(b"fields", &fields)?
        .map_set(b"reserved", &reserved)?;
    assert_eq!(DescriptorGolden::schema(db)?.as_value(), &expected);
    assert_eq!(DescriptorGolden::UNIQUE_FIELDS, &[3]);
    assert_eq!(DescriptorGolden::CODE.id(), 3);
    assert_eq!(DescriptorGolden::COMMENT, 7);
    assert_eq!(DescriptorGolden::PRIORITY, 1);
    let mut key = [0; 16];
    key[..8].copy_from_slice(&435u64.to_le_bytes());
    key[8..].copy_from_slice(&1u64.to_le_bytes());
    drop(store);

    let reopened = Store::open_on(disk, engine::Limits::default())?;
    let db = reopened.database();
    assert_eq!(
        db.snapshot().get(db.collection_id(2), &key)?,
        Some(expected)
    );
    Ok(())
}

#[test]
fn every_core_allocation_failure_aborts_primary_and_index_updates() -> Result<()> {
    let mut succeeded = false;
    for budget in 0..1024 {
        let allocator = Arc::new(TestAllocator::default());
        let mut store = Store::initialize(engine::Database::with_options(allocator.options())?)?;
        let table = store.table::<OldTask>("tasks")?;
        store.write(|w| {
            w.insert(&table, 1, &old("a"))?;
            w.insert(&table, 2, &old("b"))
        })?;
        let retained = store.checkpoint()?;
        let db = store.database();
        let indexes = db.collection_id(3);
        let before = db.snapshot();
        let primary_before = before.scan(table.collection())?;
        let indexes_before = before.scan(indexes)?;
        let (result, actual) = allocator.count_with_refusal(budget, || {
            store.write(|w| {
                w.update(&table, 1, |t| {
                    t.title = "new title".into();
                    Ok(())
                })?;
                w.update(&table, 2, |t| {
                    t.slug = "new-slug".into();
                    Ok(())
                })
            })
        });
        assert_eq!(result.is_err(), actual > budget);
        let pinned = db.retained_snapshot(retained)?;
        assert_eq!(pinned.scan(table.collection())?, primary_before);
        assert_eq!(pinned.scan(indexes)?, indexes_before);
        let current = db.snapshot();
        if result.is_ok() {
            assert!(budget > 0);
            assert_eq!(current.revision(), before.revision() + 1);
            store.read(|r| {
                assert_eq!(r.get(&table, 1)?.unwrap().title, "new title");
                assert_eq!(r.find(&table, OldTask::SLUG, "new-slug")?.unwrap().id(), 2);
                assert!(r.find(&table, OldTask::SLUG, "b")?.is_none());
                assert!(r.check_indexes(&table)?.is_consistent());
                Ok(())
            })?;
            succeeded = true;
            break;
        }
        assert_eq!(
            result,
            Err(Error::Engine(engine::Error::OutOfMemory)),
            "budget={budget}"
        );
        assert_eq!(current.revision(), before.revision());
        assert_eq!(current.scan(table.collection())?, primary_before);
        assert_eq!(current.scan(indexes)?, indexes_before);
        store.read(|r| {
            assert_eq!(r.get(&table, 1)?.unwrap().title, "Read docs");
            assert!(r.find(&table, OldTask::SLUG, "b")?.is_some());
            assert!(r.find(&table, OldTask::SLUG, "new-slug")?.is_none());
            Ok(())
        })?;
    }
    assert!(succeeded);
    Ok(())
}

#[test]
fn storage_faults_reopen_complete_primary_index_and_retained_states() -> Result<()> {
    use engine::storage::{Crash, Fault, IoKind, SimulatedDisk};
    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [8; 16], engine::Limits::default())?;
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&table, 1, &old("original")))?;
    let snapshot = store.checkpoint()?;
    drop(store);
    let image = disk.durable_image()?;
    let prepare = |disk: SimulatedDisk| -> Result<(Store, weekend_db_typed::Table<OldTask>)> {
        let mut s = Store::open_on(disk, engine::Limits::default())?;
        let t = s.table::<OldTask>("tasks")?;
        Ok((s, t))
    };
    let (store, table) = prepare(disk.clone())?;
    disk.arm(usize::MAX, Fault::Error);
    store.write(|w| {
        w.update(&table, 1, |t| {
            t.slug = "changed".into();
            t.title = "Changed".into();
            Ok(())
        })
    })?;
    let trace = disk.trace()?;
    drop(store);
    for (step, event) in trace.iter().enumerate() {
        let disk = SimulatedDisk::from_image(&image)?;
        let (store, table) = prepare(disk.clone())?;
        disk.arm(
            step,
            match event.kind {
                IoKind::Sync => Fault::SyncError(Crash::PersistAll),
                IoKind::Write => Fault::Tear {
                    prefix: 1,
                    durable: true,
                },
                _ => Fault::Error,
            },
        );
        assert!(
            store
                .write(|w| w.update(&table, 1, |t| {
                    t.slug = "changed".into();
                    t.title = "Changed".into();
                    Ok(())
                }))
                .is_err()
        );
        drop(store);
        disk.crash(Crash::PersistAll)?;
        let (store, table) = prepare(disk)?;
        store.read(|r| {
            let doc = r.get(&table, 1)?.unwrap();
            let changed = doc.slug == "changed";
            assert_eq!(doc.title, if changed { "Changed" } else { "Read docs" });
            assert_eq!(r.find(&table, OldTask::SLUG, "changed")?.is_some(), changed);
            assert_eq!(
                r.find(&table, OldTask::SLUG, "original")?.is_some(),
                !changed
            );
            Ok(())
        })?;
        store.read_retained(snapshot, |r| {
            assert_eq!(r.get(&table, 1)?.unwrap().slug, "original");
            assert!(r.find(&table, OldTask::SLUG, "original")?.is_some());
            Ok(())
        })?;
    }
    Ok(())
}

struct CannotAllocate;
impl weekend_db_typed::FieldValue for CannotAllocate {
    const KIND: engine::Kind = engine::Kind::Unsigned;
    fn encode(&self, db: &engine::Database) -> Result<engine::Value> {
        Ok(db.unsigned(1)?)
    }
    fn decode(_: &engine::Value) -> std::result::Result<Self, weekend_db_typed::DecodeError> {
        Err(weekend_db_typed::DecodeError::OutOfMemory)
    }
}
#[derive(Model)]
#[weekend(type_id = 900, version = 1)]
struct AllocationFailure {
    #[weekend(id = 1)]
    value: CannotAllocate,
}
#[test]
fn custom_decoder_resource_failure_is_preserved_and_aborts_earlier_writes() -> Result<()> {
    let mut store = Store::memory()?;
    let tasks = store.table::<OldTask>("tasks")?;
    let bad = store.table::<AllocationFailure>("bad")?;
    store.write(|w| {
        w.insert(&tasks, 1, &old("a"))?;
        w.insert(
            &bad,
            1,
            &AllocationFailure {
                value: CannotAllocate,
            },
        )
    })?;
    let result = store.write(|w| {
        w.update(&tasks, 1, |t| {
            t.done = true;
            Ok(())
        })?;
        assert!(matches!(
            w.get(&bad, 1),
            Err(Error::Engine(engine::Error::OutOfMemory))
        ));
        Ok(())
    });
    assert_eq!(result, Err(Error::Engine(engine::Error::Closed)));
    assert!(!store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().done))?);
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 901, version = 1)]
struct Scalars {
    #[weekend(id = 1, unique)]
    flag: bool,
    #[weekend(id = 2, unique)]
    signed: i8,
    #[weekend(id = 3, unique)]
    counter: u32,
    #[weekend(id = 4, unique)]
    float: f64,
    #[weekend(id = 5, unique)]
    payload: weekend_db_typed::Bytes,
    #[weekend(id = 6)]
    nested: Vec<Option<String>>,
}
#[test]
fn scalar_boundaries_binary_lookup_and_float_bit_identity_roundtrip() -> Result<()> {
    use weekend_db_typed::Bytes;
    let backend = MemoryStore::new()?;
    let mut store = Store::create_on(backend.clone(), [91; 16], engine::Limits::default())?;
    let table = store.table::<Scalars>("scalars")?;
    let bits = 0x7ff8_0000_0000_0042;
    store.write(|w| {
        w.insert(
            &table,
            1,
            &Scalars {
                flag: true,
                signed: i8::MIN,
                counter: u32::MAX,
                float: f64::from_bits(bits),
                payload: Bytes(vec![0, 255, 1]),
                nested: vec![Some("café".into()), None],
            },
        )
    })?;
    // Read the physical keys without going through either typed key encoder.
    let db = store.database();
    let snapshot = db.snapshot();
    let index = db.collection_id(3);
    let signed = i64::from(i8::MIN).to_le_bytes();
    let counter = u64::from(u32::MAX).to_le_bytes();
    let nan = bits.to_le_bytes();
    let claims: [(u64, u8, &[u8]); 5] = [
        (1, 1, &[1]),
        (2, 2, &signed),
        (3, 3, &counter),
        (4, 4, &nan),
        (5, 5, &[0, 255, 1]),
    ];
    assert_eq!(snapshot.count(index)?, claims.len());
    for (field, tag, payload) in claims {
        let mut key = table.collection().as_u64().to_le_bytes().to_vec();
        key.extend_from_slice(&field.to_le_bytes());
        key.push(tag);
        key.extend_from_slice(payload);
        assert_eq!(snapshot.get(index, &key)?.unwrap().as_u64()?, 1);
    }
    store.read(|r| {
        let row = r
            .find(&table, Scalars::PAYLOAD, [0, 255, 1].as_slice())?
            .unwrap();
        assert!(row.flag);
        assert_eq!(row.signed, i8::MIN);
        assert_eq!(row.counter, u32::MAX);
        assert_eq!(row.float.to_bits(), bits);
        assert_eq!(row.nested, vec![Some("café".into()), None]);
        assert!(
            r.find(&table, Scalars::FLOAT, &f64::from_bits(bits))?
                .is_some()
        );
        assert!(
            r.find(&table, Scalars::FLOAT, &f64::from_bits(bits + 1))?
                .is_none()
        );
        Ok(())
    })?;
    store.write(|w| {
        w.insert(
            &table,
            2,
            &Scalars {
                flag: false,
                signed: i8::MAX,
                counter: 0,
                float: 0.0,
                payload: Bytes(b"other".to_vec()),
                nested: vec![],
            },
        )
    })?;
    store.read(|r| {
        assert_eq!(r.find(&table, Scalars::FLAG, &true)?.unwrap().id(), 1);
        assert_eq!(r.find(&table, Scalars::FLAG, &false)?.unwrap().id(), 2);
        assert_eq!(r.find(&table, Scalars::SIGNED, &i8::MIN)?.unwrap().id(), 1);
        assert_eq!(r.find(&table, Scalars::SIGNED, &i8::MAX)?.unwrap().id(), 2);
        assert_eq!(
            r.find(&table, Scalars::COUNTER, &u32::MAX)?.unwrap().id(),
            1
        );
        assert_eq!(r.find(&table, Scalars::COUNTER, &0u32)?.unwrap().id(), 2);
        assert!(r.find(&table, Scalars::SIGNED, &0i8)?.is_none());
        assert!(r.find(&table, Scalars::COUNTER, &1u32)?.is_none());
        let report = r.check_indexes(&table)?;
        assert_eq!(report.records, 2);
        assert_eq!(report.expected_entries, 10);
        assert_eq!(report.stored_entries, 10);
        assert!(report.is_consistent());
        Ok(())
    })?;
    // Independent current private layout: collection LE64, field LE64,
    // literal kind tag, then bool byte or signed/unsigned/float LE64 payload.
    // Do not call the runtime index encoder or derive its tags from Kind.
    let db = store.database();
    let mut expected = Vec::new();
    for (field, tag, bytes, owner) in [
        (1u64, 1, vec![1], 1u64),
        (1, 1, vec![0], 2),
        (2, 2, i64::from(i8::MIN).to_le_bytes().to_vec(), 1),
        (2, 2, i64::from(i8::MAX).to_le_bytes().to_vec(), 2),
        (3, 3, u64::from(u32::MAX).to_le_bytes().to_vec(), 1),
        (3, 3, 0u64.to_le_bytes().to_vec(), 2),
        (4, 4, bits.to_le_bytes().to_vec(), 1),
        (4, 4, 0u64.to_le_bytes().to_vec(), 2),
        (5, 5, vec![0, 255, 1], 1),
        (5, 5, b"other".to_vec(), 2),
    ] {
        let mut key = table.collection().as_u64().to_le_bytes().to_vec();
        key.extend_from_slice(&field.to_le_bytes());
        key.push(tag);
        key.extend_from_slice(&bytes);
        expected.push((key, owner));
    }
    expected.sort_unstable();
    let actual: engine::Result<Vec<_>> = db
        .snapshot()
        .scan(db.collection_id(3))?
        .into_iter()
        .map(|(key, value)| Ok((key, value.as_u64()?)))
        .collect();
    assert_eq!(actual?, expected);
    let retained = store.checkpoint()?;
    let revision = db.snapshot().revision();
    let mut before = Vec::new();
    for id in [1, 2, 3, table.collection().as_u64()] {
        before.push((id, db.snapshot().scan(db.collection_id(id))?));
    }
    for field in 1..=3 {
        let result = store.write(|w| {
            w.update(&table, 1, |row| {
                row.nested.push(None);
                Ok(())
            })?;
            // Only the selected field collides; every other unique field stays
            // distinct, so an earlier unique check cannot mask this arm.
            assert_eq!(
                w.update(&table, 2, |row| {
                    match field {
                        1 => row.flag = true,
                        2 => row.signed = i8::MIN,
                        _ => row.counter = u32::MAX,
                    }
                    Ok(())
                }),
                Err(Error::UniqueViolation(field))
            );
            Ok(())
        });
        assert_eq!(result, Err(Error::Engine(engine::Error::Closed)));
        assert_eq!(db.snapshot().revision(), revision);
        for (id, rows) in &before {
            assert_eq!(&db.snapshot().scan(db.collection_id(*id))?, rows);
            assert_eq!(
                &db.retained_snapshot(retained)?
                    .scan(db.collection_id(*id))?,
                rows
            );
        }
    }
    store.write(|w| {
        w.update(&table, 1, |v| {
            v.float = -0.0;
            Ok(())
        })
    })?;
    let current_primary = db.snapshot().scan(table.collection())?;
    let current_indexes = db.snapshot().scan(db.collection_id(3))?;
    drop(store);
    let mut store = Store::open_on(backend, engine::Limits::default())?;
    let table = store.table::<Scalars>("scalars")?;
    let db = store.database();
    assert_eq!(db.snapshot().scan(table.collection())?, current_primary);
    assert_eq!(db.snapshot().scan(db.collection_id(3))?, current_indexes);
    store.read(|r| {
        assert_eq!(r.find(&table, Scalars::FLAG, &true)?.unwrap().id(), 1);
        assert_eq!(r.find(&table, Scalars::FLAG, &false)?.unwrap().id(), 2);
        assert_eq!(r.find(&table, Scalars::SIGNED, &i8::MIN)?.unwrap().id(), 1);
        assert_eq!(r.find(&table, Scalars::SIGNED, &i8::MAX)?.unwrap().id(), 2);
        assert_eq!(
            r.find(&table, Scalars::COUNTER, &u32::MAX)?.unwrap().id(),
            1
        );
        assert_eq!(r.find(&table, Scalars::COUNTER, &0u32)?.unwrap().id(), 2);
        let row = r.find(&table, Scalars::FLOAT, &-0.0)?.unwrap();
        assert_eq!(row.id(), 1);
        assert_eq!(row.float.to_bits(), (-0.0f64).to_bits());
        assert_eq!(r.find(&table, Scalars::FLOAT, &0.0)?.unwrap().id(), 2);
        assert!(
            r.find(&table, Scalars::FLOAT, &f64::from_bits(bits))?
                .is_none()
        );
        assert!(r.check_indexes(&table)?.is_consistent());
        Ok(())
    })?;
    store.read_retained(retained, |r| {
        let row = r
            .find(&table, Scalars::FLOAT, &f64::from_bits(bits))?
            .unwrap();
        assert_eq!(row.id(), 1);
        assert_eq!(row.float.to_bits(), bits);
        assert!(r.find(&table, Scalars::FLOAT, &-0.0)?.is_none());
        assert!(r.check_indexes(&table)?.is_consistent());
        Ok(())
    })?;
    for (id, rows) in before {
        assert_eq!(
            db.retained_snapshot(retained)?.scan(db.collection_id(id))?,
            rows
        );
    }
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 700, version = 1)]
struct UniqueDefaultV1 {
    #[weekend(id=1,unique,default=Presence::Value("old-default".to_owned()))]
    value: Presence<String>,
}
#[derive(Model)]
#[weekend(type_id = 700, version = 2)]
struct UniqueDefaultV2 {
    #[weekend(id=1,unique,default=Presence::Value("new-default".to_owned()))]
    value: Presence<String>,
}

#[test]
fn missing_unique_defaults_remain_unindexed_through_crud_history_and_reopen() -> Result<()> {
    let bytes = MemoryStore::new()?;
    let mut store = Store::create_on(bytes.clone(), [70; 16], engine::Limits::default())?;
    let table = store.table::<UniqueDefaultV1>("unique-defaults")?;
    let query = Presence::Value("old-default".to_owned());
    store.write(|w| {
        w.insert(
            &table,
            1,
            &UniqueDefaultV1 {
                value: Presence::Missing,
            },
        )?;
        w.insert(
            &table,
            2,
            &UniqueDefaultV1 {
                value: Presence::Missing,
            },
        )?;
        w.insert(
            &table,
            3,
            &UniqueDefaultV1 {
                value: Presence::Null,
            },
        )?;
        w.insert(
            &table,
            4,
            &UniqueDefaultV1 {
                value: Presence::Null,
            },
        )?;
        assert!(w.find(&table, UniqueDefaultV1::VALUE, &query)?.is_none());
        Ok(())
    })?;
    store.read(|r| {
        let doc = r.get(&table, 1)?.unwrap();
        assert_eq!(doc.value, Presence::Missing);
        assert!(doc.record().field(1)?.is_none());
        assert_eq!(
            doc.schema()
                .read_field(doc.record(), 1)?
                .unwrap()
                .as_bytes()?,
            b"old-default"
        );
        assert!(r.find(&table, UniqueDefaultV1::VALUE, &query)?.is_none());
        Ok(())
    })?;
    let missing = store.checkpoint()?;
    store.write(|w| {
        w.update(&table, 1, |row| {
            row.value = query.clone();
            Ok(())
        })
    })?;
    assert_eq!(
        store.read(|r| Ok(r
            .find(&table, UniqueDefaultV1::VALUE, &query)?
            .unwrap()
            .id()))?,
        1
    );
    assert_eq!(
        store.write(|w| w.update(&table, 2, |row| {
            row.value = query.clone();
            Ok(())
        })),
        Err(Error::UniqueViolation(1))
    );
    assert_eq!(
        store.read(|r| Ok(r.get(&table, 2)?.unwrap().value.clone()))?,
        Presence::Missing
    );
    let present = store.checkpoint()?;
    store.write(|w| {
        w.update(&table, 1, |row| {
            row.value = Presence::Missing;
            Ok(())
        })
    })?;
    store.write(|w| {
        w.update(&table, 2, |row| {
            row.value = query.clone();
            Ok(())
        })?;
        assert_eq!(
            w.find(&table, UniqueDefaultV1::VALUE, &query)?
                .unwrap()
                .id(),
            2
        );
        Ok(())
    })?;
    store.write(|w| {
        w.update(&table, 2, |row| {
            row.value = Presence::Null;
            Ok(())
        })
    })?;
    assert!(
        store
            .read(|r| r.find(&table, UniqueDefaultV1::VALUE, &query))?
            .is_none()
    );
    store.write(|w| {
        w.insert(
            &table,
            5,
            &UniqueDefaultV1 {
                value: query.clone(),
            },
        )?;
        w.delete(&table, 1)?; // Deleting absence must not remove another row's key.
        w.delete(&table, 4)?;
        assert_eq!(
            w.find(&table, UniqueDefaultV1::VALUE, &query)?
                .unwrap()
                .id(),
            5
        );
        Ok(())
    })?;
    store.restore_table(&table, missing)?;
    assert!(
        store
            .read(|r| r.find(&table, UniqueDefaultV1::VALUE, &query))?
            .is_none()
    );
    store.restore_table(&table, present)?;
    assert_eq!(
        store.read(|r| Ok(r
            .find(&table, UniqueDefaultV1::VALUE, &query)?
            .unwrap()
            .id()))?,
        1
    );
    drop(store);
    let mut store = Store::open_on(bytes, engine::Limits::default())?;
    let table = store.table::<UniqueDefaultV1>("unique-defaults")?;
    assert_eq!(
        store.read(|r| Ok(r
            .find(&table, UniqueDefaultV1::VALUE, &query)?
            .unwrap()
            .id()))?,
        1
    );
    assert!(
        store
            .read_retained(missing, |r| r.find(&table, UniqueDefaultV1::VALUE, &query))?
            .is_none()
    );
    let compact = MemoryStore::new()?;
    store.compact_to(compact.clone())?;
    let mut copy = Store::open_on(compact, engine::Limits::default())?;
    let copied = copy.table::<UniqueDefaultV1>("unique-defaults")?;
    assert_eq!(
        copy.read(|r| Ok(r
            .find(&copied, UniqueDefaultV1::VALUE, &query)?
            .unwrap()
            .id()))?,
        1
    );
    assert!(
        copy.read_retained(missing, |r| r.find(&copied, UniqueDefaultV1::VALUE, &query))?
            .is_none()
    );
    Ok(())
}

#[test]
fn migrating_missing_unique_fields_does_not_index_either_schema_default() -> Result<()> {
    let mut store = Store::memory()?;
    let old = store.table::<UniqueDefaultV1>("defaults")?;
    store.write(|w| {
        w.insert(
            &old,
            1,
            &UniqueDefaultV1 {
                value: Presence::Missing,
            },
        )?;
        w.insert(
            &old,
            2,
            &UniqueDefaultV1 {
                value: Presence::Missing,
            },
        )?;
        w.insert(
            &old,
            3,
            &UniqueDefaultV1 {
                value: Presence::Value("old-default".into()),
            },
        )
    })?;
    let history = store.checkpoint()?;
    let new = store.table::<UniqueDefaultV2>("defaults")?;
    assert_eq!(store.write(|w| w.migrate(&new, |_, _| Ok(())))?, 3);
    store.read(|r| {
        for id in [1, 2] {
            let doc = r.get(&new, id)?.unwrap();
            assert_eq!(doc.version(), 2);
            assert_eq!(doc.value, Presence::Missing);
            assert!(doc.record().field(1)?.is_none());
            assert_eq!(
                doc.schema()
                    .read_field(doc.record(), 1)?
                    .unwrap()
                    .as_bytes()?,
                b"new-default"
            );
        }
        assert!(
            r.find(
                &new,
                UniqueDefaultV2::VALUE,
                &Presence::Value("new-default".into())
            )?
            .is_none()
        );
        assert_eq!(
            r.find(
                &new,
                UniqueDefaultV2::VALUE,
                &Presence::Value("old-default".into())
            )?
            .unwrap()
            .id(),
            3
        );
        Ok(())
    })?;
    store.restore_table(&new, history)?;
    assert_eq!(store.read(|r| Ok(r.get(&new, 1)?.unwrap().version()))?, 1);
    assert_eq!(store.write(|w| w.migrate(&new, |_, _| Ok(())))?, 3);
    Ok(())
}

#[test]
fn stale_default_index_cannot_resolve_a_physically_missing_field() -> Result<()> {
    let mut store = Store::memory()?;
    let table = store.table::<UniqueDefaultV1>("defaults")?;
    let query = Presence::Value("old-default".to_owned());
    store.write(|w| {
        w.insert(
            &table,
            1,
            &UniqueDefaultV1 {
                value: query.clone(),
            },
        )
    })?;
    let raw = store.read(|r| Ok(r.get(&table, 1)?.unwrap().record().remove(1)?))?;
    // Simulate a default-derived index left by the previous experimental policy
    // (or raw writes that bypass typed index maintenance).
    let mut tx = store.database().begin();
    tx.put(table.collection(), &1u64.to_le_bytes(), raw.as_value())?;
    tx.commit()?;
    drop(tx);
    assert!(matches!(
        store.read(|r| r.find(&table, UniqueDefaultV1::VALUE, &query)),
        Err(Error::IndexInconsistent)
    ));
    assert!(matches!(
        store.write(|w| w.find(&table, UniqueDefaultV1::VALUE, &query)),
        Err(Error::IndexInconsistent)
    ));
    Ok(())
}

fn corrupt_index_key(records: u64, slug: &[u8]) -> Vec<u8> {
    let mut key = records.to_le_bytes().to_vec();
    key.extend_from_slice(&1u64.to_le_bytes());
    key.push(engine::Kind::Bytes as u8);
    key.extend_from_slice(slug);
    key
}

#[test]
fn registration_checks_write_capacity_before_creating_records() -> Result<()> {
    for max_writes in [1, 2] {
        let limits = engine::Limits {
            max_writes,
            ..Default::default()
        };
        let mut store = Store::create_on(MemoryStore::new()?, [27; 16], limits)?;
        let revision = store.database().snapshot().revision();
        let result = store.table::<OldTask>("tasks");
        if max_writes == 1 {
            assert_eq!(result.err(), Some(Error::Engine(engine::Error::Limit)));
            assert_eq!(store.database().snapshot().revision(), revision);
            assert_eq!(store.database().create_collection()?.as_u64(), 4);
        } else {
            let table = result?;
            assert_eq!(table.collection().as_u64(), 4);
            assert_eq!(store.read(|r| r.count(&table))?, 0);
            store.write(|w| {
                w.insert(&table, 1, &old("first"))?;
                assert_eq!(w.count(&table)?, 1);
                Ok(())
            })?;
            assert_eq!(store.read(|r| r.count(&table))?, 1);
        }
    }
    Ok(())
}

#[test]
fn restore_merges_both_tails_exchanges_claims_and_preserves_redo() -> Result<()> {
    let backend = MemoryStore::new()?;
    let limits = engine::Limits::default();
    let mut store = Store::create_on(backend.clone(), [25; 16], limits)?;
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| {
        for (id, slug) in [(1, "a"), (2, "b"), (4, "same"), (5, "stable"), (7, "tail")] {
            w.insert(&table, id, &old(slug))?;
        }
        Ok(())
    })?;
    let wanted = store.checkpoint()?;
    store.write(|w| {
        for id in [1, 2, 7] {
            w.delete(&table, id)?;
        }
        w.insert(&table, 1, &old("b"))?;
        w.insert(&table, 2, &old("a"))?;
        w.insert(&table, 3, &old("extra"))?;
        w.update(&table, 5, |row| {
            row.done = true;
            Ok(())
        })
    })?;
    let image = |s: &engine::Snapshot| -> Result<_> {
        Ok((
            s.scan(table.collection())?,
            s.scan(store.database().collection_id(3))?,
        ))
    };
    let before = store.database().snapshot();
    let current = image(&before)?;
    let desired = image(&store.database().retained_snapshot(wanted)?)?;
    let redo = store.restore_with_redo(&table, wanted)?;
    assert_eq!(
        store.database().snapshot().revision(),
        before.revision() + 1
    );
    assert_eq!(store.history()?, [wanted, redo]);
    assert_eq!(image(&store.database().snapshot())?, desired);
    assert_eq!(image(&store.database().retained_snapshot(redo)?)?, current);
    assert_eq!(image(&before)?, current);
    drop(before);
    drop(store);
    let mut reopened = Store::open_on(backend, limits)?;
    let tasks = reopened.table::<OldTask>("tasks")?;
    reopened.read(|r| {
        assert_eq!(r.find(&tasks, OldTask::SLUG, "a")?.unwrap().id(), 1);
        assert!(r.find(&tasks, OldTask::SLUG, "extra")?.is_none());
        assert!(r.check_indexes(&tasks)?.is_consistent());
        Ok(())
    })?;
    reopened.restore_table(&tasks, redo)?;
    assert_eq!(reopened.history()?, [wanted, redo]);
    let snapshot = reopened.database().snapshot();
    assert_eq!(snapshot.scan(tasks.collection())?, current.0);
    assert_eq!(
        snapshot.scan(reopened.database().collection_id(3))?,
        current.1
    );
    reopened.read(|r| {
        assert_eq!(r.find(&tasks, OldTask::SLUG, "a")?.unwrap().id(), 2);
        assert!(r.get(&tasks, 5)?.unwrap().done);
        assert!(r.check_indexes(&tasks)?.is_consistent());
        Ok(())
    })
}

#[test]
fn restore_spends_writes_only_on_the_difference() -> Result<()> {
    let limits = engine::Limits {
        max_writes: 4,
        ..Default::default()
    };
    let mut store = Store::create_on(MemoryStore::new()?, [26; 16], limits)?;
    let table = store.table::<OldTask>("tasks")?;
    for id in 1..=6 {
        store.write(|w| w.insert(&table, id, &old(&id.to_string())))?;
    }
    let checkpoint = store.checkpoint()?;
    store.write(|w| {
        w.update(&table, 2, |row| {
            row.done = true;
            Ok(())
        })
    })?;
    let db = store.database();
    let before = db.snapshot();
    assert_eq!(
        store.restore_with_redo(&table, checkpoint + 1),
        Err(Error::Engine(engine::Error::NotFound))
    );
    assert_eq!(db.snapshot().revision(), before.revision());
    let redo = store.restore_with_redo(&table, checkpoint)?;
    assert_eq!(
        db.snapshot().scan(table.collection())?,
        db.retained_snapshot(checkpoint)?.scan(table.collection())?
    );
    assert_eq!(
        db.retained_snapshot(redo)?.scan(table.collection())?,
        before.scan(table.collection())?
    );
    assert_eq!(
        db.snapshot().scan(db.collection_id(3))?,
        before.scan(db.collection_id(3))?
    );
    Ok(())
}

#[test]
fn restore_rejects_stale_malformed_and_conflicting_claims_without_publishing() -> Result<()> {
    for (slug, owner, expected) in [
        ("same", Some(99), Error::IndexInconsistent),
        ("now", None, Error::IndexInconsistent),
        ("wanted", None, Error::IndexInconsistent),
        ("wanted", Some(1), Error::IndexInconsistent),
        ("wanted", Some(99), Error::UniqueViolation(1)),
    ] {
        let mut store = Store::memory()?;
        let table = store.table::<OldTask>("tasks")?;
        store.write(|w| {
            w.insert(&table, 1, &old("wanted"))?;
            w.insert(&table, 2, &old("same"))
        })?;
        let checkpoint = store.checkpoint()?;
        store.write(|w| {
            w.update(&table, 1, |row| {
                row.slug = "now".into();
                Ok(())
            })
        })?;
        let db = store.database();
        let indexes = db.collection_id(3);
        let mut tx = db.begin();
        let key = corrupt_index_key(table.collection().as_u64(), slug.as_bytes());
        let value = match owner {
            Some(id) => db.unsigned(id)?,
            None => db.boolean(true)?,
        };
        tx.put(indexes, &key, &value)?;
        tx.commit()?;
        let before = db.snapshot();
        assert_eq!(
            store.restore_with_redo(&table, checkpoint),
            Err(expected.clone())
        );
        assert_eq!(store.restore_table(&table, checkpoint), Err(expected));
        let after = db.snapshot();
        assert_eq!(after.revision(), before.revision());
        for id in [table.collection(), indexes] {
            assert_eq!(after.scan(id)?, before.scan(id)?);
        }
        assert_eq!(store.history()?, [checkpoint]);
        store.read_retained(checkpoint, |r| {
            assert_eq!(r.find(&table, OldTask::SLUG, "wanted")?.unwrap().id(), 1);
            assert!(r.check_indexes(&table)?.is_consistent());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn replacing_unique_claim_rejects_conflicting_malformed_and_stale_owners() -> Result<()> {
    for (candidate, injected, expected) in [
        ("taken", None, Error::UniqueViolation(1)),
        ("next", Some(false), Error::IndexInconsistent),
        ("next", Some(true), Error::IndexInconsistent),
    ] {
        let mut store = Store::memory()?;
        let table = store.table::<OldTask>("tasks")?;
        store.write(|w| {
            w.insert(&table, 1, &old("original"))?;
            w.insert(&table, 2, &old("taken"))
        })?;
        let retained = store.checkpoint()?;
        let db = store.database();
        let indexes = db.collection_id(3);
        if let Some(same_owner) = injected {
            let key = corrupt_index_key(table.collection().as_u64(), candidate.as_bytes());
            let owner = if same_owner {
                db.unsigned(1)?
            } else {
                db.boolean(true)?
            };
            let mut tx = db.begin();
            tx.put(indexes, &key, &owner)?;
            tx.commit()?;
        }
        let before = db.snapshot();
        let revision = before.revision();
        let primary_before = before.scan(table.collection())?;
        let indexes_before = before.scan(indexes)?;
        let result = store.write(|w| {
            w.insert(&table, 3, &old("draft"))?;
            let change = w.update(&table, 1, |row| {
                row.slug = candidate.into();
                Ok(())
            });
            assert_eq!(change, Err(expected));
            Ok(())
        });
        assert_eq!(result, Err(Error::Engine(engine::Error::Closed)));
        let current = db.snapshot();
        assert_eq!(current.revision(), revision);
        assert_eq!(current.scan(table.collection())?, primary_before);
        assert_eq!(current.scan(indexes)?, indexes_before);
        store.read_retained(retained, |r| {
            assert_eq!(r.find(&table, OldTask::SLUG, "original")?.unwrap().id(), 1);
            assert_eq!(r.find(&table, OldTask::SLUG, "taken")?.unwrap().id(), 2);
            assert!(r.find(&table, OldTask::SLUG, "next")?.is_none());
            assert!(r.find(&table, OldTask::SLUG, "draft")?.is_none());
            assert!(r.check_indexes(&table)?.is_consistent());
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 434, version = 1)]
struct ClaimPair {
    #[weekend(id = 1, unique)]
    name: String,
    #[weekend(id = 2, unique)]
    code: u64,
}

#[test]
fn replacing_one_unique_claim_keeps_the_other_claim_and_reopens_both_roots() -> Result<()> {
    use engine::storage::SimulatedDisk;

    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [21; 16], engine::Limits::default())?;
    let table = store.table::<ClaimPair>("pairs")?;
    store.write(|w| {
        w.insert(
            &table,
            1,
            &ClaimPair {
                name: "before".into(),
                code: 7,
            },
        )
    })?;
    let retained = store.checkpoint()?;
    let before = store.database().snapshot().revision();
    store.write(|w| {
        w.update(&table, 1, |pair| {
            pair.name = "after".into();
            Ok(())
        })?;
        assert!(w.find(&table, ClaimPair::NAME, "before")?.is_none());
        assert_eq!(w.find(&table, ClaimPair::NAME, "after")?.unwrap().id(), 1);
        assert_eq!(w.find(&table, ClaimPair::CODE, &7)?.unwrap().name, "after");
        assert!(w.check_indexes(&table)?.is_consistent());
        Ok(())
    })?;
    assert_eq!(store.database().snapshot().revision(), before + 1);
    drop(store);

    let mut store = Store::open_on(disk, engine::Limits::default())?;
    let table = store.table::<ClaimPair>("pairs")?;
    store.read(|r| {
        assert!(r.find(&table, ClaimPair::NAME, "before")?.is_none());
        assert_eq!(r.find(&table, ClaimPair::NAME, "after")?.unwrap().id(), 1);
        assert_eq!(r.find(&table, ClaimPair::CODE, &7)?.unwrap().name, "after");
        let indexes = r.check_indexes(&table)?;
        assert_eq!(indexes.expected_entries, 2);
        assert_eq!(indexes.stored_entries, 2);
        assert!(indexes.is_consistent());
        Ok(())
    })?;
    store.read_retained(retained, |r| {
        assert!(r.find(&table, ClaimPair::NAME, "after")?.is_none());
        assert_eq!(r.find(&table, ClaimPair::NAME, "before")?.unwrap().id(), 1);
        assert_eq!(r.find(&table, ClaimPair::CODE, &7)?.unwrap().name, "before");
        assert!(r.check_indexes(&table)?.is_consistent());
        Ok(())
    })?;
    Ok(())
}

#[test]
fn index_check_and_rebuild_preserve_primary_unknown_fields_and_retained_state() -> Result<()> {
    let bytes = MemoryStore::new()?;
    let mut store = Store::create_on(bytes.clone(), [91; 16], engine::Limits::default())?;
    let table = store.table::<OldTask>("tasks")?;
    let other = store.table::<OldTask>("other")?;
    store.write(|w| {
        w.insert(&table, 1, &old("one"))?;
        w.insert(&table, 2, &old("two"))?;
        w.insert(&other, 1, &old("other"))
    })?;
    assert!(store.read(|r| r.check_indexes(&table))?.is_consistent());
    let db = store.database();
    let raw = store.read(|r| {
        Ok(r.get(&table, 1)?
            .unwrap()
            .record()
            .set(99, &db.bytes(b"future")?)?)
    })?;
    let indexes = db.collection_id(3);
    let one = corrupt_index_key(table.collection().as_u64(), b"one");
    let two = corrupt_index_key(table.collection().as_u64(), b"two");
    let orphan = corrupt_index_key(table.collection().as_u64(), b"orphan");
    let mut tx = db.begin();
    tx.put(table.collection(), &1u64.to_le_bytes(), raw.as_value())?;
    tx.delete(indexes, &one)?;
    tx.put(indexes, &two, &db.bytes(b"wrong owner type")?)?;
    tx.put(indexes, &orphan, &db.unsigned(99)?)?;
    tx.commit()?;
    drop(tx);
    let before = db.snapshot().scan(table.collection())?;
    let retained = store.checkpoint()?;
    let report = store.read(|r| r.check_indexes(&table))?;
    assert_eq!(
        (
            report.records,
            report.expected_entries,
            report.stored_entries
        ),
        (2, 2, 2)
    );
    assert_eq!(
        (report.missing, report.orphaned, report.mismatched),
        (1, 1, 1)
    );
    assert_eq!(store.write(|w| w.rebuild_indexes(&table))?, report);
    assert!(store.read(|r| r.check_indexes(&table))?.is_consistent());
    assert!(store.read(|r| r.check_indexes(&other))?.is_consistent());
    assert_eq!(db.snapshot().scan(table.collection())?, before);
    assert_eq!(
        store.read_retained(retained, |r| r.check_indexes(&table))?,
        report
    );
    drop(store);
    let mut store = Store::open_on(bytes, engine::Limits::default())?;
    let table = store.table::<OldTask>("tasks")?;
    assert!(store.read(|r| r.check_indexes(&table))?.is_consistent());
    assert_eq!(
        store.read(|r| Ok(r.find(&table, OldTask::SLUG, "one")?.unwrap().id()))?,
        1
    );
    Ok(())
}

#[test]
fn rebuild_skips_missing_default_fields_and_rejects_duplicate_claims_atomically() -> Result<()> {
    let mut store = Store::memory()?;
    let defaults = store.table::<UniqueDefaultV1>("defaults")?;
    store.write(|w| {
        w.insert(
            &defaults,
            1,
            &UniqueDefaultV1 {
                value: Presence::Missing,
            },
        )
    })?;
    let db = store.database();
    let indexes = db.collection_id(3);
    let mut tx = db.begin();
    tx.put(
        indexes,
        &corrupt_index_key(defaults.collection().as_u64(), b"old-default"),
        &db.unsigned(1)?,
    )?;
    tx.commit()?;
    drop(tx);
    let report = store.write(|w| w.rebuild_indexes(&defaults))?;
    assert_eq!((report.expected_entries, report.orphaned), (0, 1));
    assert!(
        store
            .read(|r| r.find(
                &defaults,
                UniqueDefaultV1::VALUE,
                &Presence::Value("old-default".into())
            ))?
            .is_none()
    );
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&table, 1, &old("same")))?;
    let db = store.database();
    let raw = store.read(|r| Ok(r.get(&table, 1)?.unwrap().record().as_value().clone()))?;
    let mut tx = db.begin();
    tx.put(table.collection(), &2u64.to_le_bytes(), &raw)?;
    tx.commit()?;
    drop(tx);
    let before = db.snapshot();
    assert_eq!(
        store.read(|r| r.check_indexes(&table)),
        Err(Error::UniqueViolation(1))
    );
    assert_eq!(
        store.write(|w| w.rebuild_indexes(&table)),
        Err(Error::UniqueViolation(1))
    );
    assert_eq!(db.snapshot().revision(), before.revision());
    assert_eq!(
        db.snapshot().scan(db.collection_id(3))?,
        before.scan(db.collection_id(3))?
    );
    Ok(())
}

#[test]
fn rebuilding_conflicts_with_primary_or_index_changes_and_aborts_caught_errors() -> Result<()> {
    for edit_primary in [false, true] {
        let mut store = Store::memory()?;
        let table = store.table::<OldTask>("tasks")?;
        store.write(|w| w.insert(&table, 1, &old("one")))?;
        let db = store.database();
        let indexes = db.collection_id(3);
        let key = corrupt_index_key(table.collection().as_u64(), b"one");
        let mut tx = db.begin();
        tx.delete(indexes, &key)?;
        tx.commit()?;
        drop(tx);
        let result = store.write(|w| {
            assert_eq!(w.rebuild_indexes(&table)?.missing, 1);
            let mut concurrent = db.begin();
            if edit_primary {
                let raw = db
                    .snapshot()
                    .get(table.collection(), &1u64.to_le_bytes())?
                    .unwrap();
                concurrent.put(table.collection(), &1u64.to_le_bytes(), &raw)?;
            } else {
                concurrent.put(
                    indexes,
                    &corrupt_index_key(table.collection().as_u64(), b"orphan"),
                    &db.unsigned(7)?,
                )?;
            }
            concurrent.commit()?;
            Ok(())
        });
        assert_eq!(result, Err(Error::Engine(engine::Error::Conflict)));
        assert_eq!(db.snapshot().get(indexes, &key)?, None);
    }
    let mut store = Store::memory()?;
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&table, 1, &old("one")))?;
    let db = store.database();
    let mut tx = db.begin();
    tx.put(table.collection(), &2u64.to_le_bytes(), &db.none()?)?;
    tx.commit()?;
    drop(tx);
    let before = db.snapshot().revision();
    assert_eq!(
        store.write(|w| {
            assert!(w.rebuild_indexes(&table).is_err());
            Ok(())
        }),
        Err(Error::Engine(engine::Error::Closed))
    );
    assert_eq!(db.snapshot().revision(), before);
    Ok(())
}

#[test]
fn failed_rebuild_allocations_preserve_every_index_and_primary_row() -> Result<()> {
    let mut succeeded = false;
    for budget in 0..1024 {
        let allocator = Arc::new(TestAllocator::default());
        let mut store = Store::initialize(engine::Database::with_options(allocator.options())?)?;
        let table = store.table::<OldTask>("tasks")?;
        store.write(|w| {
            w.insert(&table, 1, &old("one"))?;
            w.insert(&table, 2, &old("two"))
        })?;
        let db = store.database();
        let indexes = db.collection_id(3);
        let mut tx = db.begin();
        tx.delete(
            indexes,
            &corrupt_index_key(table.collection().as_u64(), b"one"),
        )?;
        tx.put(
            indexes,
            &corrupt_index_key(table.collection().as_u64(), b"orphan"),
            &db.unsigned(99)?,
        )?;
        tx.commit()?;
        drop(tx);
        let before = db.snapshot();
        let (result, actual) =
            allocator.count_with_refusal(budget, || store.write(|w| w.rebuild_indexes(&table)));
        assert_eq!(result.is_err(), actual > budget);
        assert_eq!(
            db.snapshot().scan(table.collection())?,
            before.scan(table.collection())?
        );
        if result.is_ok() {
            assert!(budget > 0);
            assert!(store.read(|r| r.check_indexes(&table))?.is_consistent());
            succeeded = true;
            break;
        }
        assert_eq!(
            result,
            Err(Error::Engine(engine::Error::OutOfMemory)),
            "budget={budget}"
        );
        assert_eq!(db.snapshot().revision(), before.revision());
        assert_eq!(db.snapshot().scan(indexes)?, before.scan(indexes)?);
    }
    assert!(succeeded);
    Ok(())
}

#[test]
fn interrupted_index_rebuild_reopens_complete_old_or_repaired_indexes() -> Result<()> {
    use engine::storage::{Crash, Fault, SimulatedDisk};
    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [92; 16], engine::Limits::default())?;
    let table = store.table::<OldTask>("tasks")?;
    store.write(|w| w.insert(&table, 1, &old("one")))?;
    let db = store.database();
    let mut tx = db.begin();
    tx.delete(
        db.collection_id(3),
        &corrupt_index_key(table.collection().as_u64(), b"one"),
    )?;
    tx.put(
        db.collection_id(3),
        &corrupt_index_key(table.collection().as_u64(), b"orphan"),
        &db.unsigned(99)?,
    )?;
    tx.commit()?;
    drop(tx);
    let retained = store.checkpoint()?;
    let old = store.read(|r| r.check_indexes(&table))?;
    let revision = store.database().snapshot().revision();
    let image = disk.durable_image()?;
    disk.arm(usize::MAX, Fault::Error);
    store.write(|w| w.rebuild_indexes(&table))?;
    let steps = disk.trace()?.len();
    let repaired = store.read(|r| r.check_indexes(&table))?;
    assert!(repaired.is_consistent());
    drop(store);
    for step in 0..steps {
        for crash in [Crash::DropAll, Crash::PersistAll] {
            let disk = SimulatedDisk::from_image(&image)?;
            let mut store = Store::open_on(disk.clone(), engine::Limits::default())?;
            let table = store.table::<OldTask>("tasks")?;
            disk.arm(step, Fault::Error);
            assert!(matches!(
                store.write(|w| w.rebuild_indexes(&table)),
                Err(Error::Engine(
                    engine::Error::Io | engine::Error::OutcomeUnknown
                ))
            ));
            assert_eq!(store.read(|r| r.check_indexes(&table))?, old);
            drop(store);
            disk.crash(crash)?;
            let mut store = Store::open_on(disk, engine::Limits::default())?;
            let table = store.table::<OldTask>("tasks")?;
            let reopened = store.database().snapshot().revision();
            assert!(reopened == revision || reopened == revision + 1);
            assert_eq!(
                store.read(|r| r.check_indexes(&table))?,
                if reopened == revision { old } else { repaired }
            );
            assert_eq!(
                store.read_retained(retained, |r| r.check_indexes(&table))?,
                old
            );
        }
    }
    Ok(())
}

#[derive(Model)]
#[weekend(type_id = 901, version = 1)]
struct MigrationProgress {
    #[weekend(id = 1)]
    completed: u64,
}

fn seed_migration_progress(store: &mut Store) -> Result<(Table<MigrationProgress>, u64)> {
    let legacy = store.table::<OldTask>("tasks")?;
    let progress = store.table::<MigrationProgress>("progress")?;
    store.write(|w| {
        for id in 1..=3 {
            w.insert(&legacy, id, &old(&format!("task-{id}")))?;
        }
        w.insert(&progress, 1, &MigrationProgress { completed: 0 })
    })?;
    let db = store.database();
    let raw = store.read(|r| {
        Ok(r.get(&legacy, 1)?
            .unwrap()
            .record()
            .set(99, &db.bytes(b"future")?)?)
    })?;
    let mut tx = db.begin();
    tx.put(legacy.collection(), &1u64.to_le_bytes(), raw.as_value())?;
    tx.commit()?;
    drop(tx);
    Ok((progress, store.checkpoint()?))
}

#[test]
fn explicit_migration_batches_resume_with_atomic_progress_and_preserve_history() -> Result<()> {
    use engine::storage::{Crash, SimulatedDisk};
    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [93; 16], engine::Limits::default())?;
    let (progress, checkpoint) = seed_migration_progress(&mut store)?;
    let tasks = store.table::<Task>("tasks")?;
    let mut called = Vec::new();
    assert_eq!(
        store.write(|w| {
            let count = w.migrate_ids(&tasks, &[2, 1], |id, _, task| {
                called.push(id);
                task.priority = id as u8;
                Ok(())
            })?;
            w.update(&progress, 1, |p| {
                p.completed = 2;
                Ok(())
            })?;
            Ok(count)
        })?,
        2
    );
    assert_eq!(called, [2, 1]);
    assert_eq!(store.read(|r| Ok(r.get(&tasks, 3)?.unwrap().version()))?, 1);
    assert!(store.read(|r| r.check_indexes(&tasks))?.is_consistent());
    drop(store);
    disk.crash(Crash::DropAll)?;
    let mut store = Store::open_on(disk, engine::Limits::default())?;
    let tasks = store.table::<Task>("tasks")?;
    let progress = store.table::<MigrationProgress>("progress")?;
    assert_eq!(
        store.read(|r| Ok(r.get(&progress, 1)?.unwrap().completed))?,
        2
    );
    let mut called = Vec::new();
    assert_eq!(
        store.write(|w| {
            let count = w.migrate_ids(&tasks, &[1, 2, 3], |id, _, task| {
                called.push(id);
                task.priority = 9;
                Ok(())
            })?;
            w.update(&progress, 1, |p| {
                p.completed = 3;
                Ok(())
            })?;
            Ok(count)
        })?,
        1
    );
    assert_eq!(called, [3]);
    store.read(|r| {
        assert_eq!(
            r.get(&tasks, 1)?
                .unwrap()
                .record()
                .field(99)?
                .unwrap()
                .as_bytes()?,
            b"future"
        );
        assert_eq!(r.find(&tasks, Task::SLUG, "task-3")?.unwrap().priority, 9);
        assert!(r.check_indexes(&tasks)?.is_consistent());
        Ok(())
    })?;
    assert_eq!(
        store.read_retained(checkpoint, |r| Ok(r.get(&tasks, 1)?.unwrap().version()))?,
        1
    );
    Ok(())
}

#[test]
fn interrupted_migration_batches_reopen_records_claims_and_progress_together() -> Result<()> {
    use engine::storage::{Crash, Fault, IoKind, SimulatedDisk};

    let disk = SimulatedDisk::new()?;
    let mut store = Store::create_on(disk.clone(), [94; 16], engine::Limits::default())?;
    let (progress, retained) = seed_migration_progress(&mut store)?;
    let tasks = store.table::<Task>("tasks")?;
    let collections = [
        1,
        2,
        3,
        tasks.collection().as_u64(),
        progress.collection().as_u64(),
    ];
    let rows =
        |db: &engine::Database, snapshot: engine::Snapshot<'_>| -> Result<Vec<engine::Rows>> {
            Ok(collections
                .iter()
                .map(|&id| snapshot.scan(db.collection_id(id)))
                .collect::<engine::Result<_>>()?)
        };
    let revision = store.database().snapshot().revision();
    let before = rows(store.database(), store.database().snapshot())?;
    let history = rows(
        store.database(),
        store.database().retained_snapshot(retained)?,
    )?;
    let image = disk.durable_image()?;
    let apply = |store: &Store, tasks: &Table<Task>, progress: &Table<MigrationProgress>| {
        let mut converted = Vec::new();
        let outcome = store.write(|w| {
            let count = w.migrate_ids(tasks, &[2, 1], |id, _, task| {
                converted.push(id);
                task.slug = format!("migrated-{id}");
                task.priority = id as u8;
                Ok(())
            })?;
            if count != 0 {
                w.update(progress, 1, |p| {
                    p.completed = 2;
                    Ok(())
                })?;
            }
            Ok(count)
        });
        (outcome, converted)
    };

    disk.arm(usize::MAX, Fault::Error);
    assert_eq!(apply(&store, &tasks, &progress), (Ok(2), vec![2, 1]));
    let trace = disk.trace()?;
    let barriers = trace
        .iter()
        .enumerate()
        .filter_map(|(step, event)| (event.kind == IoKind::Sync).then_some(step))
        .collect::<Vec<_>>();
    let [append_sync, root_sync, witness_sync] = barriers.as_slice() else {
        panic!("expected append, root and witness barriers: {trace:?}");
    };
    assert_eq!(*witness_sync, trace.len() - 1);
    store.read(|r| {
        for id in [1, 2] {
            let row = r
                .find(&tasks, Task::SLUG, &format!("migrated-{id}"))?
                .unwrap();
            assert_eq!((row.id(), row.version(), row.priority), (id, 2, id as u8));
            assert!(r.find(&tasks, Task::SLUG, &format!("task-{id}"))?.is_none());
        }
        assert_eq!(r.get(&progress, 1)?.unwrap().completed, 2);
        assert!(r.check_indexes(&tasks)?.is_consistent());
        Ok(())
    })?;
    let after = rows(store.database(), store.database().snapshot())?;
    assert_ne!(before, after);
    drop(store);

    for step in 0..trace.len() {
        for (crash, pending_root_survives) in [(Crash::DropAll, false), (Crash::PersistAll, true)] {
            let disk = SimulatedDisk::from_image(&image)?;
            let mut store = Store::open_on(disk.clone(), engine::Limits::default())?;
            let tasks = store.table::<Task>("tasks")?;
            let progress = store.table::<MigrationProgress>("progress")?;
            disk.arm(step, Fault::Error);
            let expected_error = if step <= *append_sync {
                engine::Error::Io
            } else {
                engine::Error::OutcomeUnknown
            };
            assert_eq!(
                apply(&store, &tasks, &progress),
                (Err(Error::Engine(expected_error)), vec![2, 1]),
                "step={step} crash={crash:?}"
            );
            assert_eq!(disk.trace()?, trace[..=step]);
            assert!(store.database().requires_recovery());
            assert_eq!(rows(store.database(), store.database().snapshot())?, before);
            drop(store);
            disk.crash(crash)?;

            let mut store = Store::open_on(disk, engine::Limits::default())?;
            let tasks = store.table::<Task>("tasks")?;
            let progress = store.table::<MigrationProgress>("progress")?;
            let db = store.database();
            let published = step > *root_sync || (step == *root_sync && pending_root_survives);
            assert_eq!(db.snapshot().revision(), revision + u64::from(published));
            assert_eq!(
                rows(db, db.snapshot())?,
                if published { &after } else { &before }[..]
            );
            assert_eq!(rows(db, db.retained_snapshot(retained)?)?, history);
            store.read(|r| {
                assert!(r.check_indexes(&tasks)?.is_consistent());
                assert_eq!(
                    r.get(&progress, 1)?.unwrap().completed,
                    if published { 2 } else { 0 }
                );
                assert_eq!(r.get(&tasks, 3)?.unwrap().version(), 1);
                assert_eq!(
                    r.get(&tasks, 1)?
                        .unwrap()
                        .record()
                        .field(99)?
                        .unwrap()
                        .as_bytes()?,
                    b"future"
                );
                Ok(())
            })?;
            let (retried, converted) = apply(&store, &tasks, &progress);
            assert_eq!(retried?, if published { 0 } else { 2 });
            assert_eq!(converted, if published { &[][..] } else { &[2, 1][..] });
            assert_eq!(rows(db, db.snapshot())?, after);
            assert_eq!(rows(db, db.retained_snapshot(retained)?)?, history);
        }
    }
    println!(
        "Verified {} typed migration crash cases at revision {revision} with sync steps {barriers:?}",
        trace.len() * 2
    );
    Ok(())
}

#[test]
fn migration_id_scratch_refusal_discards_progress_before_conversion() -> Result<()> {
    let allocator = Arc::new(TestAllocator::default());
    let mut store = Store::initialize(engine::Database::with_options(allocator.options())?)?;
    let (progress, retained) = seed_migration_progress(&mut store)?;
    let tasks = store.table::<Task>("tasks")?;
    let db = store.database();
    let before = db.snapshot();
    let mut calls = 0;
    let result = store.write(|w| {
        w.update(&progress, 1, |p| {
            p.completed = 2;
            Ok(())
        })?;
        let (migration, requests) = allocator.count_with_refusal(0, || {
            w.migrate_ids(&tasks, &[2, 1], |_, _, _| {
                calls += 1;
                Ok(())
            })
        });
        assert_eq!(requests, 1);
        assert_eq!(migration, Err(Error::Engine(engine::Error::OutOfMemory)));
        Ok(())
    });
    assert_eq!(calls, 0);
    assert_eq!(result, Err(Error::Engine(engine::Error::Closed)));
    let current = db.snapshot();
    assert_eq!(current.revision(), before.revision());
    for collection in [
        tasks.collection(),
        progress.collection(),
        db.collection_id(3),
    ] {
        assert_eq!(current.scan(collection)?, before.scan(collection)?);
    }
    store.read_retained(retained, |r| {
        assert_eq!(r.get(&progress, 1)?.unwrap().completed, 0);
        assert_eq!(r.find(&tasks, Task::SLUG, "task-1")?.unwrap().version(), 1);
        assert!(r.check_indexes(&tasks)?.is_consistent());
        Ok(())
    })?;
    assert_eq!(
        store.write(|w| w.migrate_ids(&tasks, &[2, 1], |_, _, _| Ok(())))?,
        2
    );
    Ok(())
}

#[test]
fn migration_batches_reject_invalid_ids_and_roll_back_callbacks_and_progress() -> Result<()> {
    let mut store = Store::memory()?;
    let legacy = store.table::<OldTask>("tasks")?;
    let progress = store.table::<MigrationProgress>("progress")?;
    store.write(|w| {
        w.insert(&legacy, 1, &old("one"))?;
        w.insert(&legacy, 2, &old("two"))?;
        w.insert(&progress, 1, &MigrationProgress { completed: 0 })
    })?;
    let tasks = store.table::<Task>("tasks")?;
    for (ids, expected) in [
        (vec![1, 1], Err(Error::InvalidId)),
        (vec![0], Err(Error::InvalidId)),
        (vec![1, 0], Err(Error::InvalidId)),
        (
            vec![1; store.database().limits().max_writes + 1],
            Err(Error::Engine(engine::Error::Limit)),
        ),
        (vec![], Ok(0)),
    ] {
        let before = store.database().snapshot().revision();
        let advanced = u64::from(expected.is_ok());
        let mut calls = 0;
        assert_eq!(
            store.write(|w| w.migrate_ids(&tasks, &ids, |_, _, _| {
                calls += 1;
                Ok(())
            })),
            expected
        );
        assert_eq!(calls, 0);
        assert_eq!(store.database().snapshot().revision(), before + advanced);
    }
    for (ids, fail_callback, collide, error) in [
        (vec![1, 2], true, false, Error::InvalidId),
        (vec![1, 2], false, true, Error::UniqueViolation(1)),
        (
            vec![1, 99],
            false,
            false,
            Error::Engine(engine::Error::NotFound),
        ),
    ] {
        let before = store.database().snapshot().revision();
        assert_eq!(
            store.write(|w| {
                w.update(&progress, 1, |p| {
                    p.completed = 9;
                    Ok(())
                })?;
                w.migrate_ids(&tasks, &ids, |id, _, task| {
                    task.slug = if collide {
                        "new-1".into()
                    } else {
                        format!("new-{id}")
                    };
                    if fail_callback && id == 2 {
                        return Err(Error::InvalidId);
                    }
                    Ok(())
                })
            }),
            Err(error)
        );
        assert_eq!(store.database().snapshot().revision(), before);
        assert_eq!(
            store.read(|r| Ok(r.get(&progress, 1)?.unwrap().completed))?,
            0
        );
        store.read(|r| {
            assert_eq!(r.get(&tasks, 1)?.unwrap().version(), 1);
            assert!(r.find(&tasks, Task::SLUG, "new-1")?.is_none());
            assert!(r.find(&tasks, Task::SLUG, "one")?.is_some());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn migration_batches_conflict_on_selected_rows_and_allow_unrelated_existing_edits() -> Result<()> {
    use std::{sync::Barrier, thread};
    for changed_id in [1, 2] {
        let mut store = Store::memory()?;
        let legacy = store.table::<OldTask>("tasks")?;
        store.write(|w| {
            w.insert(&legacy, 1, &old("one"))?;
            w.insert(&legacy, 2, &old("two"))
        })?;
        let tasks = store.table::<Task>("tasks")?;
        let ready = Barrier::new(2);
        let changed = Barrier::new(2);
        let result = thread::scope(|scope| {
            let worker = scope.spawn(|| {
                store.write(|w| {
                    w.migrate_ids(&tasks, &[1], |_, _, task| {
                        ready.wait();
                        changed.wait();
                        task.priority = 7;
                        Ok(())
                    })
                })
            });
            ready.wait();
            store
                .write(|w| {
                    w.update(&legacy, changed_id, |task| {
                        task.title = "concurrent".into();
                        Ok(())
                    })
                })
                .unwrap();
            changed.wait();
            worker.join().unwrap()
        });
        assert_eq!(
            result,
            if changed_id == 1 {
                Err(Error::Engine(engine::Error::Conflict))
            } else {
                Ok(1)
            }
        );
        assert_eq!(
            store.read(|r| Ok(r.get(&tasks, changed_id)?.unwrap().title.clone()))?,
            "concurrent"
        );
        assert_eq!(
            store.read(|r| Ok(r.get(&tasks, 1)?.unwrap().version()))?,
            if changed_id == 1 { 1 } else { 2 }
        );
        assert!(store.read(|r| r.check_indexes(&tasks))?.is_consistent());
    }
    Ok(())
}

#[test]
fn migration_batches_check_observation_limit_before_callbacks() -> Result<()> {
    let limits = engine::Limits {
        max_observations: 16,
        ..engine::Limits::default()
    };
    let mut store = Store::initialize(engine::Database::with_limits(limits)?)?;
    let _legacy = store.table::<OldTask>("tasks")?;
    let tasks = store.table::<Task>("tasks")?;
    let ids: Vec<_> = (1..=17).collect();
    let before = store.database().snapshot().revision();
    assert_eq!(
        store.write(|w| w.migrate_ids(&tasks, &ids, |_, _, _| panic!("oversized batch"))),
        Err(Error::Engine(engine::Error::Limit))
    );
    assert_eq!(store.database().snapshot().revision(), before);
    Ok(())
}
