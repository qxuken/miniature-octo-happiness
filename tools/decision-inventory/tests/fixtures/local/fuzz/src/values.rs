#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn edits_check_each_value_and_both_containers() {
        let commands = [
            [0, 0, 1],
            [0, 129, 2],
            [2, 129, 0],
            [6, 32, 0],
            [4, 32, 7],
            [5, 33, 0],
            [7, 32, 0],
            [1, 0, 0],
        ];
        let c = v::collect(|| value_ops(commands.as_flattened()));
        c.expect("Model::read(&map)", commands.len());
        c.expect("Model::read(&list)", commands.len());
        c.expect("Model::read(&value),expected", commands.len() * 2);
        c.expect("list.list_set(index,&value),Err", 1);
    }

    #[test]
    fn payloads_match_independent_scalar_expectations() {
        let db = Database::new().unwrap();
        for (tag, expected) in [
            (0, Model::None),
            (1, Model::Bool(true)),
            (2, Model::Int(-1)),
            (3, Model::UInt(255)),
            (4, Model::Float(0)),
            (5, Model::Bytes(vec![255; 63])),
            (
                6,
                Model::Map(BTreeMap::from([(b"nested".to_vec(), Model::Int(255))])),
            ),
        ] {
            let (value, model) = payload(&db, tag, 255);
            assert_eq!(model, expected);
            assert_eq!(Model::read(&value), expected);
        }
    }
    #[test]
    fn list_operations_distinguish_in_range_and_both_out_of_bounds_indices() {
        let commands = [
            [4, 34, 0],
            [5, 33, 0],
            [6, 33, 0],
            [7, 34, 0],
            [5, 32, 1],
            [7, 32, 0],
            [6, 32, 0],
            [4, 32, 0],
        ];
        let checks = v::collect(|| value_ops(commands.as_flattened()));
        for expr in [
            "list.list_insert(index,&value),Err",
            "list.list_set(index,&value),Err",
            "list.list_remove(index),Err",
            "list.list_get(index),Err",
            "Model::read(&list.list_get",
        ] {
            checks.expect(expr, 1);
        }
        checks.expect("Model::read(&list)", commands.len());
        checks.expect("Model::read(&value),expected", commands.len() * 2);
    }
    #[test]
    fn empty_short_and_long_keys_reach_the_map_unchanged() {
        let calls = crate::transcript::collect(|| value_ops(&[0, 0, 0, 0, 33, 0, 0, 159, 0]));
        assert_eq!(calls, ["key 0 None", "key 1 Some(1)", "key 129 Some(31)"]);
    }
}

trait KeyWriter {
    fn put_key(&self, key: &[u8], value: &Value) -> weekend_db::Result<Value>;
}
impl KeyWriter for Value {
    fn put_key(&self, key: &[u8], value: &Value) -> weekend_db::Result<Value> {
        let result = self.map_set(key, value);
        crate::transcript::record(|| format!("key {} {:?}", key.len(), key.last()));
        result
    }
}
