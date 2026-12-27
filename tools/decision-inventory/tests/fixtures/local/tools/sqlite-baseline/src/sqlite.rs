// A fresh SQLite database can already default to 4096. Observe the actual
// page-size request as well as checking the resulting value.
#[cfg(test)]
thread_local! {
    static REQUESTS: std::cell::RefCell<Vec<i32>> = const { std::cell::RefCell::new(Vec::new()) };
}
#[cfg(test)]
trait PageSize {
    fn set_page(&self, schema: Option<&str>, key: &str, bytes: i32) -> rusqlite::Result<()>;
}
#[cfg(test)]
impl PageSize for Connection {
    fn set_page(&self, schema: Option<&str>, key: &str, bytes: i32) -> rusqlite::Result<()> {
        self.pragma_update(schema, key, bytes)?;
        REQUESTS.with_borrow_mut(|requests| requests.push(bytes));
        Ok(())
    }
}
#[cfg(test)]
mod tests_local {
    use super::*;
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Result<Self> {
            let dir = std::env::temp_dir().join(format!("sqlite-{name}-{}", std::process::id()));
            fs::create_dir(&dir)?;
            Ok(Self(dir))
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn sqlite_settings_and_reopen_do_not_recreate_missing_files() -> Result<()> {
        let tmp = Scratch::new("flags")?;
        let db = tmp.0.join("file");
        assert!(connect(&db, false).is_err());
        assert!(!db.exists());
        for create in [true, false] {
            let opened = connect(&db, create);
            assert!(opened.is_ok());
            let db = opened?;
            assert_eq!(
                db.pragma_query_value(None, "fullfsync", |r| r.get::<_, i64>(0))?,
                1
            );
            assert_eq!(
                db.pragma_query_value(None, "page_size", |r| r.get::<_, i64>(0))?,
                4096
            );
            close(db)?;
            assert_eq!(REQUESTS.take(), if create { vec![4096] } else { vec![] });
        }
        Ok(())
    }
    #[test]
    fn sqlite_size_counts_wal_and_only_defaults_missing_files() -> Result<()> {
        let tmp = Scratch::new("account")?;
        let db = tmp.0.join("file");
        fs::write(&db, b"12345")?;
        fs::write(tmp.0.join("file-wal"), b"abc")?;
        let measured = sizes(&db);
        assert!(measured.is_ok());
        assert_eq!(measured?, json!({"main":5,"-wal":3,"-shm":0}));
        let invalid = sizes(&db.join("not-a-directory"));
        assert_eq!(
            invalid
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind()),
            Some(std::io::ErrorKind::NotADirectory)
        );
        Ok(())
    }
    #[test]
    fn sqlite_versions_retain_untouched_keys_and_the_final_batch() -> Result<()> {
        let tmp = Scratch::new("history")?;
        let work = Work {
            commits: 3,
            keys: 7,
            batch: 2,
            payload: 16,
            retain_every: 2,
            reopens: 2,
        };
        let expected = work.expected();
        // Three two-key updates rotate through (2,3), (4,5), then (6,0).
        assert_eq!(expected.digest, 13_295_722_047_526_087_815);
        let output = sqlite_run(&tmp.0.join("run"), work, &expected, None);
        assert!(output.is_ok(), "{output:?}");
        let row = output?;
        assert_eq!(row["version_rows_before_gc"], 13);
        assert_eq!(row["version_rows_after_gc"], 9);
        assert_eq!(row["history_count"], 2);
        assert_eq!(row["settings"]["fullfsync"], 1);
        assert_eq!(row["checkpoint_result"], json!([0, 0, 0]));
        Ok(())
    }
}
