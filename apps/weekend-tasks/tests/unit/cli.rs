#![cfg(any(target_os = "macos", target_os = "linux", windows))]
use super::*;

#[test]
fn init_refuses_existing_database_and_reopen_keeps_tasks() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("weekend-tasks-open-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let path = dir.join("tasks.wdb");
    assert!(open(&path, false).is_err());
    {
        let mut store = open(&path, true)?;
        let tasks = Tasks::attach(&mut store)?;
        tasks.add(&store, "saved".into(), "Before reopen".into())?;
    }
    assert!(open(&path, true).is_err());
    {
        let mut store = open(&path, false)?;
        let tasks = Tasks::attach(&mut store)?;
        let task = store.read(|r| r.get(&tasks.table, 1))?.unwrap();
        assert_eq!(task.slug, "saved");
        assert_eq!(task.title, "Before reopen");
        print_task(&task);
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
