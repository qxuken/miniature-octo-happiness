#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn every_replacement_checks_both_keys_and_both_versions() {
        let rounds = [[13, 0], [0, 1], [128, 2]];
        let c = v::collect(|| replacement_namespace(rounds.as_flattened()));
        c.expect("names,initial", 1);
        // The busy third round stops before publishing any layer.
        let images = 3 * 2;
        c.expect("actual,&expected", images);
        c.expect("snapshot.scan(c)", images * 2);
        c.expect("snapshot.get(c,", images * 2 * 2);
    }
    #[test]
    fn after_exchange_only_the_volatile_layer_has_changed() {
        let c = v::collect(|| replacement_namespace(&[1, 2]));
        c.expect("actual,&expected", 3);
    }
    #[test]
    fn after_directory_sync_the_durable_layer_still_has_the_old_name() {
        let c = v::collect(|| replacement_namespace(&[3, 1]));
        c.expect("actual,&expected", 3);
    }
    #[test]
    fn replacement_sync_is_the_first_durable_change() {
        let c = v::collect(|| replacement_namespace(&[5, 0]));
        c.expect("actual,&expected", 3);
    }
}
