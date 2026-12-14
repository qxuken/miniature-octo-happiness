//! SQLite side of the private durable retained-history comparison.
mod arrivals;
mod workload;

use anyhow::{Context, Result, ensure};
use arrivals::{Schedule, WRITE_PERIOD_US};
use rusqlite::{
    Connection, OpenFlags,
    backup::{Backup, StepResult},
    params,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    time::Instant,
};
use workload::{Expected, State, Work};

const SETTINGS: [(&str, u64); 5] = [
    ("synchronous", 2),
    ("fullfsync", 1),
    ("checkpoint_fullfsync", 1),
    ("wal_autocheckpoint", 1000),
    ("busy_timeout", 5000),
];
const SAMPLES: [&str; 5] = [
    "commit_ns",
    "transaction_ns",
    "pin_ns",
    "reopen_ns",
    "reopen_verify_ns",
];

fn connect(path: &Path, create: bool) -> Result<Connection> {
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    let db = Connection::open_with_flags(path, flags)?;
    if create {
        db.pragma_update(None, "page_size", 4096)?;
    }
    let journal = db.query_row("PRAGMA journal_mode=WAL", [], |row| row.get::<_, String>(0))?;
    ensure!(journal == "wal", "WAL mode rejected");
    for (name, value) in SETTINGS
        .into_iter()
        .map(|(name, value)| (name, value as i64))
        .chain([("cache_size", -2000), ("mmap_size", 0)])
    {
        db.pragma_update(None, name, value)?;
        ensure!(
            db.pragma_query_value(None, name, |row| row.get::<_, i64>(0))? == value,
            "{name}"
        );
    }
    ensure!(
        db.pragma_query_value(None, "page_size", |row| row.get::<_, u64>(0))? == 4096,
        "page size mismatch"
    );
    Ok(db)
}

fn close(db: Connection) -> Result<()> {
    db.close()
        .map_err(|(_, error)| error)
        .context("close SQLite")
}

fn items<T>(
    db: &Connection,
    sql: &str,
    read: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    Ok(db
        .prepare(sql)?
        .query_map([], read)?
        .collect::<rusqlite::Result<_>>()?)
}

fn sizes(path: &Path) -> Result<Value> {
    let mut sizes = serde_json::Map::new();
    for (key, suffix) in [("main", ""), ("-wal", "-wal"), ("-shm", "-shm")] {
        let mut entry = path.as_os_str().to_owned();
        entry.push(suffix);
        let len = match fs::metadata(entry) {
            Ok(metadata) => metadata.len(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error.into()),
        };
        sizes.insert(key.into(), json!(len));
    }
    Ok(Value::Object(sizes))
}

// Refresh from the actual rows once per verification or GC pass. Deriving
// these keys from the oracle would hide unexpected keys in the database.
const LOAD_KEYS: &str = "DROP TABLE IF EXISTS temp.observed_keys;
    CREATE TEMP TABLE observed_keys AS SELECT DISTINCT k FROM versions;";
// Keep the small key set in the outer loop and seek the (k,epoch) primary
// key for each bookmark. An edit before the bookmark can still be visible.
const AS_OF: &str = "SELECT v.k,v.payload,v.epoch
    FROM temp.observed_keys q CROSS JOIN versions v
    WHERE v.k=q.k AND v.epoch=(
        SELECT MAX(h.epoch) FROM versions h WHERE h.k=q.k AND h.epoch<=?1
    )";

fn read_state(db: &Connection, epoch: u64) -> Result<State> {
    let mut statement = db.prepare(AS_OF)?;
    let mut rows = statement.query([epoch])?;
    let mut state = State::new();
    while let Some(row) = rows.next()? {
        let key = row
            .get_ref(0)?
            .as_blob()
            .context("noncanonical binary key")?;
        let key = u64::from_le_bytes(key.try_into().ok().context("noncanonical binary key")?);
        let payload: Vec<u8> = row.get(1)?;
        let version: u64 = row.get(2)?;
        if payload.get(..8) != Some(version.to_le_bytes().as_slice()) {
            anyhow::bail!("version epoch mismatch for key {key} at {version}");
        }
        ensure!(
            state.insert(key, payload).is_none(),
            "duplicate logical key"
        );
    }
    Ok(state)
}

fn verify(db: &Connection, work: Work, expected: &Expected) -> Result<()> {
    ensure!(
        items(db, "SELECT epoch FROM head", |row| row.get::<_, u64>(0))? == [work.commits],
        "head mismatch"
    );
    let catalog = items(db, "SELECT id,epoch FROM retained ORDER BY id", |row| {
        Ok((row.get::<_, u64>(0)?, row.get::<_, u64>(1)?))
    })?;
    ensure!(
        catalog
            .into_iter()
            .eq((1..).zip(expected.retained.keys().copied())),
        "retained catalog mismatch"
    );
    db.execute_batch(LOAD_KEYS)?;
    ensure!(
        read_state(db, work.commits)? == expected.current,
        "current state mismatch"
    );
    for (epoch, state) in &expected.retained {
        let observed = read_state(db, *epoch)?;
        if observed != *state {
            anyhow::bail!("retained state mismatch at {epoch}");
        }
    }
    Ok(())
}

fn verify_path(path: &Path, work: Work, expected: &Expected) -> Result<()> {
    let db = connect(path, false)?;
    ensure!(
        items(&db, "PRAGMA integrity_check", |row| row.get::<_, String>(0))? == ["ok"],
        "integrity check failed"
    );
    verify(&db, work, expected)?;
    close(db)
}

fn sync_output(path: &Path) -> Result<()> {
    let file = File::open(path)?;
    file.sync_all()?;
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        // This descriptor is owned by file for the whole call. F_FULLFSYNC
        // takes no additional arguments on macOS.
        let status = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_FULLFSYNC) };
        if status == -1 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    File::open(path.parent().context("SQLite output parent")?)?.sync_all()?;
    Ok(())
}

fn verified_copy(source: &Path, target: &Path, work: Work, expected: &Expected) -> Result<u128> {
    ensure!(
        fs::symlink_metadata(target)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound),
        "copy destination already exists"
    );
    let started = Instant::now();
    verify_path(source, work, expected)?;
    drop(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?,
    );
    let src = connect(source, false)?;
    let mut dst = Connection::open_with_flags(target, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    dst.pragma_update(None, "synchronous", 2)?;
    dst.pragma_update(None, "fullfsync", 1)?;
    {
        let backup = Backup::new(&src, &mut dst)?;
        ensure!(
            matches!(backup.step(-1)?, StepResult::Done),
            "SQLite backup incomplete"
        );
    }
    close(dst)?;
    close(src)?;
    verify_path(target, work, expected)?;
    sync_output(target)?;
    Ok(started.elapsed().as_nanos())
}

fn checkpoint(db: &Connection) -> Result<[u64; 3]> {
    let status = db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
        Ok([row.get(0)?, row.get(1)?, row.get(2)?])
    })?;
    ensure!(status == [0, 0, 0], "checkpoint incomplete: {status:?}");
    Ok(status)
}

fn version_rows(db: &Connection) -> rusqlite::Result<u64> {
    db.query_row("SELECT COUNT(*) FROM versions", [], |row| row.get(0))
}

// Keep discovery, deletion and the independent cardinality check in one
// transaction. An error at any step must leave the original history available.
fn collect_versions(db: &mut Connection, expected: &Expected) -> Result<u64> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TEMP TABLE keep(k BLOB,epoch INTEGER,PRIMARY KEY(k,epoch)) WITHOUT ROWID;",
    )?;
    tx.execute_batch(LOAD_KEYS)?;
    let keep = format!("INSERT OR IGNORE INTO keep SELECT k,epoch FROM ({AS_OF})");
    for epoch in expected.retained.keys() {
        tx.execute(&keep, [epoch])?;
    }
    tx.execute_batch("DELETE FROM versions WHERE NOT EXISTS(SELECT 1 FROM keep WHERE keep.k=versions.k AND keep.epoch=versions.epoch); DROP TABLE temp.keep;")?;
    let after_gc = version_rows(&tx)?;
    let required: BTreeSet<_> = std::iter::once(&expected.current)
        .chain(expected.retained.values())
        .flat_map(|state| state.values())
        // Epoch and key together identify the exact version row.
        .map(|data| &data[..16])
        .collect();
    if after_gc != required.len() as u64 {
        anyhow::bail!("GC version count mismatch");
    }
    tx.commit()?;
    Ok(after_gc)
}

fn sqlite_run(
    directory: &Path,
    work: Work,
    expected: &Expected,
    write_period_us: Option<u64>,
) -> Result<Value> {
    fs::create_dir(directory)?;
    let path = directory.join("main.sqlite");
    let db = connect(&path, true)?;
    let mut settings = serde_json::Map::new();
    settings.insert(
        "journal_mode".into(),
        json!(db.pragma_query_value(None, "journal_mode", |row| row.get::<_, String>(0))?),
    );
    for name in
        SETTINGS
            .map(|(name, _)| name)
            .into_iter()
            .chain(["page_size", "cache_size", "mmap_size"])
    {
        settings.insert(
            name.into(),
            json!(db.pragma_query_value(None, name, |row| row.get::<_, i64>(0))?),
        );
    }
    let options = items(&db, "PRAGMA compile_options", |row| row.get::<_, String>(0))?;
    db.execute_batch(
        "BEGIN IMMEDIATE;
        CREATE TABLE versions(k BLOB NOT NULL,epoch INTEGER NOT NULL,payload BLOB NOT NULL,
            PRIMARY KEY(k,epoch)) WITHOUT ROWID;
        CREATE TABLE retained(id INTEGER PRIMARY KEY,epoch INTEGER NOT NULL);
        CREATE TABLE head(epoch INTEGER NOT NULL);
        INSERT INTO head VALUES(0); COMMIT; BEGIN IMMEDIATE;",
    )?;
    {
        let mut seed = db.prepare("INSERT INTO versions VALUES(?,0,?)")?;
        for key in 0..work.keys {
            seed.execute(params![key.to_le_bytes(), work.payload(key, 0)])?;
        }
    }
    db.execute_batch("COMMIT")?;

    let [
        mut commit_ns,
        mut transaction_ns,
        mut pin_ns,
        mut reopen_ns,
        mut reopen_verify_ns,
    ] = SAMPLES.map(|_| Vec::new());
    let mut write_arrivals_ns = Vec::new();
    let schedule = write_period_us.map(Schedule::new);
    for epoch in 1..=work.commits {
        let began = schedule.as_ref().map(|schedule| schedule.begin(epoch));
        let writes = (0..work.batch)
            .map(|offset| {
                let key = (epoch * work.batch + offset) % work.keys;
                (key.to_le_bytes(), work.payload(key, epoch))
            })
            .collect::<Vec<_>>();
        let started = Instant::now();
        db.execute_batch("BEGIN IMMEDIATE")?;
        {
            let mut insert = db.prepare("INSERT INTO versions VALUES(?,?,?)")?;
            for (key, data) in writes {
                insert.execute(params![key, epoch, data])?;
            }
        }
        db.execute("UPDATE head SET epoch=?", [epoch])?;
        let commit = Instant::now();
        db.execute_batch("COMMIT")?;
        commit_ns.push(commit.elapsed().as_nanos());
        transaction_ns.push(started.elapsed().as_nanos());
        if expected.retained.contains_key(&epoch) {
            let started = Instant::now();
            db.execute_batch("BEGIN IMMEDIATE")?;
            db.execute("INSERT INTO retained(epoch) VALUES(?)", [epoch])?;
            db.execute_batch("COMMIT")?;
            pin_ns.push(started.elapsed().as_nanos());
        }
        if let Some((began, schedule)) = began.zip(schedule.as_ref()) {
            write_arrivals_ns.push([began, schedule.finish()]);
        }
    }
    verify(&db, work, expected)?;
    let before_gc = version_rows(&db)?;
    ensure!(
        before_gc == work.keys + work.commits * work.batch,
        "history rows mismatch"
    );
    let sizes_live = sizes(&path)?;
    let started = Instant::now();
    let checkpoint_result = checkpoint(&db)?;
    let checkpoint_ns = started.elapsed().as_nanos();
    let sizes_checkpointed = sizes(&path)?;
    close(db)?;
    let sizes_closed = sizes(&path)?;

    for _ in 0..work.reopens {
        let started = Instant::now();
        let db = connect(&path, false)?;
        ensure!(
            items(&db, "SELECT epoch FROM head", |row| row.get::<_, u64>(0))? == [work.commits],
            "reopen head mismatch"
        );
        ensure!(
            items(&db, "SELECT id FROM retained", |row| row.get::<_, u64>(0))?.len()
                == expected.retained.len(),
            "reopen catalog mismatch"
        );
        reopen_ns.push(started.elapsed().as_nanos());
        verify(&db, work, expected)?;
        reopen_verify_ns.push(started.elapsed().as_nanos());
        close(db)?;
    }

    let backup = directory.join("backup.sqlite");
    let restored = directory.join("restored.sqlite");
    let backup_ns = verified_copy(&path, &backup, work, expected)?;
    let restore_ns = verified_copy(&backup, &restored, work, expected)?;
    let started = Instant::now();
    let mut db = connect(&path, false)?;
    let after_gc = collect_versions(&mut db, expected)?;
    db.execute_batch("VACUUM")?;
    checkpoint(&db)?;
    close(db)?;
    verify_path(&path, work, expected)?;
    sync_output(&path)?;
    let compact_ns = started.elapsed().as_nanos();
    Ok(json!({
        "commit_ns":commit_ns,"transaction_ns":transaction_ns,"pin_ns":pin_ns,
        "write_period_us":write_period_us,"write_arrivals_ns":write_arrivals_ns,
        "reopen_ns":reopen_ns,"reopen_verify_ns":reopen_verify_ns,
        "oracle_digest":expected.digest,"history_count":expected.retained.len(),
        "version_rows_before_gc":before_gc,"version_rows_after_gc":after_gc,
        "checkpoint_result":checkpoint_result,"checkpoint_ns":checkpoint_ns,
        "backup_ns":backup_ns,"restore_ns":restore_ns,"compact_ns":compact_ns,
        "sizes_live":sizes_live,"sizes_checkpointed":sizes_checkpointed,
        "sizes_closed":sizes_closed,"sizes_compacted":sizes(&path)?,
        "backup_sizes":sizes(&backup)?,"restored_sizes":sizes(&restored)?,
        "settings":settings,"compile_options":options,
    }))
}

fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    ensure!(
        (7..=8).contains(&args.len()),
        "SQLite comparator needs output, six workload parameters and an optional write period"
    );
    let parameter = |index: usize| -> Result<u64> {
        Ok(args[index]
            .to_str()
            .context("UTF-8 parameter required")?
            .parse()?)
    };
    let work = Work {
        commits: parameter(1)?,
        keys: parameter(2)?,
        batch: parameter(3)?,
        payload: parameter(4)?,
        retain_every: parameter(5)?,
        reopens: parameter(6)?,
    };
    work.validate()?;
    let write_period_us = args.get(7).map(|_| parameter(7)).transpose()?;
    ensure!(
        write_period_us.is_none_or(|period| WRITE_PERIOD_US.contains(&period)),
        "write period exceeds the bounded supported range"
    );
    let identity = Connection::open_in_memory()?;
    let version = identity.query_row("SELECT sqlite_version(), sqlite_source_id()", [], |row| {
        Ok([row.get::<_, String>(0)?, row.get::<_, String>(1)?])
    })?;
    close(identity)?;
    let mut output = sqlite_run(
        &PathBuf::from(&args[0]),
        work,
        &work.expected(),
        write_period_us,
    )?;
    output["sqlite_version"] = json!(version[0]);
    output["sqlite_source_id"] = json!(version[1]);
    println!("{output}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::symlink,
        sync::atomic::{AtomicU64, Ordering},
    };

    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "weekend-sqlite-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const WORK: Work = Work {
        commits: 8,
        keys: 5,
        batch: 3,
        payload: 32,
        retain_every: 3,
        reopens: 2,
    };

    #[test]
    fn existing_copy_targets_reject_before_opening_source() {
        let tmp = Scratch::new();
        let destination = tmp.0.join("sentinel");
        let dangling = tmp.0.join("link");
        let missing = tmp.0.join("missing");
        fs::write(&destination, b"preserve-existing-output").unwrap();
        symlink(&missing, &dangling).unwrap();
        let expected = WORK.expected();
        for target in [&destination, &dangling] {
            assert_eq!(
                verified_copy(&missing, target, WORK, &expected)
                    .unwrap_err()
                    .to_string(),
                "copy destination already exists"
            );
        }
        assert_eq!(fs::read(destination).unwrap(), b"preserve-existing-output");
        assert!(!missing.exists());
        assert!(fs::symlink_metadata(dangling).unwrap().is_symlink());
    }

    #[test]
    fn history_survives_reopen_gc_vacuum_backup_and_restore() {
        let tmp = Scratch::new();
        let expected = WORK.expected();
        assert_eq!(
            expected.retained.keys().copied().collect::<Vec<_>>(),
            [3, 6, 8]
        );
        let report = sqlite_run(&tmp.0.join("sqlite"), WORK, &expected, None).unwrap();
        assert_eq!(report["oracle_digest"], expected.digest);
        assert_eq!(report["version_rows_before_gc"], 29);
        assert!(report["version_rows_after_gc"].as_u64().unwrap() < 29);
        assert_eq!(report["sizes_closed"]["-wal"], 0);
        assert_eq!(report["sizes_checkpointed"]["-wal"], 0);
        assert_eq!(report["pin_ns"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn reclamation_setup_errors_preserve_the_callers_transaction_and_history() {
        let tmp = Scratch::new();
        let dir = tmp.0.join("sqlite");
        let expected = WORK.expected();
        let report = sqlite_run(&dir, WORK, &expected, None).unwrap();
        let mut db = connect(&dir.join("backup.sqlite"), false).unwrap();
        db.execute_batch("BEGIN IMMEDIATE").unwrap();
        let error = collect_versions(&mut db, &expected).unwrap_err();
        assert!(
            error.to_string().contains("within a transaction"),
            "{error}"
        );
        assert!(!db.is_autocommit());
        db.execute_batch("ROLLBACK").unwrap();
        for (setup, message, repair) in [
            (
                "CREATE TEMP TABLE keep(k,epoch)",
                "already exists",
                "DROP TABLE temp.keep",
            ),
            (
                "CREATE TEMP VIEW versions AS SELECT k FROM main.versions",
                "no such column",
                "DROP VIEW temp.versions",
            ),
        ] {
            db.execute_batch(setup).unwrap();
            let error = collect_versions(&mut db, &expected).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
            assert!(db.is_autocommit());
            db.execute_batch(repair).unwrap();
            assert_eq!(version_rows(&db).unwrap(), report["version_rows_before_gc"]);
            verify(&db, WORK, &expected).unwrap();
        }
        assert_eq!(
            collect_versions(&mut db, &expected).unwrap(),
            report["version_rows_after_gc"]
        );
        verify(&db, WORK, &expected).unwrap();
    }

    #[test]
    fn indexed_reads_report_missing_keys_and_invalid_storage_types() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE versions(k,epoch,payload)")
            .unwrap();
        let error = read_state(&db, 1).unwrap_err();
        assert!(error.to_string().contains("observed_keys"), "{error}");
        db.execute_batch(LOAD_KEYS).unwrap();
        assert!(read_state(&db, 1).unwrap().is_empty());
        for (values, message) in [
            ("1,0,zeroblob(32)", "noncanonical binary key"),
            ("zeroblob(7),0,zeroblob(32)", "noncanonical binary key"),
            ("zeroblob(8),0,'text'", "Invalid column type"),
            ("zeroblob(8),-1,zeroblob(32)", "out of range"),
        ] {
            db.execute_batch(&format!(
                "DELETE FROM versions; INSERT INTO versions VALUES({values})"
            ))
            .unwrap();
            db.execute_batch(LOAD_KEYS).unwrap();
            let error = read_state(&db, 1).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
        db.execute_batch(
            "DELETE FROM versions; INSERT INTO versions VALUES(zeroblob(8),0,zeroblob(32))",
        )
        .unwrap();
        db.execute_batch(LOAD_KEYS).unwrap();
        assert_eq!(read_state(&db, 1).unwrap(), State::from([(0, vec![0; 32])]));
    }

    #[test]
    fn invalid_catalog_columns_and_last_retained_view_are_reported() {
        let tmp = Scratch::new();
        let dir = tmp.0.join("sqlite");
        let expected = WORK.expected();
        sqlite_run(&dir, WORK, &expected, None).unwrap();
        let db = connect(&dir.join("backup.sqlite"), false).unwrap();
        verify(&db, WORK, &expected).unwrap();
        for (columns, index) in [("'bad' AS id,epoch", 0), ("id,'bad' AS epoch", 1)] {
            db.execute_batch(&format!(
                "CREATE TEMP VIEW retained AS SELECT {columns} FROM main.retained"
            ))
            .unwrap();
            let error = verify(&db, WORK, &expected).unwrap_err();
            assert!(
                matches!(error.downcast_ref::<rusqlite::Error>(),
                Some(rusqlite::Error::InvalidColumnType(i, _, _)) if *i == index),
                "{error}"
            );
            db.execute_batch("DROP VIEW temp.retained").unwrap();
        }
        let mut bad = WORK.expected();
        bad.retained.last_entry().unwrap().get_mut().clear();
        assert_eq!(
            verify(&db, WORK, &bad).unwrap_err().to_string(),
            "retained state mismatch at 8"
        );
        verify(&db, WORK, &expected).unwrap();
    }

    #[test]
    fn refresh_errors_never_reuse_stale_keys_or_discard_versions() {
        let tmp = Scratch::new();
        let dir = tmp.0.join("sqlite");
        let expected = WORK.expected();
        let report = sqlite_run(&dir, WORK, &expected, None).unwrap();
        let mut db = connect(&dir.join("backup.sqlite"), false).unwrap();
        verify(&db, WORK, &expected).unwrap();
        // The existing view can answer every query correctly, but cannot
        // be refreshed by DROP TABLE. Both callers must report this error.
        db.execute_batch(
            "DROP TABLE temp.observed_keys;
            CREATE TEMP VIEW observed_keys AS SELECT DISTINCT k FROM versions;",
        )
        .unwrap();
        for error in [
            verify(&db, WORK, &expected).unwrap_err(),
            collect_versions(&mut db, &expected).unwrap_err(),
        ] {
            assert!(error.downcast_ref::<rusqlite::Error>().is_some());
            assert!(error.to_string().contains("observed_keys"), "{error}");
        }
        assert!(db.is_autocommit());
        assert_eq!(version_rows(&db).unwrap(), report["version_rows_before_gc"]);
        db.execute_batch("DROP VIEW temp.observed_keys").unwrap();
        verify(&db, WORK, &expected).unwrap();
        assert_eq!(
            collect_versions(&mut db, &expected).unwrap(),
            report["version_rows_after_gc"]
        );
        verify(&db, WORK, &expected).unwrap();
    }

    #[test]
    fn reclamation_rolls_back_partial_delete_count_and_commit_failures() {
        let tmp = Scratch::new();
        let dir = tmp.0.join("sqlite");
        let expected = WORK.expected();
        let report = sqlite_run(&dir, WORK, &expected, None).unwrap();
        let path = dir.join("backup.sqlite");
        let mut db = connect(&path, false).unwrap();
        db.execute_batch(
            "PRAGMA foreign_keys=ON;
            CREATE TEMP TABLE parent(id INTEGER PRIMARY KEY);
            CREATE TEMP TABLE child(id REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);",
        )
        .unwrap();
        for (action, message) in [
            ("SELECT RAISE(FAIL,'partial delete')", "partial delete"),
            (
                "INSERT INTO versions VALUES(OLD.k,OLD.epoch,OLD.payload)",
                "GC version count mismatch",
            ),
            (
                "INSERT INTO child VALUES(1)",
                "FOREIGN KEY constraint failed",
            ),
        ] {
            db.execute_batch(&format!(
                "CREATE TEMP TRIGGER fault AFTER DELETE ON versions
                 WHEN OLD.epoch=0 BEGIN {action}; END;"
            ))
            .unwrap();
            let error = collect_versions(&mut db, &expected).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
            assert!(db.is_autocommit());
            db.execute_batch("DROP TRIGGER temp.fault").unwrap();
            assert_eq!(version_rows(&db).unwrap(), report["version_rows_before_gc"]);
            verify(&db, WORK, &expected).unwrap();
        }
        close(db).unwrap();
        let mut db = connect(&path, false).unwrap();
        assert_eq!(version_rows(&db).unwrap(), report["version_rows_before_gc"]);
        assert_eq!(
            collect_versions(&mut db, &expected).unwrap(),
            report["version_rows_after_gc"]
        );
        verify(&db, WORK, &expected).unwrap();
    }

    #[test]
    fn indexed_history_matches_grouped_scan_across_gaps_and_late_keys() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE versions(k BLOB NOT NULL,epoch INTEGER NOT NULL,payload BLOB NOT NULL,
             PRIMARY KEY(k,epoch)) WITHOUT ROWID;",
        )
        .unwrap();
        for (key, epoch) in [(1_u64, 6), (0, 0), (1, 2), (0, 4), (9, 5)] {
            db.execute(
                "INSERT INTO versions VALUES(?,?,?)",
                params![key.to_le_bytes(), epoch, WORK.payload(key, epoch)],
            )
            .unwrap();
        }
        db.execute_batch(LOAD_KEYS).unwrap();
        let mut grouped = db
            .prepare(
                "SELECT v.k,v.payload FROM versions v JOIN
             (SELECT k,MAX(epoch) AS epoch FROM versions WHERE epoch<=? GROUP BY k) x
             USING(k,epoch)",
            )
            .unwrap();
        for epoch in 0..=7 {
            let expected = grouped
                .query_map([epoch], |row| {
                    Ok((u64::from_le_bytes(row.get(0)?), row.get(1)?))
                })
                .unwrap()
                .collect::<rusqlite::Result<State>>()
                .unwrap();
            assert_eq!(read_state(&db, epoch).unwrap(), expected, "epoch {epoch}");
        }
    }

    #[test]
    fn retained_partial_edits_require_the_original_version_epoch() {
        let tmp = Scratch::new();
        let directory = tmp.0.join("sqlite");
        let expected = WORK.expected();
        sqlite_run(&directory, WORK, &expected, None).unwrap();
        let db = connect(&directory.join("main.sqlite"), false).unwrap();
        let key = 2_u64.to_le_bytes();
        // Bookmark 3 inherits key 2 from epoch 2. The current view uses a later edit.
        assert_eq!(expected.retained[&3][&2], WORK.payload(2, 2));
        assert_ne!(expected.current[&2], expected.retained[&3][&2]);
        assert_eq!(
            db.execute("UPDATE versions SET epoch=1 WHERE k=? AND epoch=2", [key])
                .unwrap(),
            1
        );
        db.execute_batch(LOAD_KEYS).unwrap();
        assert_eq!(read_state(&db, WORK.commits).unwrap(), expected.current);
        assert_eq!(
            verify(&db, WORK, &expected).unwrap_err().to_string(),
            "version epoch mismatch for key 2 at 1"
        );
        let mut damaged = WORK.payload(2, 2);
        damaged[16] ^= 1;
        db.execute(
            "UPDATE versions SET epoch=2,payload=? WHERE k=? AND epoch=1",
            params![damaged, key],
        )
        .unwrap();
        assert_eq!(
            verify(&db, WORK, &expected).unwrap_err().to_string(),
            "retained state mismatch at 3"
        );
        close(db).unwrap();
    }

    #[test]
    fn full_oracle_rejects_noncanonical_keys_and_corrupted_state() {
        let work = Work {
            commits: 1,
            keys: 1,
            batch: 1,
            payload: 16,
            retain_every: 1,
            reopens: 1,
        };
        let expected = work.expected();
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE versions(k BLOB,epoch INTEGER,payload BLOB,PRIMARY KEY(k,epoch));
            CREATE TABLE head(epoch INTEGER); CREATE TABLE retained(id INTEGER PRIMARY KEY,epoch INTEGER);
            INSERT INTO head VALUES(1); INSERT INTO retained VALUES(1,1);",
        ).unwrap();
        let data = &expected.current[&0];
        db.execute(
            "INSERT INTO versions VALUES(?,1,?)",
            params![[0_u8; 8], data],
        )
        .unwrap();
        verify(&db, work, &expected).unwrap();
        for key in [vec![0_u8; 1], vec![0_u8; 9]] {
            db.execute("INSERT INTO versions VALUES(?,1,?)", params![key, data])
                .unwrap();
            assert_eq!(
                verify(&db, work, &expected).unwrap_err().to_string(),
                "noncanonical binary key"
            );
            db.execute("DELETE FROM versions WHERE k=?", [key]).unwrap();
        }
        let mut damaged = data.clone();
        damaged[8] ^= 1;
        db.execute("UPDATE versions SET payload=?", [damaged])
            .unwrap();
        assert_eq!(
            verify(&db, work, &expected).unwrap_err().to_string(),
            "current state mismatch"
        );
        db.execute("UPDATE versions SET payload=?", [data]).unwrap();
        db.execute("UPDATE retained SET epoch=0", []).unwrap();
        assert_eq!(
            verify(&db, work, &expected).unwrap_err().to_string(),
            "retained catalog mismatch"
        );
    }

    #[test]
    fn retired_sqlite_controls_map_to_this_binary() {
        let ledger: Value =
            serde_json::from_str(include_str!("../../../xtask/tests/legacy-controls.json"))
                .unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--list", "--format=terse"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        let names = text
            .lines()
            .filter_map(|line| line.strip_suffix(": test"))
            .collect::<BTreeSet<_>>();
        let rows = ledger["controls"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["rust_binary"] == "sqlite-comparator")
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 3);
        for row in rows {
            for test in row["rust"].as_array().unwrap() {
                assert!(
                    names.contains(test.as_str().unwrap()),
                    "missing SQLite control: {test}"
                );
            }
        }
    }
}
