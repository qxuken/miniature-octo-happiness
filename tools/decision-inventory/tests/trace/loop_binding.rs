//! Canonical loop ledger grammar shared by plan validation and replay.
//! Each ordinal is an absolute call index within a fresh fixture process.
pub const EXTRA: usize = 6;

pub fn ordinal(s: &str) -> Option<usize> {
    let n = s.parse::<usize>().ok()?;
    (n < usize::MAX / 10 - 1 && n.to_string() == s).then_some(n)
}

// Count the required *activated* survivors before the final omission.
pub fn survivors(binding: &str) -> Option<usize> {
    let (op, args) = binding.split_once('-')?;
    let mut args = args.split('-');
    let first = ordinal(args.next()?)?;
    match op {
        "prefix" if args.next().is_none() => Some(0),
        "ordered" => {
            let hash = args.next()?;
            (hash.len() == 64
                && hash
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                && args.next().is_none())
            .then_some(0)
        }
        "next" if args.next().is_none() => Some(1),
        "calls" => {
            let mut previous = first;
            let mut count = 0;
            for arg in args {
                let n = ordinal(arg)?;
                if n <= previous || count == EXTRA {
                    return None;
                }
                count += 1;
                previous = n;
            }
            // Keep the shorter, original spelling for adjacent calls.
            (previous > first + 1).then_some(count)
        }
        _ => None,
    }
}

#[test]
fn reject_aliases_and_unreplayable_call_sequences() {
    assert_eq!(survivors("calls-0-2"), Some(1));
    assert_eq!(survivors(&format!("ordered-0-{}", "a".repeat(64))), Some(0));
    assert_eq!(survivors("calls-1-2-4-5-6-7-8"), Some(EXTRA));
    for s in [
        "ordered-0",
        "ordered-0-0",
        &format!("ordered-0-{}-1", "a".repeat(64)),
        &format!("ordered-0-{}", "A".repeat(64)),
        "calls-2",
        "calls-2-3",
        "calls-2-02",
        "calls-0-+2",
        "calls-0-3-3",
        "calls-3-6-5",
        "calls-0-2-",
        "calls-1-2-3-4-5-6-7-8",
        "next-0-2",
        &format!("calls-0-{}", usize::MAX / 10),
    ] {
        assert_eq!(survivors(s), None, "{s}");
    }
}
