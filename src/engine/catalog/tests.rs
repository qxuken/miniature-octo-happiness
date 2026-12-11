use super::*;
use crate::memory::test_allocator::TestAllocator;
use std::{collections::BTreeMap, sync::Arc};

// Reconstruct the radix shape from the sorted model, independently of insertion order.
fn check_page(link: &Link, ids: &[u64]) {
    let first = ids[0];
    let last = ids[ids.len() - 1];
    let shift = (1..=12)
        .rev()
        .map(|level| 5 * level)
        .find(|shift| first >> shift != last >> shift)
        .unwrap_or(0);
    assert_eq!(link.first(), first);
    assert_eq!(link.shift(), shift);
    match &*link.page {
        Page::Leaf(rows) => {
            assert_eq!(shift, 0);
            assert!(rows.iter().map(|row| row.id).eq(ids.iter().copied()));
        }
        Page::Branch { children, .. } => {
            assert_ne!(shift, 0);
            let mut groups = ids.chunk_by(|a, b| a >> shift == b >> shift);
            for child in children {
                check_page(child, groups.next().expect("extra child in radix branch"));
            }
            assert!(groups.next().is_none());
        }
    }
}

fn check(catalog: &Catalog, expected: &BTreeMap<u64, u64>) {
    assert_eq!(catalog.len(), expected.len());
    assert_eq!(catalog.root.is_none(), expected.is_empty());
    if let Some(root) = &catalog.root {
        check_page(root, &expected.keys().copied().collect::<Vec<_>>());
    }
    let mut actual = catalog.iter();
    for (&id, &revision) in expected {
        let row = actual.next().expect("missing bookmark in traversal");
        assert_eq!((row.id, row.head.revision), (id, revision));
        let found = catalog.get(id).expect("bookmark missing from lookup");
        assert_eq!((found.id, found.head.revision), (id, revision));
        for adjacent in [id - 1, id + 1] {
            assert_eq!(
                catalog.get(adjacent).map(|r| r.head.revision),
                expected.get(&adjacent).copied(),
            );
        }
    }
    assert!(actual.next().is_none());
    assert!(actual.next().is_none());
    assert!(catalog.get(0).is_none());
    assert!(catalog.get(u64::MAX).is_none());
}

fn apply(
    catalog: &mut Catalog,
    expected: &BTreeMap<u64, u64>,
    mem: &Memory,
    allocator: &TestAllocator,
    change: impl Fn(&mut Catalog) -> Result<()>,
) {
    let original = catalog.clone();
    let charged = mem.usage().0;
    for allowed in 0.. {
        match allocator.with_refusal(allowed, || change(catalog)) {
            Err(Error::OutOfMemory) => {
                assert_eq!(mem.usage().0, charged);
                check(catalog, expected);
            }
            Ok(()) => break,
            Err(other) => panic!("unexpected catalog error: {other:?}"),
        }
    }
    check(&original, expected);
}

#[test]
fn sparse_bookmarks_survive_path_copy_refusals_and_branch_collapse() {
    let allocator = Arc::new(TestAllocator::default());
    let mem = allocator.memory(Limits::default());
    let mut catalog = Catalog::default();
    let mut expected = BTreeMap::new();
    let mut ids = vec![1, 2, 31, 32, 33, 64, 65, 1023];
    ids.extend((10..=60).step_by(5).map(|shift| 1_u64 << shift));
    ids.push(u64::MAX - 1);

    check(&catalog, &expected);
    assert_eq!(catalog.remove(&mem, 1), Err(Error::NotFound));
    for (i, &id) in ids.iter().enumerate() {
        let revision = i as u64 + 1;
        let head = mem
            .shared(Head {
                revision,
                data_revision: 0,
                collections: Map::new(),
            })
            .unwrap();
        let row = Retained {
            id,
            head,
            next_collection: 1,
        };
        apply(&mut catalog, &expected, &mem, &allocator, |c| {
            c.push(&mem, row.clone())
        });
        expected.insert(id, revision);
        check(&catalog, &expected);
    }

    // A missing row, a missing child group and an ID beyond the last bookmark.
    for id in [3, 96, u64::MAX] {
        assert_eq!(catalog.remove(&mem, id), Err(Error::NotFound));
        check(&catalog, &expected);
    }
    let all = catalog.clone();
    let initial = expected.clone();
    // Alternate surviving siblings across the range, then empty the tree.
    for &id in ids
        .iter()
        .step_by(2)
        .chain(ids.iter().skip(1).step_by(2).rev())
    {
        apply(&mut catalog, &expected, &mem, &allocator, |c| {
            c.remove(&mem, id)
        });
        assert!(expected.remove(&id).is_some());
        check(&catalog, &expected);
        check(&all, &initial);
    }
    assert!(expected.is_empty());
    drop(all);
    drop(catalog);
    assert_eq!(mem.usage().0, 0);
}
