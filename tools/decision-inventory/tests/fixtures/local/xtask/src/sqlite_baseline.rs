#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn retained_workload_digest_covers_final_and_inherited_values() {
        let work = Work {
            commits: 3,
            keys: 7,
            batch: 2,
            payload: 16,
            retain_every: 2,
            reopens: 2,
        };
        let expected = work.expected();
        // With a batch of two the touched keys are (2,3), (4,5), then (6,0).
        let state = |epochs: [u64; 7]| {
            epochs
                .into_iter()
                .enumerate()
                .map(|(i, epoch)| {
                    let key = i as u64;
                    (key, [epoch.to_le_bytes(), key.to_le_bytes()].concat())
                })
                .collect::<workload::State>()
        };
        let final_rows = state([3, 0, 1, 1, 2, 2, 3]);
        assert_eq!(expected.current, final_rows);
        assert_eq!(
            expected.retained,
            BTreeMap::from([(2, state([0, 0, 1, 1, 2, 2, 0])), (3, final_rows)])
        );
        // Independent little-endian feed of current, retained 2 and retained 3.
        assert_eq!(expected.digest, 13_295_722_047_526_087_815);
    }
}
