#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn independent_edits_check_both_collections_and_pinned_roots() {
        let steps = [
            [0, 0, 0],
            [1, 0, 0],
            [2, 0, 0],
            [0x20, 0, 17],
            [0x20, 1, 18],
            [0x25, 3, 7],
            [0x26, 2, 8],
            [0x50, 0, 0],
        ];
        let c = v::collect(|| txn_schedule(steps.as_flattened()));
        // Every step, two pending commits, pinned and retained roots.
        let roots = steps.len() + 2 + 2;
        c.expect("snapshot.revision()", roots);
        c.expect("rows(snapshot.scan", 2 * roots);
        c.expect("tx.commit(),expected", 3);
    }
    #[test]
    fn duplicate_begin_abort_and_dropped_collections_are_visible() {
        let steps = [
            [0, 0, 0],
            [0, 0, 0],
            [0x70, 0, 0],
            [0x70, 0, 0],
            [0x50, 0, 0],
            [0x60, 0, 0],
            [0x60, 0, 0],
            [8, 0, 0],
            [0x10, 0, 0],
            [0x70, 0, 0],
            [0x10, 0, 0],
        ];
        let c = v::collect(|| txn_schedule(steps.as_flattened()));
        c.expect("tx.get(id,&[key]),Err", 1);
        c.expect("db.drop_collection(id)", 1);
        c.expect("draft.tx.abort()", 2);
        // Two commands without a readable draft skip head verification.
        c.expect("snapshot.revision()", steps.len() - 2 + 2);
        c.expect("matches!(snapshot.scan", 4);
    }
    #[test]
    fn read_sets_cover_collection_and_key_overlap() {
        let point = Access {
            collection: 1,
            key: Some(5),
        };
        for (collection, key, expected) in [
            (0, Some(5), false),
            (1, Some(5), true),
            (1, Some(4), false),
            (1, None, true),
            (0, None, false),
        ] {
            let other = Access { collection, key };
            assert_eq!(point.overlaps(other), expected);
            assert_eq!(other.overlaps(point), expected);
        }
    }

    #[test]
    fn whole_database_validation_observes_even_an_unrelated_empty_commit() {
        // Whole-database drafts conflict on a changed head; record drafts
        // without a read set can commit after the same intervening edit.
        for first in [0, 8] {
            for other in [false, true] {
                let mut steps = vec![[first, 0, 0]];
                if other {
                    steps.extend([[1, 0, 0], [0x51, 0, 0]]);
                }
                steps.push([0x50, 0, 0]);
                let checks = v::collect(|| txn_schedule(steps.as_flattened()));
                checks.expect("tx.commit(),expected", 1 + usize::from(other));
            }
        }
        let short = v::collect(|| txn_schedule(&[1, 2]));
        short.absent("setup.commit()");
    }
}
