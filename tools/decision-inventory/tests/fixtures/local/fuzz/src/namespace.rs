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
}
