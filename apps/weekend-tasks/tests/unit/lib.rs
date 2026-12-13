use super::*;

#[test]
fn rejected_insert_rolls_back_id_and_unique_index() -> Result<()> {
    let mut store = Store::memory()?;
    let tasks = Tasks::attach(&mut store)?;
    assert_eq!(tasks.add(&store, "first".into(), "Original".into())?, 1);
    let revision = store.database().snapshot().revision();
    assert_eq!(
        tasks.add(&store, "first".into(), "Duplicate".into()),
        Err(Error::UniqueViolation(1))
    );
    assert_eq!(store.database().snapshot().revision(), revision);
    assert_eq!(tasks.add(&store, "second".into(), "Next".into())?, 2);
    store.read(|r| {
        let task = r.find(&tasks.table, Task::SLUG, "first")?.unwrap();
        assert_eq!(task.id(), 1);
        assert_eq!(task.title, "Original");
        Ok(())
    })
}
