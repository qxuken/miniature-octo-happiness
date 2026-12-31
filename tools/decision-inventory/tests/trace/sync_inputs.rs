//! Admit only the named, bounded synchronization fixtures. The original
//! barrier count, channel operations, stop ordering and join calls stay put.
use super::Value;

const MODEL: &str = "tools/atomic-model/src/main.rs";
const SOAK: &str = "tools/soak/src/main.rs";
const COMPOUND: &str = "tools/resource-envelope/src/compound.rs";

pub(super) fn fixture(d: &Value) -> Option<&'static str> {
    if !cfg!(unix) {
        return None;
    }
    let file = d["location"]["file"].as_str()?;
    let (target, owner) = match file {
        MODEL => ("weekend-atomic-model::weekend-atomic-model", "main"),
        SOAK => ("weekend-native-soak::weekend-native-soak", "main"),
        COMPOUND => (
            "weekend-resource-envelope::weekend-compound-resource",
            "faults",
        ),
        _ => return None,
    };
    if d["target"] != target || d["owner"] != owner || d["conditions"].as_array()?.len() != 1 {
        return None;
    }
    match (
        file,
        d["kind"].as_str()?,
        d["location"]["line"].as_u64()?,
        d["conditions"][0]["source"].as_str()?,
    ) {
        (MODEL, "for_iteration", 85, "threads") => Some("tests_local::shared_release"),
        (SOAK, "if", 214, "stop.load(Ordering::Acquire)")
        | (SOAK, "for_iteration", 247, "readers")
        | (SOAK, "for_iteration", 203 | 232, "0..2")
        | (SOAK, "for_iteration", 228, "1..=WRITES") => {
            Some("tests_local::paired_workers_stop_after_complete_reads")
        }
        (COMPOUND, "for_iteration", 823, "1..=2u8")
        | (COMPOUND, "for_iteration", 844, "0..2")
        | (COMPOUND, "for_iteration", 884, "release")
        | (COMPOUND, "for_iteration", 887, "workers") => Some(
            "tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes",
        ),
        _ => None,
    }
}

pub(super) fn adapt(file: &str, mut src: String) -> String {
    if !cfg!(unix) {
        return src;
    }
    let edits: &[(&str, &str)] = match file {
        MODEL => &[("let threads: Vec<_>", "let threads: Set<_>")],
        SOAK => &[
            ("let readers: Vec<_>", "let readers: Set<_>"),
            ("AtomicBool::new(false)", "Signal::new(false)"),
            ("scope.spawn(||", "scope.watch(||"),
            ("scope.spawn({", "scope.write({"),
            ("tx.put(db.collection_id(1),", "tx.add(db.collection_id(1),"),
        ],
        COMPOUND => &[
            (
                "let (ready, receive) = mpsc::channel();",
                "let (ready, receive) = count_ready();",
            ),
            ("let ready = ready.clone();", "let ready = ready.issue();"),
            (
                "let mut release = Vec::new();",
                "let mut release = Set::new();",
            ),
            (
                "let mut workers = Vec::new();",
                "let mut workers = Set::new();",
            ),
            (
                "let mut fillers = Vec::new();",
                "let mut fillers=receive.ok();",
            ),
        ],
        _ => return src,
    };
    let range = if file == COMPOUND {
        src.find("fn faults(dir:").unwrap()..src.find("fn complete(profile:").unwrap()
    } else {
        0..src.len()
    };
    for &(from, to) in edits {
        let mut starts = src[range.clone()].match_indices(from);
        let at = range.start + starts.next().expect("synchronization input changed").0;
        assert!(starts.next().is_none() && to.len() <= from.len());
        src.replace_range(
            at..at + from.len(),
            &format!("{to:width$}", width = from.len()),
        );
    }
    src.push('\n');
    src.push_str(include_str!("sync_actions.rs"));
    src
}

#[cfg(unix)]
#[test]
fn private_workers_preserve_barriers_waits_and_decision_offsets() {
    for (file, src, token) in [
        (
            MODEL,
            include_str!("../../../../tools/atomic-model/src/main.rs"),
            "let threads: Vec<_>",
        ),
        (
            SOAK,
            include_str!("../../../../tools/soak/src/main.rs"),
            "scope.spawn(||",
        ),
        (
            COMPOUND,
            include_str!("../../../../tools/resource-envelope/src/compound.rs"),
            "let (ready, receive) = mpsc::channel();",
        ),
    ] {
        let input = super::peer_inputs::adapt(file, src).unwrap();
        let out = adapt(file, input.clone());
        let adapted = &out[..input.len()];
        assert!(syn::parse_file(adapted).is_ok());
        for needle in [
            "\n",
            "?",
            "if ",
            "for ",
            ".join()",
            ".wait()",
            ".pull()",
            ".send(",
            "stop.store(",
            "stop.load(",
        ] {
            assert!(
                input
                    .match_indices(needle)
                    .eq(adapted.match_indices(needle)),
                "{file} {needle}"
            );
        }
        assert!(std::panic::catch_unwind(|| adapt(file, input.replace(token, "changed"))).is_err());
    }
}

#[test]
fn only_scoped_synchronization_operands_are_admitted() {
    let site = serde_json::json!({"location":{"file":SOAK,"line":214},"target":"weekend-native-soak::weekend-native-soak","owner":"main","kind":"if","conditions":[{"source":"stop.load(Ordering::Acquire)"}]});
    assert_eq!(fixture(&site).is_some(), cfg!(unix));
    for pointer in [
        "/target",
        "/owner",
        "/location/file",
        "/location/line",
        "/conditions/0/source",
        "/kind",
    ] {
        let mut other = site.clone();
        *other.pointer_mut(pointer).unwrap() = Value::Null;
        assert_eq!(fixture(&other), None);
    }
}

#[cfg(all(test, unix))]
mod cleanup {
    include!("sync_actions.rs");
    use std::cell::Cell;
    struct Ticket<'a>(&'a Cell<usize>);
    impl Cleanup for Ticket<'_> {
        fn cleanup(self) {
            self.0.set(self.0.get() + 1);
        }
    }
    #[test]
    fn omitted_items_and_prefix_unwind_discharge_every_other_ticket_once() {
        let finished = [Cell::new(0), Cell::new(0)];
        let items: Set<_> = finished.iter().map(Ticket).collect();
        let mut iter = items.into_iter();
        let omitted: Pending<_> = iter.next().unwrap();
        drop(omitted);
        let explicit = iter.next().unwrap().take();
        explicit.0.set(explicit.0.get() + 1);
        assert_eq!(finished.each_ref().map(Cell::get), [1, 1]);

        let untouched = [Cell::new(0), Cell::new(0)];
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let items: Set<_> = untouched.iter().map(Ticket).collect();
            let _prefix = items.into_iter();
            std::panic::resume_unwind(Box::new(42u32));
        }));
        assert_eq!(result.unwrap_err().downcast_ref::<u32>(), Some(&42));
        assert_eq!(untouched.map(Cell::into_inner), [1, 1]);
    }
}
