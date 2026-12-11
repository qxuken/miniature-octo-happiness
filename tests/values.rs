#[path = "support/allocator.rs"]
pub mod allocator;
use allocator::TestAllocator;
use std::sync::Arc;
use weekend_db as allocator_engine;
mod support;
use std::collections::BTreeMap;
use support::{Model, Rng};
use weekend_db::{Database, Error, Limits};

#[test]
fn scalars_binary_keys_absence_and_owned_lifetimes() {
    let db = Database::new().unwrap();
    assert_eq!(db.integer(i64::MIN).unwrap().as_i64(), Ok(i64::MIN));
    assert_eq!(db.unsigned(u64::MAX).unwrap().as_u64(), Ok(u64::MAX));
    assert_eq!(db.boolean(true).unwrap().as_bool(), Ok(true));
    let nan = f64::from_bits(0x7ff8000000000001);
    assert_eq!(db.float(nan).unwrap(), db.float(nan).unwrap());
    assert_ne!(db.float(0.0).unwrap(), db.float(-0.0).unwrap());
    assert_eq!(db.none().unwrap().as_bytes(), Err(Error::Type));
    let original = db
        .map()
        .unwrap()
        .map_set(b"\0", &db.bytes(b"a\0b").unwrap())
        .unwrap();
    let clone = original.map_set(b"", &db.none().unwrap()).unwrap();
    assert!(original.map_get(b"").unwrap().is_none());
    assert_eq!(
        clone.map_get(b"").unwrap().unwrap().kind(),
        weekend_db::Kind::None
    );
    let child = original.map_get(b"\0").unwrap().unwrap();
    drop(original);
    drop(clone);
    drop(db);
    assert_eq!(child.as_bytes(), Ok(b"a\0b".as_slice()));
}

#[test]
fn random_nested_operations_match_copying_model_and_history() {
    for seed in 1..=8 {
        let db = Database::new().unwrap();
        let mut rng = Rng(seed);
        let mut value = db.map().unwrap();
        let mut model: BTreeMap<Vec<u8>, Model> = BTreeMap::new();
        let mut history = Vec::new();
        for step in 0..1200 {
            let key = vec![rng.n(24) as u8, 0];
            match rng.n(5) {
                0 => {
                    value = value.map_remove(&key).unwrap();
                    model.remove(&key);
                }
                1 => {
                    let scalar = rng.next() as i64;
                    value = value.map_set(&key, &db.integer(scalar).unwrap()).unwrap();
                    model.insert(key, Model::Int(scalar));
                }
                _ => {
                    let mut list = match value.map_get(&key).unwrap() {
                        Some(v) if v.kind() == weekend_db::Kind::List => v,
                        _ => db.list().unwrap(),
                    };
                    let mut items = match model.get(&key) {
                        Some(Model::List(v)) => v.clone(),
                        _ => Vec::new(),
                    };
                    let scalar = rng.next() as i64;
                    let item = db.integer(scalar).unwrap();
                    match rng.n(4) {
                        0 if !items.is_empty() => {
                            let i = rng.n(items.len());
                            list = list.list_remove(i).unwrap();
                            items.remove(i);
                        }
                        1 if !items.is_empty() => {
                            let i = rng.n(items.len());
                            list = list.list_set(i, &item).unwrap();
                            items[i] = Model::Int(scalar);
                        }
                        2 => {
                            let i = rng.n(items.len() + 1);
                            list = list.list_insert(i, &item).unwrap();
                            items.insert(i, Model::Int(scalar));
                        }
                        _ => {
                            list = list.list_push(&item).unwrap();
                            items.push(Model::Int(scalar));
                        }
                    }
                    value = value.map_set(&key, &list).unwrap();
                    model.insert(key, Model::List(items));
                }
            }
            assert_eq!(
                Model::read(&value),
                Model::Map(model.clone()),
                "seed={seed}, step={step}"
            );
            if step % 113 == 0 {
                history.push((value.clone(), Model::Map(model.clone())));
            }
        }
        for (v, expected) in history {
            assert_eq!(Model::read(&v), expected);
        }
    }
}

#[test]
fn radix_growth_shrink_and_middle_edits_preserve_old_roots() {
    let db = Database::new().unwrap();
    let mut list = db.list().unwrap();
    for i in 0..4096 {
        list = list.list_push(&db.unsigned(i).unwrap()).unwrap();
    }
    let old = list.clone();
    assert_eq!(list.list_push(&db.none().unwrap()), Err(Error::Limit));
    assert_eq!(list.list_get(4096), Err(Error::Bounds));
    for i in 0..4096 {
        assert_eq!(list.list_get(i).unwrap().as_u64(), Ok(i as u64));
    }
    for i in (0..4096).rev() {
        assert_eq!(list.list_get(i).unwrap().as_u64(), Ok(i as u64));
        list = list.list_remove(i).unwrap();
    }
    assert_eq!(list.len(), Ok(0));
    assert_eq!(list.list_remove(0), Err(Error::Bounds));
    assert_eq!(old.list_get(4095).unwrap().as_u64(), Ok(4095));
    let middle = old
        .list_remove(255)
        .unwrap()
        .list_insert(255, &db.unsigned(99999).unwrap())
        .unwrap();
    assert_eq!(middle.list_get(254).unwrap().as_u64(), Ok(254));
    assert_eq!(middle.list_get(255).unwrap().as_u64(), Ok(99999));
    assert_eq!(middle.list_get(256).unwrap().as_u64(), Ok(256));
}

#[test]
fn depth_size_and_store_boundaries() {
    let db = Database::with_limits(Limits {
        max_depth: 4,
        max_bytes: 8,
        max_value_bytes: 128,
        ..Limits::default()
    })
    .unwrap();
    let leaf = db.bytes(b"12345678").unwrap();
    assert_eq!(db.bytes(b"123456789"), Err(Error::Limit));
    let mut nested = leaf.clone();
    for _ in 0..3 {
        nested = db.list().unwrap().list_push(&nested).unwrap();
    }
    assert_eq!(db.list().unwrap().list_push(&nested), Err(Error::Limit));
    let other = Database::new().unwrap();
    assert_eq!(
        db.list().unwrap().list_push(&other.none().unwrap()),
        Err(Error::ForeignStore)
    );
    assert!(
        Database::with_limits(Limits {
            max_depth: 65,
            ..Limits::default()
        })
        .is_err()
    );
    let mut list = db.list().unwrap();
    for _ in 0..4 {
        list = list.list_push(&leaf).unwrap();
    }
    assert_eq!(list.list_push(&leaf), Err(Error::Limit));
}

#[test]
fn nested_map_scans_enforce_zero_and_exact_buffer_budgets() {
    use std::mem::size_of;
    use weekend_db::Value;
    let row_bytes = size_of::<(Vec<u8>, Value)>();
    for (budget, keys, fits) in [
        (0, vec![], true),
        (0, vec![b"large".to_vec()], false),
        (row_bytes - 1, vec![vec![]], false),
        (row_bytes, vec![vec![]], true),
        (row_bytes + 1023, vec![vec![b'x'; 1024]], false),
        (row_bytes + 1024, vec![vec![b'x'; 1024]], true),
        (
            2 * row_bytes + 2,
            vec![b"z\0".to_vec(), b"a".to_vec()],
            false,
        ),
        (
            2 * row_bytes + 3,
            vec![b"z\0".to_vec(), b"a".to_vec()],
            true,
        ),
    ] {
        let db = Database::with_limits(Limits {
            max_transaction_bytes: budget,
            ..Limits::default()
        })
        .unwrap();
        let mut map = db.map().unwrap();
        // Scans share child values; their payload is not copied into the buffer.
        let child = db.bytes(&vec![42; 2048]).unwrap();
        for key in &keys {
            map = map.map_set(key, &child).unwrap();
        }
        let nested = db
            .list()
            .unwrap()
            .list_push(&map)
            .unwrap()
            .list_get(0)
            .unwrap();
        let scanned = nested.map_entries();
        if fits {
            let rows = scanned.unwrap();
            let mut ordered = keys.clone();
            ordered.sort();
            assert_eq!(
                rows.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>(),
                ordered
            );
            assert!(rows.iter().all(|(_, value)| value == &child));
        } else {
            assert_eq!(scanned, Err(Error::Limit), "budget={budget}");
        }
        for key in keys {
            assert_eq!(nested.map_get(&key).unwrap(), Some(child.clone()));
        }
    }
}

#[test]
fn value_edit_weight_and_child_depth_have_independent_boundaries() {
    for operation in ["map-set", "list-set", "list-push", "list-insert"] {
        // Scalar/bytes overhead is 16, each list adds 16, and the map key
        // adds one. Every accepted result below weighs exactly 80 bytes.
        let overhead = match operation {
            "map-set" => 17,
            "list-set" => 16,
            _ => 32,
        };
        for (extra_weight, child_depth, succeeds) in [(0, 2, true), (1, 2, false), (0, 3, false)] {
            let allocator = Arc::new(TestAllocator::default());
            let options = allocator.options().with_limits(Limits {
                max_value_bytes: 80,
                max_depth: 3,
                ..Limits::default()
            });
            let db = Database::with_options(options).unwrap();
            let scalar = db.integer(7).unwrap();
            let base = if operation == "map-set" {
                db.map().unwrap().map_set(b"k", &scalar).unwrap()
            } else {
                db.list().unwrap().list_push(&scalar).unwrap()
            };
            let old = base.clone();
            let payload = 80 - overhead + extra_weight - 16 * child_depth;
            let mut child = db.bytes(&vec![0; payload]).unwrap();
            for _ in 1..child_depth {
                child = db.list().unwrap().list_push(&child).unwrap();
            }
            // Zero budget distinguishes these early guards from the later
            // constructor check that would reject after path allocation.
            let edit = || match operation {
                "map-set" => base.map_set(b"k", &child),
                "list-set" => base.list_set(0, &child),
                "list-push" => base.list_push(&child),
                _ => base.list_insert(0, &child),
            };
            let result = if succeeds {
                edit()
            } else {
                let (result, requests) = allocator.count_with_refusal(0, edit);
                assert_eq!(requests, 0, "{operation}");
                result
            };
            if succeeds {
                let edited = result.unwrap();
                let selected = match operation {
                    "map-set" => edited.map_get(b"k").unwrap().unwrap(),
                    "list-push" => edited.list_get(1).unwrap(),
                    _ => edited.list_get(0).unwrap(),
                };
                assert_eq!(selected, child);
                assert_eq!(
                    edited.len().unwrap(),
                    if operation == "list-push" || operation == "list-insert" {
                        2
                    } else {
                        1
                    }
                );
            } else {
                assert_eq!(
                    result,
                    Err(Error::Limit),
                    "{operation}, weight {extra_weight}, child depth {child_depth}"
                );
            }
            assert_eq!(base, old);
            if operation == "map-set" {
                assert_eq!(base.map_get(b"k").unwrap(), Some(scalar));
            } else {
                assert_eq!(base.list_get(0).unwrap(), scalar);
            }
        }
    }
}

#[test]
#[ignore = "million-entry list capacity qualification"]
fn list_reaches_the_maximum_entry_limit_with_all_radix_paths_readable() {
    const CAP: usize = 1_000_000;
    let db = Database::with_limits(Limits {
        max_entries: CAP,
        max_value_bytes: 32 << 20,
        max_live_bytes: 64 << 20,
        ..Default::default()
    })
    .unwrap();
    let digits: Vec<_> = (0..251).map(|n| db.integer(n).unwrap()).collect();
    let mut list = db.list().unwrap();
    let mut boundary = None;
    for index in 0..CAP {
        list = list.list_push(&digits[index % digits.len()]).unwrap();
        if index == 65_536 {
            boundary = Some(list.clone());
        }
    }
    assert_eq!(list.list_push(&digits[0]), Err(Error::Limit));
    assert_eq!(list.list_get(CAP), Err(Error::Bounds));
    for index in 0..CAP {
        assert_eq!(list.list_get(index).unwrap(), digits[index % digits.len()]);
    }

    // Keep the full root alive across a tail removal, reinsertion and overwrite.
    let marker = db.integer(-1).unwrap();
    let last = CAP - 1;
    assert_eq!(list.list_insert(last, &marker), Err(Error::Limit));
    let trimmed = list.list_remove(last).unwrap();
    assert_eq!(trimmed.len().unwrap(), last);
    assert_eq!(trimmed.list_get(last), Err(Error::Bounds));
    let refilled = trimmed.list_insert(last, &marker).unwrap();
    assert_eq!(refilled.len().unwrap(), CAP);
    assert_eq!(refilled.list_get(last).unwrap(), marker);
    let replaced = refilled.list_set(65_536, &marker).unwrap();
    assert_eq!(replaced.list_get(65_536).unwrap(), marker);
    assert_eq!(replaced.list_get(last).unwrap(), marker);
    assert_eq!(
        refilled.list_get(65_536).unwrap(),
        digits[65_536 % digits.len()]
    );
    assert_eq!(list.list_get(last).unwrap(), digits[last % digits.len()]);

    let saved = boundary.unwrap();
    let shorter = saved.list_remove(65_536).unwrap();
    assert_eq!(shorter.list_get(65_536), Err(Error::Bounds));
    assert_eq!(
        saved.list_get(65_536).unwrap(),
        digits[65_536 % digits.len()]
    );
    for index in 0..65_536 {
        assert_eq!(
            shorter.list_get(index).unwrap(),
            digits[index % digits.len()]
        );
    }
    assert!(db.memory_usage().peak_bytes <= 64 << 20);
}
