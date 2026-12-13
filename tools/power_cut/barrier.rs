//! Observe publication flushes without changing native I/O or transfer windows.
use super::Result;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use weekend_db::storage::{ByteStore, FileStore};

#[derive(Default)]
struct State {
    armed: bool,
    flushes: usize,
    cut: Option<(usize, bool)>,
}

#[derive(Default, Clone)]
pub struct Hook(Arc<Mutex<State>>);

fn boundary(phase: &str) -> Result<Option<(usize, bool)>> {
    if matches!(phase, "ack" | "complete") {
        return Ok(None);
    }
    for n in 1..=3 {
        for (prefix, after) in [("before", false), ("after", true)] {
            if phase == format!("{prefix}-{n}") {
                return Ok(Some((n, after)));
            }
        }
    }
    Err("phase must be complete, ack, before-1..3 or after-1..3".into())
}
pub fn validate(phase: &str) -> Result<()> {
    boundary(phase).map(|_| ())
}
impl Hook {
    pub fn arm(&self, phase: &str) -> Result<()> {
        *self.0.lock().unwrap() = State {
            armed: true,
            flushes: 0,
            cut: boundary(phase)?,
        };
        Ok(())
    }
    pub fn finished(&self) -> Result<()> {
        let mut state = self.0.lock().unwrap();
        state.armed = false;
        if state.flushes != 3 {
            return Err("publication did not issue exactly three flushes".into());
        }
        Ok(())
    }
}
pub struct Observed(FileStore, Hook);
pub fn open(path: &Path) -> Result<(Observed, Hook)> {
    let hook = Hook::default();
    Ok((Observed(FileStore::open(path)?, hook.clone()), hook))
}
fn park_if(cut: Option<(usize, bool)>, n: usize, after: bool) -> weekend_db::Result<()> {
    if cut == Some((n, after)) {
        let side = if after { "after" } else { "before" };
        super::report(format_args!("BOUNDARY {side}-{n}")).map_err(|_| weekend_db::Error::Io)?;
        loop {
            std::thread::park();
        }
    }
    Ok(())
}
impl ByteStore for Observed {
    fn read_window(&self) -> usize {
        self.0.read_window()
    }
    fn write_window(&self) -> usize {
        self.0.write_window()
    }
    fn lock(&mut self) -> weekend_db::Result<()> {
        self.0.lock()
    }
    fn unlock(&mut self) {
        self.0.unlock();
    }
    fn verify_binding(&mut self) -> weekend_db::Result<()> {
        self.0.verify_binding()
    }
    fn length(&mut self) -> weekend_db::Result<u64> {
        self.0.length()
    }
    fn read(&mut self, pos: u64, out: &mut [u8]) -> weekend_db::Result<usize> {
        self.0.read(pos, out)
    }
    fn write(&mut self, pos: u64, data: &[u8]) -> weekend_db::Result<usize> {
        self.0.write(pos, data)
    }
    fn sync(&mut self) -> weekend_db::Result<()> {
        let (n, cut) = {
            let mut state = self.1.0.lock().unwrap();
            if !state.armed {
                drop(state);
                return self.0.sync();
            }
            state.flushes += 1;
            (state.flushes, state.cut)
        };
        park_if(cut, n, false)?;
        self.0.sync()?;
        park_if(cut, n, true)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_select_the_requested_flush_and_invalid_rearming_preserves_it() {
        let hook = Hook::default();
        for (phase, cut) in [
            ("ack", None),
            ("complete", None),
            ("before-1", Some((1, false))),
            ("after-1", Some((1, true))),
            ("before-2", Some((2, false))),
            ("after-2", Some((2, true))),
            ("before-3", Some((3, false))),
            ("after-3", Some((3, true))),
        ] {
            hook.arm(phase).unwrap();
            assert_eq!(hook.0.lock().unwrap().cut, cut, "{phase}");
        }
        for phase in ["before-0", "after-4", "after", ""] {
            assert!(hook.arm(phase).is_err(), "{phase}");
            assert_eq!(hook.0.lock().unwrap().cut, Some((3, true)));
        }
    }

    #[test]
    fn only_armed_native_flushes_count_and_sync_errors_reach_the_caller() {
        let path = std::env::temp_dir().join(format!("wdb-observed-{}", std::process::id()));
        let error = open(&path).err().expect("missing file");
        assert_eq!(error.downcast_ref(), Some(&weekend_db::Error::NotFound));
        std::fs::File::create_new(&path).unwrap();
        struct RemoveFile<'a>(&'a Path);
        impl Drop for RemoveFile<'_> {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(self.0);
            }
        }
        let _cleanup = RemoveFile(&path);
        let (mut store, hook) = open(&path).unwrap();
        store.lock().unwrap();
        for count in [2, 3, 4] {
            store.sync().unwrap();
            hook.arm("complete").unwrap();
            for _ in 0..count {
                store.sync().unwrap();
            }
            assert_eq!(hook.finished().is_ok(), count == 3, "{count}");
            store.sync().unwrap();
            assert_eq!(hook.0.lock().unwrap().flushes, count);
        }
        store.unlock();
        hook.arm("ack").unwrap();
        assert_eq!(store.sync(), Err(weekend_db::Error::Io));
    }
}
