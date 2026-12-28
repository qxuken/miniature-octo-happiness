// Only compiled into a separate test binary. A fresh process selects
// exactly one site and one operand. The ordinary baseline selects none.
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

fn choice() -> Option<(usize, usize)> {
    static CHOICE: OnceLock<Option<(usize, usize)>> = OnceLock::new();
    *CHOICE.get_or_init(|| {
        let raw = std::env::var("WDB_REPLAY_SITE").ok()?;
        let (a, b) = raw.split_once('/')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    })
}
pub fn selected(site: usize, slot: usize) -> bool {
    static USED: AtomicBool = AtomicBool::new(false);
    if choice() != Some((site, slot)) || USED.swap(true, Ordering::Relaxed) {
        return false;
    }
    eprintln!("WDB_REPLAY_APPLIED {site}/{slot}");
    true
}

// Call only on a successful binding or a real operand evaluation. An
// unrelated selector cannot advance the counter, even within this site.
pub fn gate(site: usize, slot: usize) -> bool {
    const SHIFT: u32 = usize::BITS - 4;
    let Some((id, key)) = choice() else {
        return false;
    };
    if site != id || key & ((1 << SHIFT) - 1) != slot {
        return false;
    }
    let index = match key >> SHIFT {
        0 => return selected(site, slot),
        4 => 1,
        5 => 2,
        6 => 3,
        1..=3 => (key >> SHIFT) + 3,
        7 => 7,
        10..=13 => (key >> SHIFT) - 2,
        _ => return false,
    };
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    SEEN.fetch_add(1, Ordering::Relaxed) == index && selected(site, key)
}

pub fn flip(site: usize, slot: usize, b: bool) -> bool {
    // The high bit alone selects the first
    // opposite outcome at this operand. Unrelated calls cannot seed it.
    let transition = slot | (1 << (usize::BITS - 1));
    if choice() == Some((site, transition)) {
        static FIRST: OnceLock<bool> = OnceLock::new();
        return b ^ (*FIRST.get_or_init(|| b) != b && selected(site, transition));
    }
    b ^ gate(site, slot)
}

pub fn omit<I: IntoIterator>(site: usize, iter: I) -> impl Iterator<Item = I::Item> {
    let mut iter = iter.into_iter();
    std::iter::from_fn(move || {
        let first = iter.next()?;
        if selected(site, 0) {
            iter.next()
        } else {
            Some(first)
        }
    })
}

// Never invent a successful value. A residual has to be constructible
// in the concrete type, otherwise the site stays unmodified.
pub trait Reject {
    fn reject(self, site: usize) -> Self;
}
impl<T, E: 'static> Reject for Result<T, E> {
    fn reject(self, site: usize) -> Self {
        if self.is_ok() && choice() == Some((site, 0)) {
            let error: Box<dyn std::any::Any> =
                if std::any::TypeId::of::<E>() == std::any::TypeId::of::<std::io::Error>() {
                    Box::new(std::io::Error::other("injected Tier A residual"))
                } else if std::any::TypeId::of::<E>()
                    == std::any::TypeId::of::<std::num::ParseIntError>()
                {
                    Box::new("invalid".parse::<u64>().unwrap_err())
                } else if std::any::TypeId::of::<E>() == std::any::TypeId::of::<String>() {
                    Box::new("injected Tier A residual".to_owned())
                } else {
                    other_error()
                };
            if let Ok(value) = error.downcast::<E>()
                && selected(site, 0)
            {
                return Err(*value);
            }
        }
        self
    }
}
impl<T> Reject for Option<T> {
    fn reject(self, site: usize) -> Self {
        self.filter(|_| !selected(site, 0))
    }
}

// A failed check that returns unit can also be dropped without
// synthesizing a payload. Other Result types use the fallback.
pub struct Check<T>(pub Option<T>);
pub trait Accept {
    type Output;
    fn accept(self, site: usize) -> Self::Output;
}
impl<E> Accept for &mut Check<Result<(), E>> {
    type Output = Result<(), E>;
    fn accept(self, site: usize) -> Self::Output {
        let v = self.0.take().unwrap();
        if v.is_err() && selected(site, 1) {
            Ok(())
        } else {
            v
        }
    }
}
impl<T> Accept for &mut &mut Check<T> {
    type Output = T;
    fn accept(self, _: usize) -> T {
        self.0.take().unwrap()
    }
}
