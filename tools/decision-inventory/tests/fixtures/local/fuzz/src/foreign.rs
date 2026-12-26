#[cfg(test)]
mod tests_local {
    #[test]
    fn unassigned_slots_are_ignored_and_empty_values_round_trip() {
        // Input-only coverage of the normal handle lifecycle. No changes
        // to the call sequence, handle ownership or pointer construction.
        super::ffi_ops(&[]);
        super::ffi_ops(&[0, 0, 0]);
        let commands = [
            [1, 0, 1],
            [2, 0, 0],
            [3, 0, 0], // unused slot
            [0, 0, 0],
            [2, 0, 0],
            [1, 0, 1], // zero-byte value and its clone
            [4, 0, 0],
            [3, 1, 7],
            [2, 1, 1],
            [4, 1, 0],
        ];
        super::ffi_ops(commands.as_flattened());
    }
}
