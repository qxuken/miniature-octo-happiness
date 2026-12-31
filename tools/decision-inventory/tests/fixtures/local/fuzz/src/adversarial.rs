#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn radix_crossings_validate_every_item_and_second_snapshot() {
        // Nine inserts check old lengths 31..39 and new lengths 32..40.
        // Saved versions have 32 and 40 elements respectively.
        let input = [[0, 1, 1, 0]; 9];
        let c = v::collect(|| tree_adversarial_keys(input.as_flattened()));
        c.expect("list.len().unwrap()", 18 + 2);
        c.expect(
            "list.list_get(i)",
            (31 + 39) * 9 / 2 + (32 + 40) * 9 / 2 + 32 + 40,
        );
        c.expect("map.map_get(&key)", 9 + 8 + 2);
    }
    #[test]
    fn map_updates_and_removals_have_distinct_key_counts() {
        let input = [[0, 1, 1, 0], [0, 129, 2, 0], [1, 1, 0, 0]];
        let c = v::collect(|| tree_adversarial_keys(input.as_flattened()));
        // New lengths 1,2,1. Old lengths 0,1,2. Snapshot holds one key.
        c.expect("map.map_get(&key)", 8);
        c.expect("list.list_get(i)", 31 + 32 + 32 + 33 + 33 + 32 + 32);
    }

    #[test]
    fn removing_at_the_end_preserves_the_last_element() {
        // First operation chooses 32 entries. Index 4*8 is the end,
        // index 4*0 removes one, and the last operation replaces one.
        let commands = [[1, 1, 2, 8], [1, 1, 1, 0], [2, 1, 3, 0]];
        let checks = v::collect(|| tree_adversarial_keys(commands.as_flattened()));
        checks.expect("list.list_get(i)", 32 + 32 + 32 + 31 + 31 + 31 + 32);
    }
    #[test]
    fn replacing_a_float_hits_the_selected_list_position() {
        // Selector 2 seeds 33 items. An index argument of 7 addresses item 28.
        let calls = crate::transcript::collect(|| tree_adversarial_keys(&[2, 0, 3, 7]));
        assert_eq!(calls, ["replace 28"]);
    }
}

trait Replacement {
    fn set_item(&self, index: usize, value: &Value) -> weekend_db::Result<Value>;
}
impl Replacement for Value {
    fn set_item(&self, index: usize, value: &Value) -> weekend_db::Result<Value> {
        let result = self.list_set(index, value);
        crate::transcript::record(|| format!("replace {index}"));
        result
    }
}
