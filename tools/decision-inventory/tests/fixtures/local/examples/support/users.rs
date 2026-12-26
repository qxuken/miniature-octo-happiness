// The wrapper's shape checks are stricter than schema validation. Build
// well-formed records for both accepted and incompatible descriptors.
#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn decode_validates_application_identity_even_for_complete_records() -> Result<()> {
        let db = Database::new()?;
        for (id, ty, version, valid) in [
            (1, USER_TYPE, 1, true),
            (0, USER_TYPE, 1, false),
            (1, USER_TYPE + 1, 1, false),
            (1, USER_TYPE, 4, false),
        ] {
            let fields = [
                spec(NAME, "name", Kind::Bytes),
                spec(EMAIL, "email", Kind::Bytes),
                spec(AGE_YEARS, "age", Kind::Unsigned),
            ];
            let schema = Schema::build(&db, ty, version, &fields, &[])?;
            let record = Record::new(&db, &schema)?
                .set(NAME, &db.bytes(b"A")?)?
                .set(EMAIL, &db.bytes(b"a@test")?)?
                .set(AGE_YEARS, &db.unsigned(7)?)?;
            schema.validate(&record)?;
            let decoded = User::decode(id, record, schema).map(|user| user.age());
            assert_eq!(
                decoded,
                if valid {
                    Ok(Age::Years(7))
                } else {
                    Err(Error::UnsupportedVersion)
                }
            );
        }
        Ok(())
    }

    #[test]
    fn decode_rejects_schema_valid_but_incompatible_field_contracts() -> Result<()> {
        let db = Database::new()?;
        for (field, kind, nullable, required, valid) in [
            (NAME, Kind::Bytes, false, true, true),
            (NAME, Kind::Unsigned, false, true, false),
            (NAME, Kind::Bytes, true, true, false),
            (NAME, Kind::Bytes, false, false, false),
            (NICKNAME, Kind::Unsigned, true, false, false),
            (NICKNAME, Kind::Bytes, false, false, false),
            (NICKNAME, Kind::Bytes, true, true, false),
        ] {
            let fields = [NAME, EMAIL, AGE_YEARS, NICKNAME].map(|id| {
                let mut value = match id {
                    NAME => spec(id, "display_name", Kind::Bytes),
                    EMAIL => spec(id, "email", Kind::Bytes),
                    AGE_YEARS => spec(id, "age", Kind::Unsigned),
                    _ => FieldSpec {
                        nullable: true,
                        required: false,
                        ..spec(id, "nickname", Kind::Bytes)
                    },
                };
                if id == field {
                    value.kind = kind;
                    value.nullable = nullable;
                    value.required = required;
                }
                value
            });
            let schema = Schema::build(&db, USER_TYPE, 2, &fields, &[])?;
            let mut record = Record::new(&db, &schema)?;
            for spec in fields {
                let value = if spec.kind == Kind::Bytes {
                    db.bytes(b"user")?
                } else {
                    db.unsigned(21)?
                };
                record = record.set(spec.id, &value)?;
            }
            schema.validate(&record)?;
            let decoded = User::decode(1, record, schema).map(|user| user.age());
            assert_eq!(
                decoded,
                if valid {
                    Ok(Age::Years(21))
                } else {
                    Err(Error::Incompatible)
                }
            );
        }
        Ok(())
    }

    #[test]
    fn errors_after_abort_keep_the_original_verdict() -> Result<()> {
        let db = Database::new()?;
        let mut tx = db.begin();
        tx.abort()?;
        let result: Result<()> = write(&mut tx, |_| Err(Error::UniqueViolation));
        assert_eq!(result, Err(Error::UniqueViolation));
        assert_eq!(tx.state(), TransactionState::Aborted);
        Ok(())
    }
}
