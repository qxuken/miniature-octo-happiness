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
}
