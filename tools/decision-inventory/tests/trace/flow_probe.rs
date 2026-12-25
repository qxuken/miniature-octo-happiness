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
    } else if ty == TypeId::of::<Box<dyn std::error::Error + Send + Sync>>() {
        Box::new(Box::<dyn std::error::Error + Send + Sync>::from(text))
    } else {
        other_error(ty, text)
    };
    e.downcast::<E>().ok().map(|v| *v)
}

// Some standard errors have no message constructor. Obtain two distinct
// errors from real library operations. Compare the complete Display string
// after the owner's conversion, and reject collisions with a later failure.
struct Faults<E> {
    expected: E,
    substituted: E,
    labels: [String; 2],
}

fn pair<E: 'static, T: Display + 'static>(expected: T, substituted: T) -> Option<Faults<E>> {
    let labels = [expected.to_string(), substituted.to_string()];
    if labels[0] == labels[1] || !labels.iter().all(|s| later(s)) {
        return None;
    }
    let convert = |v: T| {
        (Box::new(v) as Box<dyn Any>)
            .downcast::<E>()
            .ok()
            .map(|v| *v)
    };
    Some(Faults {
        expected: convert(expected)?,
        substituted: convert(substituted)?,
        labels,
    })
}
fn faults<E: 'static>() -> Option<Faults<E>> {
    use std::any::TypeId;
    let ty = TypeId::of::<E>();
    if let Some(values) = target_faults::<E>() {
        return Some(values);
    }
    if ty == TypeId::of::<std::num::ParseIntError>() {
        return pair(
            "".parse::<u64>().unwrap_err(),
            "x".parse::<u64>().unwrap_err(),
        );
    }
    if ty == TypeId::of::<std::str::Utf8Error>() || ty == TypeId::of::<std::string::FromUtf8Error>()
    {
        let invalid = |n| {
            let mut bytes = vec![b'x'; n];
            bytes.push(0xff);
            String::from_utf8(bytes).unwrap_err()
        };
        let (a, b) = (invalid(13), invalid(23));
        return if ty == TypeId::of::<std::str::Utf8Error>() {
            pair(a.utf8_error(), b.utf8_error())
        } else {
            pair(a, b)
        };
    }
    if ty == TypeId::of::<std::ffi::NulError>() {
        let invalid = |n| {
            std::ffi::CString::new(vec![1; n].into_iter().chain([0]).collect::<Vec<_>>())
                .unwrap_err()
        };
        return pair(invalid(13), invalid(23));
    }
    Some(Faults {
        expected: error(EXPECTED)?,
        substituted: error(OTHER)?,
        labels: [EXPECTED.into(), OTHER.into()],
    })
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
    labels: Cell<Option<[String; 2]>>,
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
        let Some(fault) = faults::<E>() else {
            return self;
        };
        if USED.swap(true, Ordering::Relaxed) {
            return self;
        }
        frame.selected.set(Some((site, mode)));
        eprintln!("WDB_REPLAY_APPLIED {site}/{mode}");
        frame.labels.set(Some(fault.labels));
        let failed = Err(fault.expected);
        match mode {
            0 => self,
            1 => failed,
            2 => failed.or(self),
            3 => failed.map_err(|_| fault.substituted),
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

// Preserve the callback verdict at its own return, but let its controller
// retire any helper before delivering the verdict to the fixture.
#[derive(Default)]
pub struct Pending(Cell<Option<Returned>>);
impl Pending {
    pub fn retired<T>(&self, value: T) -> T {
        if let Some(event) = self.0.take() {
            resume_unwind(Box::new(event));
        }
        value
    }
}

impl Frame {
    pub fn after<T>(&self, site: usize, value: T) -> T {
        if self.selected.get().is_some_and(|(id, _)| id == site) {
            self.continued.set(true);
        }
        value
    }
    pub fn finish<T: Outcome>(&self, result: T) -> T {
        self.record(result, None)
    }
    pub fn callback<T: Outcome>(&self, pending: &Pending, result: T) -> T {
        self.record(result, Some(pending))
    }
    fn record<T: Outcome>(&self, result: T, pending: Option<&Pending>) -> T {
        if let Some((site, mode)) = self.selected.get() {
            let continued = self.continued.get();
            let [expected, substituted] = self.labels.take().unwrap();
            let message = result.message().map(|s| {
                if s == expected {
                    EXPECTED.to_owned()
                } else if s == substituted {
                    OTHER.to_owned()
                } else {
                    s
                }
            });
            if mode != 0 {
                let event = Returned(site, mode, continued, message);
                if let Some(pending) = pending {
                    assert!(pending.0.replace(Some(event)).is_none());
                    return result;
                }
                resume_unwind(Box::new(event))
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
