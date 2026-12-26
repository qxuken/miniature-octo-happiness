#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_reopen_rechecks_current_and_all_retained_rows() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut model = Model::fixture();
        let commands = [[2, 0, 0], [2, 0, 0], [5, 0, 0], [3, 0, 2], [5, 0, 0]];
        let c = v::collect(|| {
            let (db, _) = program(open(&disk), disk, &mut model, commands.as_flattened());
            assert_eq!(db.retained_ids().unwrap(), [1, 3]);
        });
        c.expect("rows,self.rows", 3 + 4 + 4 + 3 + 3);
        c.expect("db.retained_ids()", commands.len());
    }
}
