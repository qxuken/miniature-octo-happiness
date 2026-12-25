#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn versions_and_lookup_survive_migration() -> schema::Result<()> {
        let db = Database::new()?;
        let users = Users::create(&db)?;
        let mut tx = db.begin();
        users.install_v1(&db, &mut tx)?;
        for id in 1..=3 {
            users.insert_v1(&db, &mut tx, id, "Ann", &format!("{id}@test"), 20)?;
        }
        tx.commit()?;
        let mut old = db.snapshot();
        let mut tx = db.begin();
        assert_eq!(users.migrate_to_v2(&db, &mut tx)?, 3);
        users.set_nickname(&db, &mut tx, 1, NicknameUpdate::Text("A"))?;
        users.set_name_v1(&db, &mut tx, 1, "Anna")?;
        tx.commit()?;
        let mut tx = db.begin();
        assert_eq!(users.migrate_to_v3(&db, &mut tx)?, 3);
        users.set_email(&db, &mut tx, 1, "new@test")?;
        tx.commit()?;
        let mut now = db.snapshot();
        assert!(users.find_by_email(&mut now, "1@test")?.is_none());
        let user = users.find_by_email(&mut now, "new@test")?.unwrap();
        assert_eq!(user.age(), Age::Months(240));
        assert_eq!(user.display_name(), "Anna");
        assert_eq!(user.nickname(), Nickname::Text("A"));
        let original = users.load(&mut old, 1)?.unwrap();
        assert_eq!(original.age(), Age::Years(20));
        assert_eq!(original.display_name(), "Ann");
        assert_eq!(original.version(), 1);
        Ok(())
    }

    #[test]
    fn email_collision_aborts_the_whole_draft() -> schema::Result<()> {
        let db = Database::new()?;
        let users = Users::create(&db)?;
        let mut tx = db.begin();
        users.install_v1(&db, &mut tx)?;
        for (id, email) in [(1, "a@test"), (2, "b@test")] {
            users.insert_v1(&db, &mut tx, id, "Ann", email, 20)?;
        }
        tx.commit()?;
        let mut draft = db.begin();
        assert_eq!(
            users.set_email(&db, &mut draft, 1, "b@test"),
            Err(schema::Error::UniqueViolation)
        );
        assert_eq!(draft.state(), weekend_db::TransactionState::Aborted);
        let mut valid = db.begin();
        assert_eq!(users.set_email(&db, &mut valid, 1, "a@test"), Ok(()));
        assert_eq!(users.set_email(&db, &mut valid, 1, "c@test"), Ok(()));
        assert_eq!(users.delete(&mut valid, 2), Ok(()));
        valid.commit()?;
        let mut view = db.snapshot();
        assert!(users.find_by_email(&mut view, "a@test")?.is_none());
        assert!(users.find_by_email(&mut view, "b@test")?.is_none());
        assert_eq!(users.find_by_email(&mut view, "c@test")?.unwrap().id, 1);
        Ok(())
    }
}
