#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn migration_and_rebuild_recheck_every_row_and_lookup() {
        let steps = [
            [0, 0, 0, 12],
            [1, 4, 0, 9],
            [1, 4, 5, 4],
            [3, 1, 0, 0],
            [4, 0, 0, 0],
            [5, 0, 0, 0],
        ];
        let c = v::collect(|| schema_index_migration(steps.as_flattened()));
        c.expect("rows.len()", steps.len());
        c.expect("Some(&(row.slug", 4 + 4 + 5 + 4 + 4 + 4);
        c.expect("r.find(&table", steps.len() * 8);
        c.expect("result,Err(Error::UniqueViolation", 1);
    }
    #[test]
    fn reopen_duplicate_migration_and_skipped_insert_have_different_effects() {
        let commands = [[5, 0, 0, 0], [6, 0, 0, 0], [1, 0, 0, 0]];
        let calls = crate::transcript::collect(|| {
            let checks = v::collect(|| schema_index_migration(commands.as_flattened()));
            checks.expect("before,store.database()", 1);
            checks.expect("rows.len()", 3);
            checks.absent("result,Ok(1)");
        });
        assert_eq!(calls, ["open"]);
    }
}

mod audit {
    use super::*;
    pub(super) fn open_on(
        disk: MemoryStore,
        limits: engine::Limits,
    ) -> weekend_db_typed::Result<Store> {
        let result = Store::open_on(disk, limits);
        crate::transcript::record(|| "open".to_string());
        result
    }
}
