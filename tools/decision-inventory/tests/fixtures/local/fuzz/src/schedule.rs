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
    fn a_second_begin_keeps_the_pending_draft_and_its_validation_mode() {
        let steps = [[0, 0, 0], [8, 0, 0], [0x70, 0, 0], [8, 0, 0]];
        let calls = crate::transcript::collect(|| txn_schedule(steps.as_flattened()));
        assert_eq!(calls, ["records", "whole"]);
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
    #[test]
    fn commands_choose_the_validation_mode_and_real_transaction_operation() {
        for (begin, mode) in [(0, "records"), (8, "whole")] {
            let commands = [
                [begin, 0, 0],
                [0x10, 0, 0],
                [0x20, 2, 42],
                [0x30, 1, 0],
                [0x40, 0, 0],
                [0x50, 0, 0],
            ];
            let calls = crate::transcript::collect(|| {
                let checks = v::collect(|| txn_schedule(commands.as_flattened()));
                checks.expect("tx.get(id,&[key]).unwrap()", 1);
                checks.expect("rows(tx.scan(id)", 1);
                checks.expect("tx.commit(),expected", 1);
            });
            assert_eq!(calls, [mode, "put 2"]);
        }
    }
}

mod draft {
    use super::*;
    pub(super) fn start<'a>(
        db: &'a Database,
        mode: Validation,
        head: &Catalog,
        start: usize,
    ) -> Draft<'a> {
        let draft = Draft::begin(db, mode, head, start);
        crate::transcript::record(|| match draft.mode {
            Validation::WholeDatabase => "whole".into(),
            Validation::Records => "records".into(),
        });
        draft
    }
}
trait Put {
    fn set(
        &mut self,
        id: CollectionId,
        key: &[u8],
        value: &weekend_db::Value,
    ) -> weekend_db::Result<()>;
}
impl Put for Transaction<'_> {
    fn set(
        &mut self,
        id: CollectionId,
        key: &[u8],
        value: &weekend_db::Value,
    ) -> weekend_db::Result<()> {
        let result = self.put(id, key, value);
        crate::transcript::record(|| format!("put {}", key[0]));
        result
    }
}
