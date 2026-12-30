//! Bound selected input iterators at the same invocation of the real loop.
//! No manufacturing values, resuming after early exit or replacing the body.
use super::*;
use syn::{spanned::Spanned, visit};

pub(super) const LEDGER: &str = "docs/decisions/tooling-loops.md";

#[test]
#[ignore = "run loop fixtures in a disposable checkout"]
fn campaign() {
    exercise_campaign(false, LEDGER)
}
#[test]
#[ignore = "requires named loop controls and the corresponding source observations"]
fn replay_reviewed() {
    exercise_campaign(true, LEDGER)
}

#[derive(Default)]
struct Instrument {
    edits: Edits,
    sites: BTreeMap<usize, usize>,
    worker_sites: BTreeSet<usize>,
    break_sites: BTreeSet<usize>,
    tests: BTreeSet<String>,
    bound: BTreeSet<usize>,
}
impl<'a> Visit<'a> for Instrument {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        let has = |n: &str| f.attrs.iter().any(|a| a.path().is_ident(n));
        if has("test") {
            if self.tests.contains(&f.sig.ident.to_string())
                && !has("ignore")
                && !has("should_panic")
            {
                self.edits.surround(
                    f.block.span().byte_range(),
                    "{crate::__loops::fixture(||".into(),
                    ")}",
                );
            }
        } else if f.sig.constness.is_none() && f.sig.abi.is_none() && f.sig.unsafety.is_none() {
            visit::visit_item_fn(self, f)
        }
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if e.method != "pre_exec" {
            visit::visit_expr_method_call(self, e)
        }
    }
    fn visit_expr_for_loop(&mut self, e: &'a syn::ExprForLoop) {
        if e.label.is_none()
            && let Some(&site) = self.sites.get(&e.for_token.span.byte_range().start)
        {
            self.bound.insert(site);
            let name = format!("__wdb_loop_{site}");
            let finish = if self.break_sites.contains(&site) {
                "finish_break"
            } else {
                "finish"
            };
            let frame = if self.worker_sites.contains(&site) {
                "worker"
            } else {
                "new"
            };
            self.edits.surround(
                e.span().byte_range(),
                format!("{{let {name}=crate::__loops::Frame::{frame}({site});"),
                &format!("{name}.{finish}();}}"),
            );
            self.edits
                .surround(e.expr.span().byte_range(), format!("{name}.items("), ")");
            self.edits.surround(
                e.body.span().byte_range(),
                format!("{{{name}.enter();"),
                "}",
            );
        }
        visit::visit_expr_for_loop(self, e);
    }
}

// Worker controls are restricted to fixtures with independent cleanup.
// Socket controls only run before the transport starts.
fn loop_eligible(d: &Value, test: &str) -> bool {
    if let Some(name) = d["id"].as_str().and_then(loop_binding::break_witness) {
        return name == test;
    }
    if let Some(name) = super::super::sync_inputs::fixture(d) {
        return name == test;
    }
    let target = d["target"].as_str().unwrap();
    let file = d["location"]["file"].as_str().unwrap();
    let owner = d["owner"].as_str().unwrap();
    if eligible(target, file, owner, test) {
        return true;
    }
    matches!(
        (target, file, owner, d["location"]["line"].as_u64(), test),
        (
            "private-rust-consumer::private-rust-consumer",
            "examples/rust_package/src/main.rs",
            "sync",
            Some(42),
            "tests_local::consumer_round_trip"
        ) | (
            "weekend-db::crdt_policy_migration",
            "examples/crdt_policy_migration.rs",
            "exchange",
            Some(139),
            "tests_local::convergence_scenario"
        )
    )
}

#[test]
fn socket_admission_is_scoped_to_the_setup_call_and_fixture() {
    let allowed = |line, test| {
        loop_eligible(
            &json!({
                "target":"private-rust-consumer::private-rust-consumer",
                "location":{"file":"examples/rust_package/src/main.rs","line":line},
                "owner":"sync"
            }),
            test,
        )
    };
    assert!(allowed(42, "tests_local::consumer_round_trip"));
    assert!(!allowed(53, "tests_local::consumer_round_trip"));
    assert!(!allowed(42, "tests_local::different"));
    let mut exchange = json!({
        "target":"weekend-db::crdt_policy_migration",
        "location":{"file":"examples/crdt_policy_migration.rs","line":139},
        "owner":"exchange"
    });
    let fixture = "tests_local::convergence_scenario";
    assert!(loop_eligible(&exchange, fixture));
    exchange["location"]["line"] = json!(140);
    assert!(!loop_eligible(&exchange, fixture));
}

pub(super) fn prepare(
    copy: &Path,
    inv: &Value,
    review: &Value,
    obs: &Value,
    target: &str,
    focus: Focus<'_>,
) -> (Vec<Case>, Vec<(PathBuf, String)>) {
    let Some(prefix) = fixture_prefix(target) else {
        return (vec![], vec![]);
    };
    let mut cases = vec![];
    let mut edits = BTreeMap::<&str, Instrument>::new();
    let mut tests = BTreeSet::new();
    for (site, d) in inv["decisions"].as_array().unwrap().iter().enumerate() {
        let r = &review["records"][site];
        assert_eq!(d["id"], r["id"]);
        if !scope().includes(r)
            || (protected_region(d) && super::super::sync_inputs::fixture(d).is_none())
        {
            continue;
        }
        if d["target"] != target || d["kind"] != "for_iteration" || r["tooling_tier"] != "A" {
            continue;
        }
        if focus.open_only && r["disposition"] != "G" {
            continue;
        }
        let pinned = bindings(r, LEDGER);
        if pinned.is_none() && r["disposition"] != "G" {
            continue;
        }
        let id = d["id"].as_str().unwrap();
        let file = d["location"]["file"].as_str().unwrap();
        let names = focus.prioritize(natural_leads(obs, id));
        let allowed = |test: &str| loop_eligible(d, test);
        let test = if let Some(p) = &pinned {
            assert_eq!(p.len(), 1);
            assert!(
                names.iter().any(|n| n == p[0].1),
                "lost natural loop witness {id}"
            );
            p[0].1
        } else {
            // Prefer a direct module fixture over a caller that only
            // happens to exhaust this loop during its setup.
            let direct = file
                .strip_prefix("xtask/src/")
                .and_then(|p| p.strip_suffix(".rs"))
                .map(|p| format!("{}::tests_", p.replace('/', "::")));
            let Some(name) = names
                .iter()
                .filter(|n| allowed(n))
                .min_by_key(|n| !direct.as_ref().is_some_and(|prefix| n.starts_with(prefix)))
            else {
                continue;
            };
            name
        };
        assert!(allowed(test));
        let mut selected = vec![test.to_owned()];
        if pinned.is_none() {
            selected.extend(
                names
                    .iter()
                    .filter(|n| n.as_str() != test && allowed(n))
                    .take(3)
                    .cloned(),
            );
        }
        tests.extend(
            selected
                .iter()
                .map(|t| t.rsplit("::").next().unwrap().to_owned()),
        );
        let instrument = edits.entry(file).or_default();
        if loop_binding::break_witness(id).is_some() {
            instrument.break_sites.insert(site);
        }
        if file == "tools/soak/src/main.rs"
            && matches!(d["location"]["line"].as_u64(), Some(203 | 228 | 232))
            && super::super::sync_inputs::fixture(d).is_some()
        {
            instrument.worker_sites.insert(site);
        }
        instrument.sites.insert(span(&d["location"]).start, site);
        cases.push(Case {
            site,
            slot: 0,
            tests: selected,
            change: "loop",
            required: pinned.is_some(),
        });
    }
    if cases.is_empty() {
        return (cases, vec![]);
    }
    let entry = inv["targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["target"] == target)
        .unwrap()["entry"]
        .as_str()
        .unwrap();
    let mut originals = vec![];
    let mut bound = BTreeSet::new();
    for file in inv["files"].as_object().unwrap().keys().filter(|f| {
        fixture_module(target, prefix, f)
            || (target == "xtask::xtask" && f.as_str() == "tools/sqlite-baseline/src/workload.rs")
    }) {
        let path = copy.join(file);
        let src = fs::read_to_string(&path).unwrap();
        let text = super::super::fixture_source(file, &src, inv);
        let mut edit = edits.remove(file.as_str()).unwrap_or_default();
        edit.tests = tests.clone();
        let ast = syn::parse_file(&text).unwrap();
        diagnostics::mark(&ast, &tests, &mut edit.edits);
        edit.visit_file(&ast);
        bound.extend(edit.bound);
        if file != entry
            && !super::super::private_importer(file)
            && edit.edits.wraps.is_empty()
            && text == src
        {
            continue;
        }
        let mut output = edit.edits.emit(&text);
        if file == entry {
            output.push_str("\n#[allow(dead_code)] mod __loops {\n");
            output.push_str(include_str!("loop_probe.rs"));
            output.push_str("\n}\n");
        }
        super::super::stage(copy, target, file, output);
        originals.push((path, src));
    }
    cases.retain(|c| bound.contains(&c.site));
    (cases, originals)
}

fn natural_leads(obs: &Value, id: &str) -> Vec<String> {
    if let Some(test) = loop_binding::break_witness(id) {
        let Some(codes) = obs["witnesses"][id].as_object() else {
            return vec![];
        };
        assert!(codes.keys().all(|code| matches!(code.as_str(), "1" | "2")));
        if ["1", "2"]
            .iter()
            .all(|code| leads(obs, id, Some(code)).iter().any(|name| name == test))
        {
            return vec![test.into()];
        }
        return vec![];
    }
    leads(obs, id, Some("5"))
}

fn observed_break(status: &str, err: &str, key: &str) -> bool {
    let mut events = err.lines().filter(|s| s.starts_with("WDB_"));
    status == "survived"
        && !err.contains("panicked at ")
        && events.next() == Some(format!("WDB_REPLAY_APPLIED {key}").as_str())
        && events
            .next()
            .and_then(|line| line.strip_prefix(&format!("WDB_BREAK {key} ")))
            .and_then(loop_binding::ordinal)
            .is_some_and(|items| items > 2)
        && events.next().is_none()
}

#[test]
fn break_requires_a_distinct_unbounded_exit_after_the_prefix() {
    let events = "WDB_REPLAY_APPLIED 31/0\nWDB_BREAK 31/0 10\n";
    assert!(observed_break("survived", events, "31/0"));
    for invalid in [
        events.replace("10", "2"),
        events.replace("BREAK", "LOOP"),
        events.repeat(2),
        events.replace("31/0", "32/0"),
    ] {
        assert!(!observed_break("survived", &invalid, "31/0"));
    }
    assert!(!observed_break("assertion", events, "31/0"));
    assert_eq!(outcome("survived", events, "31/0", 0), None);
}

fn outcome(status: &str, err: &str, key: &str, mode: usize) -> Option<usize> {
    let mut events = err.lines().filter(|l| l.starts_with("WDB_"));
    if events.next()? != format!("WDB_REPLAY_APPLIED {key}") {
        return None;
    }
    if mode == 6 {
        return (status == "assertion"
            && events.next().is_none()
            && !err.contains("WDB_ITERATION"))
        .then_some(0);
    }
    if mode == 4 && events.next()? != format!("WDB_ENTRY {key} 2/1/2") {
        return None;
    }
    let detail = events.next()?.strip_prefix(&format!("WDB_LOOP {key} "))?;
    if events.next().is_some() {
        return None;
    }
    if mode <= 3 {
        if status != "survived" || err.contains("panicked at ") {
            return None;
        }
        if mode == 0 {
            return loop_binding::ordinal(detail);
        }
    } else if status != "assertion"
        || !err
            .split_once(&format!("WDB_LOOP {key} {detail}"))?
            .1
            .lines()
            .any(|l| l.starts_with("assertion ") && l.ends_with(&format!("WDB_ITERATION {key}")))
    {
        return None;
    }
    (detail == ["", "0/0/0", "1/1/1", "2/2/1", "2/1/2", "2/1/1"][mode]).then_some(0)
}

#[test]
fn a_break_wrong_item_or_unrelated_failure_cannot_verify_a_loop() {
    let real = "WDB_REPLAY_APPLIED 31/4\nWDB_ENTRY 31/4 2/1/2\nWDB_LOOP 31/4 2/1/2\nassertion failed: WDB_ITERATION 31/4\n";
    assert_eq!(outcome("assertion", real, "31/4", 4), Some(0));
    for bad in [
        real.replace("2/1/2", "2/1/1"),
        real.replace("WDB_ITERATION", "other"),
        real.replace("WDB_LOOP", "break"),
        real.repeat(2),
    ] {
        assert!(outcome("assertion", &bad, "31/4", 4).is_none())
    }
    assert!(outcome("survived", real, "31/4", 4).is_none());
    assert!(outcome("assertion", real, "31/4", 6).is_none());
    let omission = "WDB_REPLAY_APPLIED 31/6\n";
    assert!(outcome("survived", omission, "31/6", 6).is_none());
    assert!(outcome("unwrap", omission, "31/6", 6).is_none());
    assert_eq!(outcome("assertion", omission, "31/6", 6), Some(0));
}

// A validator can reject item two before requesting another item. In
// that case require the original assertion at the very same location in
// a second child with no prefix bound. Neither trial proves exhaustion.
fn rejection<'a>(status: &str, err: &'a str, key: &str) -> Option<(&'a str, &'a str)> {
    if status != "assertion" || err.contains("WDB_ITERATION") {
        return None;
    }
    let (before, after) = err.split_once("panicked at ")?;
    if !before.lines().filter(|l| l.starts_with("WDB_")).eq([
        format!("WDB_REPLAY_APPLIED {key}"),
        format!("WDB_ENTRY {key} 2/1/2"),
    ]) || after.contains("panicked at ")
        || after.lines().any(|l| l.starts_with("WDB_"))
    {
        return None;
    }
    let mut lines = after.lines();
    let location = lines.next()?;
    let assertion = lines.next()?;
    (location.ends_with(':') && assertion.starts_with("assertion "))
        .then_some((location, assertion))
}

fn ordered(nth: usize, (location, assertion): (&str, &str)) -> String {
    // The first line of assert_eq! alone is shared by unrelated failures.
    let hash = Sha256::digest(format!("{location}\n{assertion}"));
    format!("ordered-{nth}-{hash:x}")
}

// The unsaturated sink reaches a mandatory safety panic after the loop.
// The fixture catches it and checks both the exact payload and write count.
// Require the entire stderr, including both original diagnostics on omission.
// The OS thread number is the only variable field.
const DRILL_ID: &str = "weekend-db::native_faults:examples/native_faults.rs:828:831:for_iteration";
const DRILL_TEST: &str =
    "sim::tests_local::the_drill_refuses_an_unsaturated_sink_after_exactly_256_blocks";
const LIMIT: &str = concat!(
    "examples/native_faults.rs:31:9:\n",
    "private tmpfs must fill within 16 MiB bound\n",
    "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
);
const COUNT: &str = concat!(
    "examples/native_faults.rs:369:13:\n",
    "assertion `left == right` failed\n",
    "  left: Some(255)\n",
    " right: Some(256)\n",
);

fn drill_binding() -> String {
    let hash = Sha256::digest(format!("{LIMIT}{COUNT}"));
    format!("caught-0-{hash:x}")
}

fn drill_stderr(stderr: &str, markers: &str, omitted: bool) -> bool {
    let header = format!("\nthread '{DRILL_TEST}' (");
    let Some(id) = stderr
        .strip_prefix(markers)
        .and_then(|s| s.strip_prefix(&header))
        .and_then(|s| s.split_once(')'))
        .and_then(|(n, _)| n.parse::<u64>().ok())
    else {
        return false;
    };
    let thread = format!("{header}{id}) panicked at ");
    let mut expected = format!("{markers}{thread}{LIMIT}");
    if omitted {
        expected.push_str(&format!("{thread}{COUNT}"));
    }
    stderr == expected
}

#[test]
fn caught_safety_panic_requires_the_original_guard_then_exact_count() {
    let head = format!("\nthread '{DRILL_TEST}' (42) panicked at ");
    let guard = format!("{head}{LIMIT}");
    let count = format!("{head}{COUNT}");
    let markers = "WDB_REPLAY_APPLIED 31/6\n";
    let omitted = format!("{markers}{guard}{count}");
    assert!(drill_stderr(&guard, "", false));
    assert!(drill_stderr(&omitted, markers, true));
    assert!(!drill_stderr(&omitted, markers, false));
    assert!(!drill_stderr(&omitted, "WDB_REPLAY_APPLIED 31/5\n", true));
    for bad in [
        format!("{markers}{guard}"),
        format!("{markers}{count}"),
        format!("{markers}{count}{guard}"),
        format!("{omitted}{count}"),
        omitted.replacen("(42)", "(43)", 1),
        omitted.replace("31:9:", "32:9:"),
        omitted.replace("Some(255)", "Some(254)"),
        omitted.replace("Some(256)", "Some(255)"),
        omitted.replace("16 MiB", "8 MiB"),
    ] {
        assert!(!drill_stderr(&bad, markers, true));
    }
    let mut row = json!({"binding":drill_binding(),"id":DRILL_ID,"test":DRILL_TEST,
        "outcomes":[["survived",true],["survived",true],["survived",true],["survived",true],
            ["assertion",true],["assertion",true],["assertion",true]]});
    assert!(complete(&row));
    for field in ["test", "id", "binding"] {
        let saved = row[field].take();
        row[field] = json!(format!("caught-0-{}", "a".repeat(64)));
        assert!(!complete(&row));
        row[field] = saved;
    }
}

#[test]
fn ordered_rejection_needs_entry_and_a_second_original_failure() {
    let first = "WDB_REPLAY_APPLIED 31/4\nWDB_ENTRY 31/4 2/1/2\nthread 'case' panicked at src/test.rs:41:3:\nassertion failed: in_order\n";
    let repeat = first.replace("31/4", "31/8");
    let expected = Some(("src/test.rs:41:3:", "assertion failed: in_order"));
    assert_ne!(
        ordered(0, ("src/test.rs:41:3:", "assertion failed: in_order")),
        ordered(0, ("src/test.rs:42:3:", "assertion failed: in_order")),
    );
    assert_eq!(rejection("assertion", first, "31/4"), expected);
    assert_eq!(rejection("assertion", &repeat, "31/8"), expected);
    assert_ne!(
        rejection("assertion", &repeat.replace(":41:", ":42:"), "31/8"),
        expected
    );
    assert!(rejection("unwrap", first, "31/4").is_none());
    for bad in [
        repeat.replace("2/1/2", "2/1/1"),
        repeat.replace("WDB_ENTRY", "WDB_LOOP"),
        repeat.replace("in_order", "WDB_ITERATION 31/8"),
        repeat.replace("thread", "WDB_CONTINUED 31/8\nthread"),
        repeat.replace("thread", "WDB_BREAK 31/8\nthread"),
        repeat.replace("31/8", "31/4"),
        repeat.repeat(2),
    ] {
        assert!(rejection("assertion", &bad, "31/8").is_none());
    }
    let mut row = json!({"binding":format!("ordered-0-{}", "a".repeat(64)), "outcomes":[
        ["survived",true],["survived",true],["survived",true],["survived",true],
        ["assertion",true],["assertion",true],["assertion",true],["assertion",true]]});
    assert!(complete(&row));
    let mut later = row.clone();
    let mut trials = vec![];
    let binding = later_calls(0, row["binding"].as_str(), &mut trials, |n| {
        (if n == 1 { "survived" } else { "assertion" }, Some(n))
    });
    assert_eq!(binding, format!("ordered-0-{}-calls-1-2", "a".repeat(64)));
    later["binding"] = json!(binding);
    let outcomes = later["outcomes"].as_array_mut().unwrap();
    outcomes[7] = json!(["survived", true]);
    outcomes.extend(trials);
    assert!(complete(&later));
    later["outcomes"].as_array_mut().unwrap().remove(7);
    assert!(!complete(&later));
    for i in 0..8 {
        row["outcomes"][i][1] = json!(false);
        assert!(!complete(&row));
        row["outcomes"][i][1] = json!(true);
    }
    row["outcomes"].as_array_mut().unwrap().pop();
    assert!(!complete(&row));
}

pub(super) fn exercise(
    runner: &Runner<'_>,
    c: &Case,
    inv: &Value,
    lane: usize,
    test: &str,
) -> Value {
    let site = c.site;
    let drill = inv["decisions"][site]["id"] == DRILL_ID && test == DRILL_TEST;
    let early =
        loop_binding::break_witness(inv["decisions"][site]["id"].as_str().unwrap()).is_some();
    let mut trials = vec![];
    let mut nth = 0;
    let mut binding = String::from("prefix-0");
    for mode in 0..=6 {
        let key = format!("{site}/{}", nth * 10 + mode);
        let (status, err) = runner.trial(test, Some(&key), &format!("loop{lane}"));
        if early && mode == 0 {
            let valid = observed_break(status, &err, &key);
            trials.push(json!([status, valid]));
            binding = "break-0".into();
            if !valid {
                break;
            }
            continue;
        }
        if drill && mode == 0 {
            let (baseline, stderr) = runner.trial(test, None, &format!("loop{lane}"));
            let markers = format!("WDB_REPLAY_APPLIED {key}\nWDB_LOOP {key} 0\n");
            let valid = baseline == "baseline"
                && drill_stderr(&stderr, "", false)
                && status == "survived"
                && drill_stderr(&err, &markers, false);
            trials.push(json!([status, valid]));
            if !valid {
                break;
            }
            binding = drill_binding();
            continue;
        }
        if drill && mode == 6 {
            // The ordinary classifier refuses multiple panics. Here the
            // safety guard alone earns no credit: require the independent
            // count assertion after it, in the same failing test thread.
            let markers = format!("WDB_REPLAY_APPLIED {key}\n");
            let valid = status == "other-failure" && drill_stderr(&err, &markers, true);
            trials.push(json!([if valid { "assertion" } else { status }, valid]));
            break;
        }
        if mode == 4
            && !drill
            && !early
            && let Some(cause) = rejection(status, &err, &key)
        {
            trials.push(json!([status, true]));
            let repeat = format!("{site}/{}", nth * 10 + 8);
            let (status, detail) = runner.trial(test, Some(&repeat), &format!("loop{lane}"));
            let same = rejection(status, &detail, &repeat) == Some(cause);
            trials.push(json!([status, same]));
            if !same {
                break;
            }
            binding = ordered(nth, cause);
            continue;
        }
        if mode == 6 && !early && status == "survived" && clean_omission(&err, &key) {
            trials.push(json!([status, true]));
            let ordered = binding.starts_with("ordered-").then_some(binding.as_str());
            binding = later_calls(nth, ordered, &mut trials, |start| {
                let key = format!("{site}/{}", start * 10 + 7);
                let (status, err) = runner.trial(test, Some(&key), &format!("loop{lane}"));
                (status, later_ordinal(status, &err, &key, start))
            });
            break;
        }
        let value = outcome(status, &err, &key, mode);
        trials.push(json!([status, value.is_some()]));
        if c.required {
            assert!(
                value.is_some(),
                "lost {key} {test}: {status} {}",
                err.chars().take(300).collect::<String>()
            );
        }
        let Some(v) = value else { break };
        if mode == 0 {
            nth = v;
            binding = format!("prefix-{nth}");
        }
    }
    let row =
        json!({"id":inv["decisions"][site]["id"],"binding":binding,"test":test,"outcomes":trials});
    assert!(!c.required || complete(&row), "lost loop witness {row}");
    row
}

// Each fresh process skips earlier invocations and drops just one second
// item. Record absolute call indices, including every surviving attempt.
fn later_calls(
    first: usize,
    ordered: Option<&str>,
    trials: &mut Vec<Value>,
    mut attempt: impl FnMut(usize) -> (&'static str, Option<usize>),
) -> String {
    let mut last = first;
    let mut binding = match ordered {
        Some(rejection) => format!("{rejection}-calls"),
        None => format!("calls-{first}"),
    };
    for i in 0..loop_binding::EXTRA {
        let (status, hit) = attempt(last + 1);
        let detected = hit.is_some() && status == "assertion";
        let survived = hit.is_some() && status == "survived" && i + 1 < loop_binding::EXTRA;
        trials.push(json!([status, detected || survived]));
        let Some(n) = hit else { break };
        binding.push_str(&format!("-{n}"));
        if !survived {
            break;
        }
        last = n;
    }
    if binding == format!("calls-{first}-{}", first + 1) {
        format!("next-{first}")
    } else {
        binding
    }
}

fn later_ordinal(status: &str, err: &str, key: &str, start: usize) -> Option<usize> {
    if err.contains("WDB_ITERATION")
        || !(status == "assertion" || (status == "survived" && !err.contains("panicked at ")))
    {
        return None;
    }
    let mut events = err.lines().filter(|l| l.starts_with("WDB_"));
    if events.next()? != format!("WDB_REPLAY_APPLIED {key}") {
        return None;
    }
    let detail = events.next()?.strip_prefix(&format!("WDB_LOOP {key} "))?;
    let n = loop_binding::ordinal(detail)?;
    (n >= start && events.next().is_none()).then_some(n)
}

fn clean_omission(err: &str, key: &str) -> bool {
    !err.contains("panicked at ")
        && err
            .lines()
            .filter(|l| l.starts_with("WDB_"))
            .eq([format!("WDB_REPLAY_APPLIED {key}")])
}

pub(super) fn complete(row: &Value) -> bool {
    if !loop_binding::matches_exit(
        row["id"].as_str().unwrap_or_default(),
        row["binding"].as_str().unwrap_or_default(),
        row["test"].as_str().unwrap_or_default(),
    ) {
        return false;
    }
    let Some(n) = row["binding"].as_str().and_then(loop_binding::survivors) else {
        return false;
    };
    if row["binding"].as_str().unwrap().starts_with("caught-")
        && (row["id"] != DRILL_ID || row["test"] != DRILL_TEST || row["binding"] != drill_binding())
    {
        return false;
    }
    let mut expected = vec![json!(["survived", true]); 4];
    expected.extend(vec![json!(["assertion", true]); 2]);
    if row["binding"].as_str().unwrap().starts_with("ordered-") {
        expected.push(json!(["assertion", true]));
    }
    expected.extend(vec![json!(["survived", true]); n]);
    expected.push(json!(["assertion", true]));
    row["outcomes"] == Value::Array(expected)
}

#[test]
fn next_call_requires_an_activated_survivor_then_an_assertion() {
    let marker = "WDB_REPLAY_APPLIED 31/6\n";
    assert!(clean_omission(marker, "31/6"));
    assert!(!clean_omission(marker, "31/16"));
    assert!(!clean_omission(&marker.repeat(2), "31/6"));
    assert!(!clean_omission(
        &format!("{marker}panicked at site"),
        "31/6"
    ));
    let mut row = json!({"binding":"next-0","outcomes":[
        ["survived",true],["survived",true],["survived",true],["survived",true],
        ["assertion",true],["assertion",true],["survived",true],["assertion",true]]});
    assert!(complete(&row));
    row["binding"] = json!("prefix-0");
    assert!(!complete(&row));
    row["binding"] = json!("next-0");
    row["outcomes"][6][1] = json!(false);
    assert!(!complete(&row));
    row["outcomes"].as_array_mut().unwrap().remove(6);
    assert!(!complete(&row));
    row["binding"] = json!("prefix-0");
    assert!(complete(&row));
}

#[test]
#[ignore = "compare both exploratory loop campaigns"]
fn compare() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let inv = read(&root.join("review/inventory.json"));
    let rev = read(&root.join("review/review.json"));
    assert_eq!(inv["source_set_sha256"], rev["source_set_sha256"]);
    let [mut a, mut b] = ["debug", "release"].map(|p| {
        let obs = read(&root.join(format!("observed/{p}/observations.json")));
        let results = read(&root.join(scope().directory()).join(p).join("loops.json"));
        for report in [&obs, &results] {
            assert_eq!(report["profile"], p);
            assert_eq!(report["source"], inv["source_set_sha256"]);
            assert_eq!(report["probe"], super::super::fingerprint());
        }
        scope().verify(&results);
        assert_eq!(obs["host"], host());
        assert_eq!(results["runner"], runner_hash());
        assert_eq!(results["observations"], digest(&obs));
        let mut map = BTreeMap::new();
        for c in results["cases"].as_array().unwrap() {
            let id = c["id"].as_str().unwrap();
            let test = c["test"].as_str().unwrap();
            assert!(natural_leads(&obs, id).iter().any(|n| n == test));
            assert!(map.insert(id.to_owned(), c.clone()).is_none());
        }
        map
    });
    let mut proposed = BTreeMap::new();
    let mut checked = 0;
    for (i, d) in inv["decisions"].as_array().unwrap().iter().enumerate() {
        let id = d["id"].as_str().unwrap();
        let r = &rev["records"][i];
        assert_eq!(r["id"], id);
        if !scope().includes(r) {
            continue;
        }
        let pin = bindings(r, LEDGER);
        if d["kind"] != "for_iteration"
            || r["tooling_tier"] != "A"
            || (pin.is_none() && r["disposition"] != "G")
        {
            continue;
        }
        let (x, y) = (a.remove(id), b.remove(id));
        let found = x.as_ref().filter(|v| Some(*v) == y.as_ref() && complete(v));
        if let Some(row) = found {
            let op = row["binding"].as_str().unwrap();
            let test = row["test"].as_str().unwrap();
            assert!(loop_eligible(d, test), "ineligible loop {id} for {test}");
            if let Some(entries) = pin {
                assert_eq!(entries, [(op, test)]);
                checked += 1
            } else {
                proposed.insert(id, format!("{op}={test}"));
            }
        } else {
            assert!(pin.is_none(), "lost {id}")
        }
    }
    assert!(a.is_empty() && b.is_empty());
    println!("{checked} loops matched, {} proposed", proposed.len());
    fs::write(
        root.join(scope().directory()).join("loop-candidates.json"),
        serde_json::to_vec_pretty(&proposed).unwrap(),
    )
    .unwrap()
}

#[path = "loop_probe.rs"]
mod probe;

#[test]
fn omit_exactly_once_after_short_calls() {
    const CHILD: &str = "WDB_TEST_LOOP_CHILD";
    if std::env::var_os(CHILD).is_some() {
        probe::fixture(|| {
            // An ordinary fixture caller must neither claim a worker trial
            // nor advance the selected invocation for a local trial.
            let caller = probe::Frame::worker(31);
            let mut unchanged = vec![];
            for item in caller.items(0..3) {
                caller.enter();
                unchanged.push(item);
            }
            caller.finish_break();
            assert_eq!(unchanged, [0, 1, 2]);
            let mut outputs = vec![];
            for len in [3, 0, 1, 4, 3] {
                let frame = probe::Frame::new(31);
                let mut output = vec![];
                for item in frame.items(0..len) {
                    frame.enter();
                    output.push(item);
                }
                frame.finish();
                outputs.push(output);
            }
            assert_eq!(
                outputs,
                [vec![0, 1, 2], vec![], vec![0], vec![0, 2, 3], vec![0, 1, 2]]
            );
        });
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .env(CHILD, "1")
        .env("WDB_REPLAY_SITE", "31/17")
        .args([
            "--exact",
            "tier_a::loops::omit_exactly_once_after_short_calls",
            "--nocapture",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{err}");
    assert_eq!(later_ordinal("survived", &err, "31/17", 1), Some(3));
    assert_eq!(later_ordinal("assertion", &err, "31/17", 4), None);
    assert_eq!(later_ordinal("assertion", &err.repeat(2), "31/17", 1), None);
    assert_eq!(later_ordinal("assertion", &err, "31/27", 1), None);
    assert_eq!(later_ordinal("unwrap", &err, "31/17", 1), None);
}

#[test]
fn later_search_is_bounded_and_stops_at_first_inconclusive_result() {
    let mut trials = vec![];
    let binding = later_calls(1, None, &mut trials, |start| match start {
        2 => ("survived", Some(4)),
        5 => ("assertion", Some(5)),
        _ => unreachable!(),
    });
    assert_eq!(binding, "calls-1-4-5");
    assert_eq!(
        trials,
        [json!(["survived", true]), json!(["assertion", true])]
    );
    trials.clear();
    assert_eq!(
        later_calls(1, None, &mut trials, |_| ("assertion", Some(2))),
        "next-1"
    );
    trials.clear();
    later_calls(0, None, &mut trials, |_| ("inactive", None));
    assert_eq!(trials, [json!(["inactive", false])]);
    trials.clear();
    later_calls(0, None, &mut trials, |n| ("survived", Some(n)));
    assert_eq!(trials.len(), loop_binding::EXTRA);
    assert_eq!(trials.last().unwrap(), &json!(["survived", false]));
}
