// Keep every test witness even when two tests produce the same outcome.
use std::{cell::RefCell, collections::BTreeSet, io::Write, sync::Mutex};
thread_local! {
    static LAST:[std::cell::Cell<u32>;COUNT]=const{[const{std::cell::Cell::new(u32::MAX)};COUNT]};
    static SEEN:RefCell<BTreeSet<(usize,u32)>>=const{RefCell::new(BTreeSet::new())};
}
static WRITER: Mutex<()> = Mutex::new(());
pub fn hit(id: usize, value: u32) {
    if LAST.with(|last| last[id].replace(value) == value) {
        return;
    }
    if SEEN.with(|seen| seen.borrow_mut().insert((id, value))) {
        let _guard = WRITER.lock().unwrap();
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

pub fn chain(id: usize, width: usize, passed: usize) {
    let mut row = u32::from(passed >= width);
    for i in 0..width.min(passed + 1) {
        row |= (1 + u32::from(i < passed)) << (2 * i + 1);
    }
    hit(id, row);
}

pub fn pattern(id: usize, index: usize, passed: usize) {
    if passed >= index {
        hit(id, u32::from(passed > index));
    }
}
