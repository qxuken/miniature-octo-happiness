#[cfg(test)]
mod tests_local {
    use super::*;
    use weekend_db::Database;

    #[test]
    fn logical_reader_returns_all_eight_exact_variants() -> weekend_db::Result<()> {
        let db = Database::new()?;
        let bytes = db.bytes(b"a\0b")?;
        let signed = db.integer(-17)?;
        let list = db.list()?.list_push(&signed)?.list_push(&bytes)?;
        let map = db.map()?.map_set(b"opaque\xff", &list)?;
        let expected = Model::List(vec![Model::Int(-17), Model::Bytes(b"a\0b".to_vec())]);
        for (value, model) in [
            (db.none()?, Model::None),
            (db.boolean(true)?, Model::Bool(true)),
            (signed, Model::Int(-17)),
            (db.unsigned(u64::MAX)?, Model::UInt(u64::MAX)),
            (db.float(-2.5)?, Model::Float((-2.5f64).to_bits())),
            (bytes, Model::Bytes(b"a\0b".to_vec())),
            (list, expected.clone()),
            (
                map,
                Model::Map(BTreeMap::from([(b"opaque\xff".to_vec(), expected)])),
            ),
        ] {
            assert_eq!(Model::read(&value), model);
        }
        Ok(())
    }
}
