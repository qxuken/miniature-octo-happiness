// Imported by several disposable binaries. Exercise the actual compare
// and update against a replica enrolled by each binary's own policy.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn review_goal(policy: weekend_db::crdt::Policy) -> Result<()> {
    let db = weekend_db::Database::new()?;
    let replica = weekend_db::crdt::Replica::<StudyProgress>::enroll(
        &db,
        db.create_collection()?,
        policy,
        policy.actors[0],
    )?;
    let reviewed = replica.read()?.weekly_goal;
    assert!(
        replica
            .update(|s, actor| s.resolve_goal(actor, reviewed, 25))
            .is_ok()
    );
    let revision = db.snapshot().revision();
    assert_eq!(
        replica.update(|s, actor| s.resolve_goal(actor, reviewed, 50)),
        Err(Error::Conflict)
    );
    assert_eq!(db.snapshot().revision(), revision);
    assert_eq!(replica.read()?.effective_weekly_goal(), Some(25));
    Ok(())
}
