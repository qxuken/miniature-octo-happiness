#[cfg(test)]
mod tests_local {
    #[test]
    fn convergence_scenario() {
        assert_eq!(super::main(), Ok(()));
    }

    #[test]
    fn review_rejects_stale_goal() -> super::Result<()> {
        use super::*;
        let db = Database::new()?;
        let policy = Policy {
            collection: [9; 16],
            generation: 7,
            actors: [[1; 16], [2; 16]],
        };
        let replica = Replica::<StudyProgress>::enroll(
            &db,
            db.create_collection()?,
            policy,
            policy.actors[0],
        )?;
        let previous = replica.read()?.weekly_goal;
        replica.update(|s, actor| s.resolve_goal(actor, previous, 25))?;
        let revision = db.snapshot().revision();
        assert_eq!(
            replica.update(|s, actor| s.resolve_goal(actor, previous, 30)),
            Err(Error::Conflict)
        );
        assert_eq!(db.snapshot().revision(), revision);
        assert_eq!(replica.read()?.effective_weekly_goal(), Some(25));
        Ok(())
    }
}
