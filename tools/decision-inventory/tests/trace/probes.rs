// Compiled only in a disposable, instrumented copy. Each outcome is written once.
use std::{collections::BTreeSet, io::Write, sync::Mutex};
static SEEN: Mutex<BTreeSet<(usize, u32)>> = Mutex::new(BTreeSet::new());
pub fn hit(id: usize, value: u32) {
    // A hot loop can process tens of millions of bytes. Repeated
    // outcomes need neither a global lock nor file I/O.
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static LAST: [AtomicU32; COUNT] = [const { AtomicU32::new(u32::MAX) }; COUNT];
    if LAST[id].load(Relaxed) == value {
        return;
    }
    LAST[id].store(value, Relaxed);
    let mut seen = SEEN.lock().unwrap();
    if seen.insert((id, value)) {
        let thread = std::thread::current();
        let test = thread.name().unwrap_or("unnamed");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(env!("R1_EVENTS"))
            .unwrap();
        let line = format!("{id}\t{value}\t{test:?}\n");
        file.write_all(line.as_bytes()).unwrap();
    }
}

pub trait Status {
    fn continues(&self) -> bool;
}
impl<T, E> Status for Result<T, E> {
    fn continues(&self) -> bool {
        self.is_ok()
    }
}
impl<T> Status for Option<T> {
    fn continues(&self) -> bool {
        self.is_some()
    }
}
pub fn residual<T: Status>(id: usize, v: T) -> T {
    hit(id, v.continues() as u32);
    v
}

pub fn items<I: IntoIterator>(id: usize, iter: I) -> impl Iterator<Item = I::Item> {
    let mut iter = iter.into_iter();
    let mut count = 0;
    std::iter::from_fn(move || {
        let v = iter.next();
        if v.is_some() {
            count = (count + 1).min(2);
            hit(id, count);
        } else {
            hit(id, count + 3);
        }
        v
    })
}

pub fn atom(row: &std::cell::Cell<u32>, pos: u32, value: bool) -> bool {
    row.set(row.get() | ((1 + value as u32) << (2 * pos + 1)));
    value
}

pub fn verdict(id: usize, row: u32, value: bool) -> bool {
    hit(id, row | value as u32);
    value
}
