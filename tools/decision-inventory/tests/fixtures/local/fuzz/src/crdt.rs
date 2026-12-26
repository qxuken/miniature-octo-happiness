#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn every_merge_checks_two_counter_components_and_all_set_bits() {
        let commands = [
            [0, 3],
            [1, 7],
            [2, 0],
            [3, 63],
            [6, 0],
            [8, 0],
            [4, 1],
            [11, 0],
        ];
        let c = v::collect(|| crdt_schedule(commands.as_flattened()));
        // Both replicas after each command and once after final sync.
        let states = 2 * commands.len() + 2;
        c.expect("actual.count.total()", states);
        c.expect("u64::from_le_bytes(*component)", states * 2);
        c.expect("actual.completed.contains(id)", states * 64);
        c.expect("result,iflost", 2 + 4 + 2);
    }
}
