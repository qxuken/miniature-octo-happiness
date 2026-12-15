use weekend_db_typed::{Result, Store};
use weekend_tasks::Tasks;
#[test]
fn task_ids_survive_failed_inserts_deletion_and_undo() -> Result<()> {
    let mut store = Store::memory()?;
    let tasks = Tasks::attach(&mut store)?;
    assert_eq!(tasks.add(&store, "one".into(), "First".into())?, 1);
    let checkpoint = store.checkpoint()?;
    assert!(tasks.add(&store, "one".into(), "Duplicate".into()).is_err());
    assert_eq!(tasks.add(&store, "two".into(), "Second".into())?, 2);
    tasks.remove(&store, "two")?;
    let backup = tasks.undo(&store, checkpoint)?;
    assert!(backup > checkpoint);
    assert_eq!(tasks.add(&store, "three".into(), "Third".into())?, 3);
    Ok(())
}
#[test]
fn separate_tables_share_absence_validation_for_unique_claims() -> Result<()> {
    use weekend_db_typed::{Error, engine};
    use weekend_tasks::LegacyTask;

    let mut store = Store::memory()?;
    let a = store.table::<LegacyTask>("first")?;
    let b = store.table::<LegacyTask>("second")?;
    let task = |slug: &str| LegacyTask {
        slug: slug.into(),
        title: "test".into(),
        done: false,
        tags: vec![],
    };
    // Deterministically commit B between A's absence check and validation.
    let result = store.write(|outer| {
        outer.insert(&a, 1, &task("one"))?;
        store.write(|inner| inner.insert(&b, 2, &task("two")))
    });
    assert!(matches!(
        result,
        Err(Error::Engine(engine::Error::Conflict))
    ));
    assert_eq!(store.read(|r| r.count(&a))?, 0);
    assert_eq!(store.read(|r| r.count(&b))?, 1);
    store.write(|w| w.insert(&a, 1, &task("one")))?;
    store.read(|r| {
        r.check_indexes(&a)?;
        r.check_indexes(&b)?;
        Ok(())
    })
}

#[test]
fn portable_demo_runs() -> Result<()> {
    weekend_tasks::demo()
}

#[cfg(any(
    target_os = "macos",
    windows,
    all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
#[test]
fn cli_reopens_history_and_restores_real_files() {
    use std::{fs, process::Command};
    let directory = std::env::temp_dir().join(format!("weekend-task-cli-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let cleanup = Cleanup(directory);
    let path = cleanup.0.join("tasks.wdb");
    let run = |args: &[&str], success: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_weekend-tasks"))
            .arg("--db")
            .arg(&path)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            success,
            "args={args:?}, stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    run(&["init"], true);
    run(&["init"], false);
    assert!(run(&["add", "first", "Build a Rust app"], true).contains("#1"));
    run(&["add", "first", "Duplicate"], false);
    assert!(run(&["add", "second", "Read the docs"], true).contains("#2"));
    let checkpoint = run(&["checkpoint"], true);
    let checkpoint = checkpoint.trim();
    run(&["done", "first"], true);
    run(&["tag", "first", "rust"], true);
    run(&["note", "first", "Keep unknown fields"], true);
    run(&["priority", "first", "3"], true);
    run(&["rename", "first", "second"], false);
    assert!(run(&["show", "first"], true).contains("[x]"));
    assert!(run(&["list", "--snapshot", checkpoint], true).contains("[ ]"));
    run(&["undo", checkpoint], true);
    assert!(run(&["show", "first"], true).contains("[ ]"));
    let revision = {
        let store = Store::open_file(&path).unwrap();
        store.database().snapshot().revision()
    };
    run(&["list"], true);
    {
        let store = Store::open_file(&path).unwrap();
        assert_eq!(store.database().snapshot().revision(), revision);
    }
    run(&["compact"], !cfg!(windows));
    assert!(run(&["show", "first"], true).contains("Build a Rust app"));
    assert!(run(&["history"], true).contains(checkpoint));
    run(&["upgrade"], true);
    run(&["forget", checkpoint], true);
}

#[test]
fn restore_charges_only_the_diff_and_redo_is_atomic() -> Result<()> {
    use weekend_tasks::Task;
    let mut store = Store::memory()?;
    let tasks = Tasks::attach(&mut store)?;
    let empty = store.checkpoint()?;
    for i in 0..513 {
        tasks.add(&store, format!("t{i}"), "t".into())?;
        if i == 511 {
            let id = store.checkpoint()?;
            tasks.undo(&store, id)?;
        }
    }
    let full = store.checkpoint()?;
    assert_eq!(store.read(|r| r.count(&tasks.table))?, 513);
    tasks.update(&store, "t0", |v| {
        v.done = true;
        Ok(())
    })?;
    let rev = store.database().snapshot().revision();
    let redo = tasks.undo(&store, full)?;
    assert_eq!(store.database().snapshot().revision(), rev + 1);
    assert!(!store.read(|r| Ok(r.get(&tasks.table, 1)?.unwrap().done))?);
    assert!(store.read_retained(redo, |r| Ok(r.get(&tasks.table, 1)?.unwrap().done))?);
    let history = store.history()?;
    for _ in 0..2 {
        assert!(matches!(
            tasks.undo(&store, empty),
            Err(weekend_db_typed::Error::Engine(
                weekend_db_typed::engine::Error::Limit
            ))
        ));
        assert_eq!(store.history()?, history);
        assert_eq!(store.database().snapshot().revision(), rev + 1);
    }
    for (old, new) in [("t0", "temp"), ("t1", "t0"), ("temp", "t1")] {
        tasks.update(&store, old, |v| {
            v.slug = new.into();
            Ok(())
        })?;
    }
    tasks.undo(&store, full)?;
    store.read(|r| {
        assert_eq!(r.find(&tasks.table, Task::SLUG, "t0")?.unwrap().id(), 1);
        assert_eq!(r.find(&tasks.table, Task::SLUG, "t1")?.unwrap().id(), 2);
        r.check_indexes(&tasks.table)?;
        Ok(())
    })
}

#[test]
fn registration_preflight_and_batched_upgrade_are_repeatable() -> Result<()> {
    use weekend_db_typed::engine::{Database, Limits};
    use weekend_tasks::LegacyTask;
    let mut limited = Store::initialize(Database::with_limits(Limits {
        max_writes: 1,
        ..Limits::default()
    })?)?;
    for _ in 0..2 {
        assert!(limited.table::<LegacyTask>("tasks").is_err());
        assert_eq!(limited.database().snapshot().revision(), 4);
    }
    let mut store = Store::memory()?;
    let table = store.table::<LegacyTask>("tasks")?;
    store.write(|w| {
        for id in 1..=129 {
            w.insert(
                &table,
                id,
                &LegacyTask {
                    slug: format!("item{id}"),
                    title: "t".into(),
                    done: false,
                    tags: vec![],
                },
            )?;
        }
        Ok(())
    })?;
    let tasks = Tasks::attach(&mut store)?;
    let rev = store.database().snapshot().revision();
    assert_eq!(tasks.upgrade(&store)?, 129);
    assert_eq!(tasks.upgrade(&store)?, 0);
    assert_eq!(store.database().snapshot().revision(), rev + 2);
    Ok(())
}
