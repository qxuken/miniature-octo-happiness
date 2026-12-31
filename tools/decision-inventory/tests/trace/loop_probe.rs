// Only in disposable test binaries. A loop body must actually run, then fall
// through the loop after the iterator reported exhaustion.
use std::{
    cell::Cell,
    panic::{catch_unwind, resume_unwind},
    sync::OnceLock,
};

thread_local! {
    static ACTIVE:Cell<bool>=const {Cell::new(false)};
    static NEXT:Cell<usize>=const {Cell::new(0)};
    static DONE:Cell<bool>=const {Cell::new(false)};
}

#[derive(Default)]
pub struct Frame {
    selected: Option<(usize, usize, usize)>,
    pulled: Cell<usize>,
    visited: Cell<usize>,
    first: Cell<usize>,
    exhausted: Cell<bool>,
}

struct Returned(usize, usize, usize, usize, usize);

impl Frame {
    pub fn new(site: usize) -> Self {
        Self::select(site, false)
    }
    pub fn worker(site: usize) -> Self {
        Self::select(site, true)
    }
    fn select(site: usize, worker: bool) -> Self {
        static CHOICE: OnceLock<Option<(usize, usize)>> = OnceLock::new();
        let mut frame = Self::default();
        let Some((chosen, slot)) = *CHOICE.get_or_init(|| {
            let raw = std::env::var("WDB_REPLAY_SITE").ok()?;
            let (a, b) = raw.split_once('/')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        }) else {
            return frame;
        };
        if site != chosen || DONE.get() {
            return frame;
        }
        // Only the three scoped soak loops use this constructor. Each is
        // entered after the barrier, and the caller propagates the original
        // prefix payload over an explicit join. Keep ACTIVE caller-local.
        if worker {
            use std::sync::atomic::{AtomicBool, Ordering};
            static CLAIMED: AtomicBool = AtomicBool::new(false);
            thread_local! { static OWNER: Cell<bool> = const { Cell::new(false) }; }
            if ACTIVE.get()
                || std::thread::current().name()
                    != Some("tests_local::paired_workers_stop_after_complete_reads")
            {
                return frame;
            }
            if !OWNER.get() {
                if CLAIMED.swap(true, Ordering::Relaxed) {
                    return frame;
                }
                OWNER.set(true);
            }
        }
        if worker || ACTIVE.get() {
            let n = NEXT.get();
            NEXT.set(n + 1);
            if slot == 0 || slot / 10 == n || (slot % 10 == 7 && n > slot / 10) {
                frame.selected = Some((site, slot, n));
            }
        }
        frame
    }
    pub fn items<I: IntoIterator>(&self, source: I) -> impl Iterator<Item = I::Item> {
        let mut iter = source.into_iter();
        // Only finish() can establish exhaustion. Ordered rejection trials
        // report entry separately, before the real body can return early.
        if let Some((site, slot, _)) = self.selected
            && matches!(slot % 10, 1..=5 | 8)
        {
            eprintln!("WDB_REPLAY_APPLIED {site}/{slot}");
        }
        std::iter::from_fn(move || {
            let Some((site, slot, n)) = self.selected else {
                return iter.next();
            };
            let mode = slot % 10;
            // Repeat first-item omission without the prefix limit. Reject
            // this control if execution ever requests another item.
            if mode == 8 {
                if self.pulled.get() == 0 {
                    iter.next()?;
                    self.pulled.set(1);
                } else {
                    eprintln!("WDB_CONTINUED {site}/{slot}");
                }
                let item = iter.next()?;
                self.pulled.set(self.pulled.get() + 1);
                return Some(item);
            }
            // The final trial runs the entire fixture. No prefix bound,
            // synthetic return or assertion in the probe can kill it.
            if mode == 6 || mode == 7 {
                let item = iter.next()?;
                self.pulled.set(self.pulled.get() + 1);
                // Mode 7 skips short calls. Even with recursive calls, only
                // the first frame to pull a second item may omit it.
                if self.pulled.get() == 2 && !DONE.replace(true) {
                    eprintln!("WDB_REPLAY_APPLIED {site}/{slot}");
                    if mode == 7 {
                        eprintln!("WDB_LOOP {site}/{slot} {n}");
                    }
                    return iter.next();
                }
                return Some(item);
            }
            let limit = match mode {
                0 => usize::MAX,
                1 => 0,
                2 => 1,
                3..=5 => 2,
                _ => unreachable!(),
            };
            while self.pulled.get() < limit {
                let Some(value) = iter.next() else { break };
                self.pulled.set(self.pulled.get() + 1);
                if (mode == 4 && self.pulled.get() == 1) || (mode == 5 && self.pulled.get() == 2) {
                    continue;
                }
                return Some(value);
            }
            self.exhausted.set(true);
            None
        })
    }
    pub fn enter(&self) {
        if let Some((site, slot, _)) = self.selected {
            if self.visited.get() == 0 {
                self.first.set(self.pulled.get())
            }
            self.visited.set(self.visited.get() + 1);
            if matches!(slot % 10, 4 | 8) {
                eprintln!(
                    "WDB_ENTRY {site}/{slot} {}/{}/{}",
                    self.pulled.get(),
                    self.visited.get(),
                    self.first.get()
                );
            }
        }
    }
    pub fn finish_break(&self) {
        if let Some((site, 0, 0)) = self.selected {
            if !self.exhausted.get() && self.pulled.get() > 2 && !DONE.replace(true) {
                assert_eq!(self.pulled.get(), self.visited.get());
                eprintln!("WDB_REPLAY_APPLIED {site}/0");
                eprintln!("WDB_BREAK {site}/0 {}", self.visited.get());
            }
            return;
        }
        self.finish();
    }
    pub fn finish(&self) {
        let Some((site, slot, n)) = self.selected else {
            return;
        };
        if matches!(slot % 10, 4 | 8) && !self.exhausted.get() {
            eprintln!("WDB_BREAK {site}/{slot}");
        }
        if DONE.get() || !self.exhausted.get() {
            return;
        }
        let len = self.pulled.get();
        if slot == 0 && len < 2 {
            return;
        }
        DONE.set(true);
        if slot == 0 {
            eprintln!("WDB_REPLAY_APPLIED {site}/{slot}");
            assert_eq!(len, self.visited.get());
            eprintln!("WDB_LOOP {site}/0 {n}");
        } else {
            resume_unwind(Box::new(Returned(
                site,
                slot,
                len,
                self.visited.get(),
                self.first.get(),
            )))
        }
    }
}

pub trait Completion {
    fn done() -> Self;
}
impl Completion for () {
    fn done() {}
}
impl<E> Completion for Result<(), E> {
    fn done() -> Self {
        Ok(())
    }
}
pub fn fixture<T: Completion>(body: impl FnOnce() -> T + std::panic::UnwindSafe) -> T {
    NEXT.set(0);
    DONE.set(false);
    ACTIVE.set(true);
    let result = catch_unwind(body);
    ACTIVE.set(false);
    let failure = match result {
        Ok(v) => return v,
        Err(e) => e,
    };
    let Returned(site, slot, pulled, visited, first) = *failure
        .downcast::<Returned>()
        .unwrap_or_else(|e| resume_unwind(e));
    let expected = match slot % 10 {
        1 => 0,
        2 => 1,
        3..=5 => 2,
        _ => unreachable!(),
    };
    eprintln!("WDB_LOOP {site}/{slot} {pulled}/{visited}/{first}");
    assert_eq!(
        (pulled, visited, first),
        (expected, expected, usize::from(expected > 0)),
        "WDB_ITERATION {site}/{slot}"
    );
    T::done()
}
