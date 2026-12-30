// Record the workload's own attempt numbers. The pressure loop can still
// reach a real refusal after losing a draft, leaving its final state intact.
#[cfg(test)]
thread_local! {
    static ATTEMPTS: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
}
#[cfg(test)]
fn step(db: &Database, index: u64) -> weekend_db::Transaction<'_> {
    ATTEMPTS.with_borrow_mut(|items| items.push(index));
    db.begin()
}
#[cfg(test)]
fn trial(key: u64, length: usize) -> Vec<u8> {
    ATTEMPTS.with_borrow_mut(|items| items.push(key));
    bytes(key, length)
}

// Per-read receipts distinguish an omitted root or key from successfully
// checking every historical value, even when verification returns unit.
#[cfg(test)]
thread_local! {
    static READS: std::cell::RefCell<Vec<(u64, Option<u64>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
trait RecordRead {
    fn see(&self, c: weekend_db::CollectionId, key: &[u8]) -> weekend_db::Result<Option<Value>>;
    fn req(&self, c: weekend_db::CollectionId, key: &[u8]) -> weekend_db::Result<Option<Value>> {
        let value = self.see(c, key)?;
        assert!(value.is_some());
        Ok(value)
    }
}

#[cfg(all(test, unix))]
trait Filler {
    fn fill(&self, input: &[u8]) -> weekend_db::Result<Value>;
}
#[cfg(all(test, unix))]
impl Filler for Database {
    fn fill(&self, input: &[u8]) -> weekend_db::Result<Value> {
        let result = self.bytes(input);
        if result == Err(Error::Limit) {
            tests_local::FULL.with_borrow_mut(|widths| widths.push(input.len()));
        }
        result
    }
}

#[cfg(test)]
impl RecordRead for Snapshot<'_> {
    fn see(&self, c: weekend_db::CollectionId, key: &[u8]) -> weekend_db::Result<Option<Value>> {
        let value = self.get(c, key)?;
        let id = (key != b"nested").then(|| u64::from_le_bytes(key.try_into().unwrap()));
        READS.with_borrow_mut(|log| log.push((self.revision(), id)));
        Ok(value)
    }
}

#[cfg(all(test, unix))]
thread_local! { static ITEM: std::cell::Cell<usize> = const { std::cell::Cell::new(LARGE_BYTES) }; }
#[cfg(all(test, unix))]
fn item_len() -> usize {
    ITEM.get()
}
#[cfg(test)]
mod tests_local {
    use super::*;
    thread_local! {
        pub(super) static FULL: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub(super) fn required(db: &Database, id: u64) -> Snapshot<'_> {
        let view = db.retained_snapshot(id);
        assert!(view.is_ok());
        view.unwrap()
    }
    // A skipped list step otherwise reaches a type conversion and
    // leaves the exact shape disagreement implicit.
    pub(super) fn first(value: &Value) -> Value {
        let child = value.list_get(0);
        assert!(child.is_ok());
        child.unwrap()
    }
    pub(super) fn leaf(value: &Value) -> &[u8] {
        let leaf = value.as_bytes();
        assert!(leaf.is_ok());
        leaf.unwrap()
    }

    // A sparse tail bounds the number of physical keys needed to hit the
    // real append limit. The eight bookmarks, one subsequent key, refusal
    // and all maintenance operations use 64 KiB records and the real file adapter.
    pub(super) fn padded(path: &Path, limits: Limits) -> weekend_db::Result<Database> {
        drop(Database::create_file(path, limits)?);
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_len((storage::MAX_IMAGE_BYTES - 744 * 1024) as u64)
            .unwrap();
        file.sync_all().unwrap();
        drop(file);
        Database::open_file(path, limits)
    }
    #[test]
    #[cfg(unix)]
    fn sparse_tail_rejects_the_tenth_key_and_preserves_all_eight_bookmarks() {
        let scratch = Scratch::new("reachable-tail");
        ITEM.set(64 * 1024);
        large_case(&scratch.0);
        assert_eq!(ATTEMPTS.take(), (1..=10).collect::<Vec<_>>());
        ITEM.set(LARGE_BYTES);
        let rows = REPORT.take();
        assert_eq!(rows.len(), 7);
        assert!(rows[0].contains(r#""accepted_keys":9,"#));
        for (n, phase) in [
            "natural_image_limit",
            "reopen",
            "reopen",
            "reopen",
            "backup",
            "restore",
            "compact",
        ]
        .into_iter()
        .enumerate()
        {
            assert!(rows[n].starts_with(&format!(r#"{{"phase":"reachable_{phase}","#)));
            assert!(rows[n].contains(r#""retained_count":8,"current_count":9,"revision":18,"oracle_kind":"large","oracle_digest":344542965448506556,"#));
            if (1..=3).contains(&n) {
                assert!(rows[n].contains(&format!(r#""sample":{},"#, n - 1)));
            }
        }
        for file in [
            "reachable.wdb",
            "reachable.backup.wdb",
            "reachable.restored.wdb",
        ] {
            let db = Database::open_file(scratch.0.join(file), limits(LARGE_CORE)).unwrap();
            assert_eq!(db.snapshot().revision(), 18);
            assert_eq!(db.retained_snapshot(8).unwrap().revision(), 16);
            let c = db.collection_id(1);
            assert!(
                db.snapshot()
                    .get(c, &10u64.to_le_bytes())
                    .unwrap()
                    .is_none()
            );
            assert!(
                db.retained_snapshot(8)
                    .unwrap()
                    .get(c, &9u64.to_le_bytes())
                    .unwrap()
                    .is_none()
            );
        }
    }

    #[test]
    fn digest_hashes_every_byte_in_current_then_retained_key_order() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        assert_eq!(digest(&db, true, 0), 0xcbf2_9ce4_8422_2325);
        for (key, bytes) in [(1u64, [1, 2, 3]), (2, [4, 5, 6])] {
            let mut tx = db.begin();
            tx.put(c, &key.to_le_bytes(), &db.bytes(&bytes).unwrap())
                .unwrap();
            assert_eq!(tx.commit(), Ok(2 * key));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(key));
        }
        // FNV-1a over 123456, 123, 123456 (individual bytes, not ASCII).
        assert_eq!(digest(&db, true, 2), 0x4463_1225_2175_c551);
    }

    #[test]
    fn nested_root_is_the_same_with_or_without_catalog_enumeration() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        for epoch in 1..=64 {
            let mut tx = db.begin();
            tx.put(c, b"nested", &nested(&db, epoch)).unwrap();
            assert_eq!(tx.commit(), Ok(2 * epoch));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(epoch));
        }
        let expected: Vec<_> = std::iter::once((129, None))
            .chain((1..=64).map(|id| (2 * id, None)))
            .collect();
        verify_nested(&db, true, 129);
        assert_eq!(READS.take(), expected);
        verify_nested_known(&db, true, 129, false);
        assert_eq!(READS.take(), expected);
        // FNV-1a over the 8192-byte leaves for epochs 64, 1 and 2.
        assert_eq!(digest(&db, false, 2), 0xbfe5_eafe_8928_ac56);
        for id in 1..=64 {
            db.release_retained(id).unwrap();
        }
        READS.take();
        verify_nested(&db, false, 193);
        assert_eq!(READS.take(), [(193, None)]);
        assert_eq!(digest(&db, false, 0), 0x4ac4_1cf4_c011_c6f5);
    }

    #[test]
    fn unexpected_bookmark_fails_catalog_enumeration() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"nested", &nested(&db, 64)).unwrap();
        assert_eq!(tx.commit(), Ok(2));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            verify_nested(&db, false, 3);
        }));
        assert!(failure.is_err(), "accepted an extra retained root");
        let panic = failure.unwrap_err();
        let message = panic.downcast_ref::<String>().unwrap();
        assert!(message.contains("left: [1]") && message.contains("right: []"));
    }
    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("resource-{name}-{}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    thread_local! {
        pub(super) static REPORT: std::cell::RefCell<Vec<String>>=const { std::cell::RefCell::new(Vec::new()) };
    }

    fn assert_row(row: &str, phase: &str, revision: u64, roots: u64, kind: &str, expected: u64) {
        assert!(row.starts_with(&format!("{{\"phase\":\"{phase}\",")));
        assert!(row.contains(&format!("\"retained_count\":{roots},\"current_count\":1,\"revision\":{revision},\"oracle_kind\":\"{kind}\",\"oracle_digest\":{expected},")));
    }
    // Independent FNV-1a expectations over the current leaf followed by
    // leaves in bookmark order. Root 64 occurs twice until release.
    #[test]
    fn nested_pressure_rejects_the_draft_and_compacts_the_other_copy() {
        let scratch = Scratch::new("nested-pressure");
        nested_case(&scratch.0);
        let attempts = ATTEMPTS.take();
        assert!((3..=512).contains(&attempts.len()));
        assert_eq!(attempts, (0..attempts.len() as u64).collect::<Vec<_>>());
        assert_eq!(FULL.take(), [4096, 512, 64, 1]);
        let rows = REPORT.take();
        assert_eq!(rows.len(), 12);
        assert_row(
            &rows[0],
            "nested_first_root",
            3,
            1,
            "nested",
            11_582_251_074_155_391_637,
        );
        let pinned = 10_593_364_300_825_519_773;
        for (row, phase) in rows[1..8].iter().zip([
            "nested_64_roots",
            "nested_reopen",
            "nested_reopen",
            "nested_reopen",
            "draft_pressure",
            "core_limit_rejected",
            "drafts_released_admission_recovers",
        ]) {
            assert_row(row, phase, 129, 64, "nested", pinned);
        }
        for i in 0..3 {
            assert!(rows[2 + i].contains(&format!("\"sample\":{i},")));
        }
        for (row, phase) in rows[8..10].iter().zip([
            "pins_released_admission_recovers",
            "pins_released_reopen_reclaims_cache",
        ]) {
            assert_row(row, phase, 193, 0, "nested", 5_387_462_891_761_944_309);
        }
        assert_row(
            &rows[10],
            "synthetic_exact_image_boundary",
            130,
            64,
            "nested",
            pinned,
        );
        assert!(rows[10].contains("\"file_bytes\":67108864,"));
        assert_row(
            &rows[11],
            "synthetic_compact_reopens_admission",
            130,
            64,
            "nested",
            pinned,
        );
        let original = Database::open_file(scratch.0.join("nested.wdb"), limits(CORE)).unwrap();
        assert_eq!(original.snapshot().revision(), 193);
        assert!(original.retained_ids().unwrap().is_empty());
        assert!(
            original
                .snapshot()
                .get(original.collection_id(1), b"must-not-publish")
                .unwrap()
                .is_none()
        );
        let compacted = Database::open_file(scratch.0.join("zero-tail.wdb"), limits(CORE)).unwrap();
        assert_eq!(compacted.snapshot().revision(), 130);
        for id in 1..=64 {
            assert_eq!(compacted.retained_snapshot(id).unwrap().revision(), 2 * id);
        }
        assert_eq!(compacted.begin().commit(), Ok(131));
    }
    #[cfg(unix)]
    #[test]
    fn parent_requests_one_stack_worker_and_child_never_recurses() {
        let tmp = Scratch::new("dispatch");
        let parent = tmp.0.join("run");
        sim::DIR.set(parent.clone());
        main();
        assert_eq!(sim::CALLS.take(), ["nested", "large", "launch"]);
        assert_eq!(REPORT.take(), [r#"{"complete":true,"cases":4}"#]);
        assert!(parent.is_dir());
        let child = parent.join("stack-worker");
        sim::DIR.set(child.clone());
        sim::CHILD.set(true);
        main();
        assert_eq!(sim::CALLS.take(), ["stack"]);
        assert!(REPORT.take().is_empty());
    }
    #[test]
    fn bounded_stack_report_keeps_the_first_leaf() {
        let scratch = Scratch::new("stack-row");
        let path = scratch.0.join("depth.wdb");
        let db = Database::create_file(&path, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"nested", &nested(&db, 1)).unwrap();
        assert_eq!(tx.commit(), Ok(2));
        db.retain_snapshot(&db.snapshot()).unwrap();
        event("bounded_stack_depth64", &db, &path, 0, "{}");
        let rows = REPORT.take();
        assert_eq!(rows.len(), 1);
        assert_row(
            &rows[0],
            "bounded_stack_depth64",
            3,
            1,
            "stack",
            11_582_251_074_155_391_637,
        );
    }
    #[test]
    fn large_report_includes_all_eight_retained_prefixes() {
        let scratch = Scratch::new("large-row");
        let path = scratch.0.join("reachable.wdb");
        let db = Database::create_file(&path, limits(LARGE_CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for n in 1..=8u64 {
            let mut tx = db.begin();
            tx.put(
                c,
                &n.to_le_bytes(),
                &db.bytes(&bytes(n, 896 * 1024)).unwrap(),
            )
            .unwrap();
            assert_eq!(tx.commit(), Ok(n * 2));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(n));
        }
        drop(db);
        let db = Database::open_file(&path, limits(LARGE_CORE)).unwrap();
        verify_large(&db, 8, 17);
        let mut expected: Vec<_> = (1..=8).map(|k| (17, Some(k))).collect();
        for id in 1..=8 {
            expected.extend((1..=id).map(|k| (2 * id, Some(k))));
        }
        assert_eq!(READS.take(), expected);
        event("reachable_reopen", &db, &path, 0, "{}");
        let rows = REPORT.take();
        assert_eq!(rows.len(), 1);
        // FNV-1a over keys 1..8 then 1, 1..2, ... 1..8, in that order.
        assert!(rows[0].contains(r#""retained_count":8,"current_count":8,"revision":17,"oracle_kind":"large","oracle_digest":15391325994958771881,"#));
    }
}

#[cfg(all(test, unix))]
use sim::Record;
#[cfg(all(test, unix))]
mod sim {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        ffi::OsString,
        os::unix::process::ExitStatusExt,
        path::PathBuf,
        process::{Command, ExitStatus},
    };
    thread_local! {
        pub(super) static DIR: Cell<PathBuf> = Cell::new(PathBuf::new());
        pub(super) static CHILD: Cell<bool> = const { Cell::new(false) };
        pub(super) static CALLS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }
    pub(super) fn args() -> std::vec::IntoIter<OsString> {
        vec!["resource-envelope".into(), DIR.take().into_os_string()].into_iter()
    }
    pub(super) fn id(name: &str) -> Option<&'static str> {
        assert_eq!(name, "WEEKEND_DB_SOURCE_ID");
        Some(option_env!("WEEKEND_DB_SOURCE_ID").unwrap_or("unknown"))
    }
    pub(super) fn flag(name: &str) -> Option<&'static str> {
        assert_eq!(name, "WEEKEND_RESOURCE_STACK_CHILD");
        CHILD.get().then_some("1")
    }
    pub(super) fn stack(dir: &Path) {
        assert!(dir.ends_with("run/stack-worker"));
        CALLS.with_borrow_mut(|events| events.push("stack"));
    }
    pub(super) fn nested(dir: &Path) {
        assert!(dir.is_dir());
        CALLS.with_borrow_mut(|events| events.push("nested"));
    }
    pub(super) fn large(dir: &Path) {
        assert!(dir.is_dir());
        CALLS.with_borrow_mut(|events| events.push("large"));
    }
    pub(super) trait Record {
        fn record(&self) -> std::io::Result<ExitStatus>;
    }
    impl Record for Command {
        fn record(&self) -> std::io::Result<ExitStatus> {
            assert_eq!(self.get_program(), std::env::current_exe()?);
            let args = self.get_args().collect::<Vec<_>>();
            assert_eq!(args.len(), 1);
            assert!(Path::new(args[0]).ends_with("run/stack-worker"));
            assert_eq!(
                self.get_envs().collect::<Vec<_>>(),
                [("WEEKEND_RESOURCE_STACK_CHILD".as_ref(), Some("1".as_ref()))]
            );
            CALLS.with_borrow_mut(|events| events.push("launch"));
            Ok(ExitStatus::from_raw(0))
        }
    }
}

// Capture only the disposable binary's line-oriented metrics. Formatting,
// digests and all storage operations stay in the original event path.
#[cfg(test)]
macro_rules! resource_report {
    ($($arg:tt)*) => {
        crate::tests_local::REPORT.with_borrow_mut(|rows| rows.push(format!($($arg)*)))
    };
}
#[cfg(test)]
use resource_report as println;
