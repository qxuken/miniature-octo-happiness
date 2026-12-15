// Compiled only in a disposable unit-test target. The selected operand
// has to succeed naturally. Never supply a value for an actual failure.
use std::{
    any::Any,
    cell::Cell,
    fmt::Display,
    panic::{catch_unwind, resume_unwind},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

const EXPECTED: &str = "WDB propagation sentinel";
const OTHER: &str = "WDB substituted residual";

pub trait Operand {
    fn inject(self, frame: &Frame, site: usize) -> Self;
}

fn error<E: 'static>(text: &'static str) -> Option<E> {
    use std::any::TypeId;
    let ty = TypeId::of::<E>();
    let e: Box<dyn Any> = if ty == TypeId::of::<std::io::Error>() {
        Box::new(std::io::Error::other(text))
    } else if ty == TypeId::of::<String>() {
        Box::new(text.to_owned())
    } else if ty == TypeId::of::<&'static str>() {
        Box::new(text)
    } else if ty == TypeId::of::<Box<dyn std::error::Error>>() {
        Box::new(Box::<dyn std::error::Error>::from(text))
    } else if ty == TypeId::of::<serde_json::Error>() {
        Box::new(serde_json::Error::io(std::io::Error::other(text)))
    } else {
        other_error(ty, text)
    };
    e.downcast::<E>().ok().map(|v| *v)
}

fn choice() -> Option<(usize, usize)> {
    static CHOICE: OnceLock<Option<(usize, usize)>> = OnceLock::new();
    *CHOICE.get_or_init(|| {
        let raw = std::env::var("WDB_REPLAY_SITE").ok()?;
        let (site, mode) = raw.split_once('/')?;
        Some((site.parse().ok()?, mode.parse().ok()?))
    })
}

thread_local! { static FIXTURE: Cell<bool> = const { Cell::new(false) }; }
#[derive(Default)]
pub struct Frame {
    selected: Cell<Option<(usize, usize)>>,
    continued: Cell<bool>,
}
impl<T, E: 'static> Operand for Result<T, E> {
    fn inject(self, frame: &Frame, site: usize) -> Self {
        static USED: AtomicBool = AtomicBool::new(false);
        let Some((selected, mode)) = choice() else {
            return self;
        };
        if site != selected || self.is_err() || !FIXTURE.get() || USED.load(Ordering::Relaxed) {
            return self;
        }
        let Some(fault) = error::<E>(EXPECTED) else {
            return self;
        };
        if USED.swap(true, Ordering::Relaxed) {
            return self;
        }
        frame.selected.set(Some((site, mode)));
        eprintln!("WDB_REPLAY_APPLIED {site}/{mode}");
        let failed = Err(fault);
        match mode {
            0 => self,
            1 => failed,
            2 => failed.or(self),
            3 => failed.map_err(|_| error::<E>(OTHER).unwrap()),
            _ => unreachable!(),
        }
    }
}
impl<T> Operand for Option<T> {
    // Absence has no distinguishable error identity.
    fn inject(self, _: &Frame, _: usize) -> Self {
        self
    }
}

pub trait Outcome {
    fn message(&self) -> Option<String>;
}
impl<T, E: Display> Outcome for Result<T, E> {
    fn message(&self) -> Option<String> {
        self.as_ref().err().map(ToString::to_string)
    }
}
impl<T> Outcome for Option<T> {
    fn message(&self) -> Option<String> {
        self.is_none().then(String::new)
    }
}

fn later(message: &str) -> bool {
    !message.trim().is_empty() && !message.contains(EXPECTED) && !message.contains(OTHER)
}

struct Returned(usize, usize, bool, Option<String>);
impl Frame {
    pub fn after<T>(&self, site: usize, value: T) -> T {
        if self.selected.get().is_some_and(|(id, _)| id == site) {
            self.continued.set(true);
        }
        value
    }
    pub fn finish<T: Outcome>(&self, result: T) -> T {
        if let Some((site, mode)) = self.selected.get() {
            let continued = self.continued.get();
            let message = result.message();
            if mode != 0 {
                // Stop this fault trial at the owner's return. The fixture
                // catches only our private payload, after unwinding its locals.
                resume_unwind(Box::new(Returned(site, mode, continued, message)))
            }
            if continued {
                match message.as_deref() {
                    None => eprintln!("WDB_FLOW {site}/0 continued"),
                    Some(m) if later(m) => eprintln!("WDB_FLOW {site}/0 later {m:?}"),
                    _ => {}
                }
            }
        }
        result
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
    FIXTURE.set(true);
    let result = catch_unwind(body);
    FIXTURE.set(false);
    let failure = match result {
        Ok(v) => return v,
        Err(e) => e,
    };
    let Returned(site, mode, continued, message) = *failure
        .downcast::<Returned>()
        .unwrap_or_else(|other| resume_unwind(other));
    let observed = match (continued, message.as_deref()) {
        (true, None) => "continued".to_owned(),
        (true, Some(m)) if later(m) => format!("later {m:?}"),
        (false, Some(EXPECTED)) => "propagated".to_owned(),
        (false, Some(OTHER)) => "substituted".to_owned(),
        _ => "other".to_owned(),
    };
    eprintln!("WDB_FLOW {site}/{mode} {observed}");
    assert_eq!(
        (continued, message.as_deref()),
        (false, Some(EXPECTED)),
        "WDB_OWNER_RESIDUAL {site}/{mode}"
    );
    T::done()
}
