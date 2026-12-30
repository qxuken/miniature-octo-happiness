//! Canonical loop ledger grammar shared by plan validation and replay.
//! Each ordinal is an absolute call index within a fresh fixture process.
pub const EXTRA: usize = 6;

// These pressure workloads require a real refusal before the range ends.
pub fn break_witness(id: &str) -> Option<&'static str> {
    match id {
        "weekend-resource-envelope::weekend-resource-envelope:tools/resource-envelope/src/main.rs:12849:12852:for_iteration" => {
            Some("tests_local::sparse_tail_rejects_the_tenth_key_and_preserves_all_eight_bookmarks")
        }
        "weekend-resource-envelope::weekend-resource-envelope:tools/resource-envelope/src/main.rs:7371:7374:for_iteration" => {
            Some("tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy")
        }
        _ => None,
    }
}

pub fn matches_exit(id: &str, binding: &str, test: &str) -> bool {
    match break_witness(id) {
        Some(name) => binding == "break-0" && test == name,
        None => !binding.starts_with("break-"),
    }
}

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
        "break" if first == 0 && args.next().is_none() => Some(0),
        "prefix" if args.next().is_none() => Some(0),
        "ordered" | "caught" => {
            let hash = args.next()?;
            (hash.len() == 64
                && hash
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)))
            .then_some(())?;
            match args.next() {
                None if op == "ordered" || first == 0 => Some(0),
                Some("calls") if op == "ordered" => later(first, args, true),
                _ => None,
            }
        }
        "next" if args.next().is_none() => Some(1),
        // Keep the shorter, original spelling for adjacent calls.
        "calls" => later(first, args, false),
        _ => None,
    }
}

fn later<'a>(first: usize, args: impl Iterator<Item = &'a str>, ordered: bool) -> Option<usize> {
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
    (count > 0 && (ordered || previous > first + 1)).then_some(count)
}

#[test]
fn reject_aliases_and_unreplayable_call_sequences() {
    assert_eq!(survivors("break-0"), Some(0));
    assert_eq!(survivors("break-1"), None);
    assert!(!matches_exit("other", "break-0", "fixture"));
    assert_eq!(survivors("calls-0-2"), Some(1));
    let hash = "a".repeat(64);
    assert_eq!(survivors(&format!("caught-0-{hash}")), Some(0));
    assert_eq!(survivors(&format!("ordered-0-{hash}")), Some(0));
    assert_eq!(survivors(&format!("ordered-0-{hash}-calls-1")), Some(1));
    assert_eq!(survivors(&format!("ordered-3-{hash}-calls-4-6")), Some(2));
    assert_eq!(survivors("calls-1-2-4-5-6-7-8"), Some(EXTRA));
    for s in [
        "caught-0",
        &format!("caught-1-{hash}"),
        &format!("caught-0-{hash}-calls-1"),
        &format!("ordered-0-{hash}-calls"),
        &format!("ordered-1-{hash}-calls-1"),
        &format!("ordered-0-{hash}-calls-1-1"),
        &format!("ordered-0-{hash}-calls-1-2-3-4-5-6-7"),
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
