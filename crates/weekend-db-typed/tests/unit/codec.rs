use super::*;

#[test]
fn missing_null_and_empty_string_have_distinct_encodings() -> Result<()> {
    let db = Database::new()?;
    type Field = Presence<String>;
    assert_eq!(Field::missing(), Ok(Field::Missing));
    assert!(Field::Missing.encode_field(&db)?.is_none());
    for field in [Field::Null, Field::Value(String::new())] {
        let encoded = field.encode_field(&db)?.unwrap();
        assert_eq!(Field::decode(&encoded), Ok(field));
    }
    assert!(Vec::from([Field::Missing]).encode(&db).is_err());
    assert!(Presence::<Option<String>>::validate_type().is_err());
    assert!(Option::<Field>::validate_type().is_err());
    Field::validate_type()
}

#[test]
fn list_decode_rejects_bad_elements_without_truncating() -> Result<()> {
    let db = Database::new()?;
    let valid = vec![0u8, 255].encode(&db)?;
    assert_eq!(Vec::<u8>::decode(&valid), Ok(vec![0, 255]));
    let overflow = valid.list_push(&db.unsigned(256)?)?;
    assert_eq!(
        Vec::<u8>::decode(&overflow),
        Err(DecodeError::Invalid("integer outside Rust type range"))
    );
    let raw = db.bytes(&[0xff])?;
    assert_eq!(
        String::decode(&raw),
        Err(DecodeError::Invalid("invalid UTF-8"))
    );
    assert_eq!(Bytes::decode(&raw), Ok(Bytes(vec![0xff])));
    Ok(())
}
