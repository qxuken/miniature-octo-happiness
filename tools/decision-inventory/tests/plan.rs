//! Replay the emitted plan without importing the classifier, pair builder
//! or ledger evaluator. CI runs this after the single strict reconciliation.
use serde_json::Value;
use std::{fs, path::Path};

// Check every work order, including decisions which have no Boolean table.
// Keep the expected alternatives here independent of both scanner and planner.
fn contract(kind: &str, width: usize, labels: &[Value]) -> Option<&'static str> {
    let (work, expected) = match kind {
        "try_propagation" => ("propagation", ["continue", "propagate_residual"]),
        "for_iteration" => ("iteration", ["next_item", "finished"]),
        "pattern_test" => ("alternatives", ["matches", "does_not_match"]),
        "let_else" => ("alternatives", ["matches", "else"]),
        "match" => {
            return (width == 1
                && !labels.is_empty()
                && labels
                    .iter()
                    .all(|a| a.as_str().is_some_and(|a| !a.is_empty())))
            .then_some("alternatives");
        }
        "if" => ("predicate", ["then", "else_or_continue"]),
        "while" => ("predicate", ["body", "exit"]),
        "match_guard" => ("predicate", ["accept_arm", "try_next_arm"]),
        "short_circuit_and" | "short_circuit_or" if width >= 2 => {
            ("predicate", ["evaluate_rhs", "skip_rhs"])
        }
        _ => return None,
    };
    if width == 0 || (work != "predicate" && width != 1) || labels != expected {
        return None;
    }
    Some(if width > 64 { "manual" } else { work })
}

#[test]
fn reject_missing_reversed_and_unknown_alternatives() {
    let labels = ["continue".into(), "propagate_residual".into()];
    assert_eq!(contract("try_propagation", 1, &labels), Some("propagation"));
    assert_eq!(contract("try_propagation", 2, &labels), None);
    assert_eq!(contract("try_propagation", 1, &labels[..1]), None);
    assert_eq!(contract("unknown", 1, &labels), None);
    assert_eq!(contract("match", 1, &[]), None);
    assert_eq!(contract("match", 1, &[Value::Null]), None);
    let mut reversed = labels;
    reversed.reverse();
    assert_eq!(contract("try_propagation", 1, &reversed), None);
    let labels = ["body".into(), "exit".into()];
    assert_eq!(contract("while", 0, &labels), None);
    assert_eq!(contract("while", 64, &labels), Some("predicate"));
    assert_eq!(contract("while", 65, &labels), Some("manual"));
}

// Read the postfix tree from its root, consuming the right operand first.
fn eval(formula: &mut std::str::Bytes<'_>, inputs: &mut std::str::Bytes<'_>) -> bool {
    match formula.next_back().unwrap() {
        b'x' => match inputs.next_back().unwrap() {
            b'0' => false,
            b'1' => true,
            _ => panic!("non-Boolean input"),
        },
        b'&' => eval(formula, inputs) & eval(formula, inputs),
        b'|' => eval(formula, inputs) | eval(formula, inputs),
        _ => panic!("unknown operator"),
    }
}

fn outcome(postfix: &str, bits: &str) -> bool {
    let (mut formula, mut inputs) = (postfix.bytes(), bits.bytes());
    let value = eval(&mut formula, &mut inputs);
    assert_eq!(formula.next(), None);
    assert_eq!(inputs.next(), None);
    value
}

#[test]
fn independent_evaluator_keeps_left_and_right_inputs_in_source_order() {
    for i in 0..8 {
        let bits = format!("{i:03b}");
        let (a, b, c) = (i & 4 != 0, i & 2 != 0, i & 1 != 0);
        assert_eq!(outcome("xx&x|", &bits), (a && b) || c);
        assert_eq!(outcome("xxx|&", &bits), a && (b || c));
    }
}

#[test]
#[ignore = "requires cargo r1-review output from this checkout"]
fn replay_every_tooling_pair() {
    let read = |file: &str| -> Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/r1/review")
            .join(file);
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    };
    let inventory = read("inventory.json");
    let review = read("review.json");
    assert_eq!(inventory["source_set_sha256"], review["source_set_sha256"]);
    let decisions = inventory["decisions"].as_array().unwrap();
    let records = review["records"].as_array().unwrap();
    assert_eq!(records.len(), decisions.len());
    let mut checked = 0;
    let mut contracts = 0;
    let mut expected_pairs = 0;
    let mut tooling_sites = 0;
    for (d, r) in decisions.iter().zip(records) {
        let id = d["id"].as_str().unwrap();
        assert_eq!(id, r["id"]);
        let tooling = review["target_scopes"][d["target"].as_str().unwrap()] == "tooling";
        assert_eq!(tooling, r["scope"] == "tooling", "{id}");
        assert_eq!(r.get("tooling_tier").is_some(), tooling, "{id}");
        if tooling {
            tooling_sites += 1;
            assert!(
                matches!(r["tooling_tier"].as_str(), Some("A" | "B" | "C")),
                "{id}"
            );
        }
        let open = tooling && r["disposition"] == "G";
        assert_eq!(r.get("suggestion").is_some(), open, "{id}");
        let width = d["conditions"].as_array().unwrap().len();
        if open {
            let hint = &r["suggestion"];
            assert_eq!(hint["owner"], d["owner"], "{id}");
            assert_eq!(r["target"], d["target"], "{id}");
            let work = contract(
                d["kind"].as_str().unwrap(),
                width,
                d["alternatives"].as_array().unwrap(),
            )
            .unwrap_or_else(|| panic!("missing contract for {id}"));
            assert_eq!(hint["work"], work, "{id}");
            contracts += 1;
        }
        let boolean = matches!(
            d["kind"].as_str(),
            Some("if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or")
        );
        let pairs = r["suggestion"].get("draft_pairs");
        if open && boolean && width <= 64 {
            expected_pairs += width;
        }
        assert_eq!(pairs.is_some(), open && boolean && width <= 64, "{id}");
        let Some(pairs) = pairs else { continue };
        let rows = pairs.as_array().unwrap();
        assert_eq!(rows.len(), width, "{id}");
        let formula = d["boolean_postfix"].as_str().unwrap();
        for (i, row) in rows.iter().enumerate() {
            let [lo, hi] = row.as_array().unwrap().as_slice() else {
                panic!("invalid pair in {id}")
            };
            let (lo, hi) = (lo.as_str().unwrap(), hi.as_str().unwrap());
            assert_eq!((lo.len(), hi.len()), (width, width), "{id}");
            for (j, (a, b)) in lo.bytes().zip(hi.bytes()).enumerate() {
                assert_eq!(a != b, i == j, "{id} input {i}");
            }
            assert!(
                !outcome(formula, lo) && outcome(formula, hi),
                "{id} input {i}"
            );
            checked += 1;
        }
    }
    // A complete ledger can leave no open predicates. Still require a real
    // tooling inventory and account for every eligible operand.
    assert!(tooling_sites > 0);
    assert_eq!(checked, expected_pairs);
    assert_eq!(review["record_counts"]["tooling"], tooling_sites);
    let counts = review["individual_gap_counts"].as_object().unwrap();
    assert_eq!(
        counts.get("tooling"),
        (contracts > 0)
            .then(|| serde_json::json!(contracts))
            .as_ref()
    );
    dispatch::check_bindings(&inventory, &review);
    println!("Checked {contracts} open tooling contracts");
    println!("Replayed {checked} tooling pairs");
}

#[path = "plan/source.rs"]
mod source;

// The selector is process-wide. Run both directions in fresh test
// processes so the parent never changes the environment of another test.
#[allow(dead_code)]
mod switches {
    include!("trace/switches.rs");

    fn other_error() -> Box<dyn std::any::Any> {
        Box::new("unavailable")
    }

    #[test]
    fn later_controls_ignore_other_sites_and_operands_and_fire_once() {
        const NAME: &str = "switches::later_controls_ignore_other_sites_and_operands_and_fire_once";
        const INPUT: &str = "WDB_TEST_ORDINAL";
        if let Ok(n) = std::env::var(INPUT) {
            let n = n.parse::<usize>().unwrap();
            for i in 1..=10 {
                assert!(!gate(41, 1));
                assert!(!gate(42, 0));
                assert_eq!(flip(42, 1, true), n != i);
            }
            return;
        }
        for (tag, n) in [(5usize, 3), (6, 4), (1, 5), (2, 6), (3, 7), (7, 8)] {
            let key = format!("42/{}", 1 | (tag << (usize::BITS - 4)));
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--nocapture"])
                .env(INPUT, n.to_string())
                .env("WDB_REPLAY_SITE", &key)
                .output()
                .unwrap();
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(out.status.success(), "{err}");
            assert_eq!(err.trim(), format!("WDB_REPLAY_APPLIED {key}"));
        }
    }

    #[test]
    fn second_control_counts_only_matching_evaluations() {
        const NAME: &str = "switches::second_control_counts_only_matching_evaluations";
        const INPUT: &str = "WDB_TEST_SECOND_CONTROL";
        if let Ok(mode) = std::env::var(INPUT) {
            assert!(!gate(41, 1));
            assert!(flip(42, 0, true));
            match mode.as_str() {
                "gate" => {
                    assert!(!gate(42, 1));
                    assert!(!gate(41, 1));
                    assert!(gate(42, 1));
                    assert!(!gate(42, 1));
                }
                "invert" => {
                    assert!(!flip(42, 1, false));
                    assert!(flip(42, 1, false));
                    assert!(flip(42, 1, true));
                }
                "once" => assert!(flip(42, 1, true)),
                _ => unreachable!(),
            }
            return;
        }
        let key = format!("42/{}", 1usize | (1 << (usize::BITS - 2)));
        for mode in ["invert", "gate", "once"] {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--nocapture"])
                .env(INPUT, mode)
                .env("WDB_REPLAY_SITE", &key)
                .output()
                .unwrap();
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(out.status.success(), "{err}");
            if mode == "once" {
                assert!(err.is_empty(), "{err}");
            } else {
                assert_eq!(err.trim(), format!("WDB_REPLAY_APPLIED {key}"));
            }
        }
    }

    #[test]
    fn only_the_first_transition_at_the_selected_operand_changes() {
        const NAME: &str = "switches::only_the_first_transition_at_the_selected_operand_changes";
        const INPUT: &str = "WDB_TEST_TRANSITION_INITIAL";
        if let Ok(raw) = std::env::var(INPUT) {
            let b = raw.parse::<bool>().unwrap();
            assert_eq!(flip(41, 1, !b), !b);
            assert_eq!(flip(42, 0, !b), !b);
            assert_eq!(flip(42, 1, b), b);
            assert_eq!(flip(42, 1, b), b);
            assert_eq!(flip(42, 1, !b), b);
            assert_eq!(flip(42, 1, !b), !b);
            assert_eq!(flip(42, 1, b), b);
            return;
        }
        let key = format!("42/{}", 1usize | (1 << (usize::BITS - 1)));
        for value in ["true", "false"] {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--nocapture"])
                .env(INPUT, value)
                .env("WDB_REPLAY_SITE", &key)
                .output()
                .unwrap();
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(out.status.success(), "{err}");
            assert_eq!(err.trim(), format!("WDB_REPLAY_APPLIED {key}"));
        }
    }
}

// Exercise the injected return checker itself on the normal CI path. These
// fixtures do not depend on an observation report or a subprocess.
mod flow {
    include!("trace/flow_probe.rs");

    fn target_faults<E: 'static>() -> Option<Faults<E>> {
        None
    }
    fn other_error(_: std::any::TypeId, text: &'static str) -> Box<dyn Any> {
        Box::new(text)
    }

    #[test]
    fn visitor_errors_can_borrow_and_preserve_the_original_failure() {
        let input = String::from("borrowed diagnostic");
        let frame = Frame::default();
        let result = visitor::<(), _>(Err(input.as_str()), &frame, 17, |_| {
            panic!("a real error must not request a substitute")
        });
        let observed = frame.finish(Visitor(result));
        assert_eq!(observed.message().as_deref(), Some(input.as_str()));
        assert_eq!(observed.0, Err(input.as_str()));
    }

    #[test]
    fn callback_verdict_waits_for_retirement_and_preserves_the_original_error() {
        for (mode, error) in [(1, EXPECTED), (3, OTHER)] {
            let retired = std::sync::atomic::AtomicBool::new(false);
            let verdict = catch_unwind(|| {
                fixture(|| {
                    let pending = Pending::default();
                    let frame = Frame::default();
                    frame.selected.set(Some((5, mode)));
                    frame.labels.set(Some(faults::<String>().unwrap().labels));
                    assert_eq!(frame.callback(&pending, Err::<(), _>(error)), Err(error));
                    retired.store(true, Ordering::SeqCst);
                    pending.retired(Err::<(), _>("outer controller"))
                })
            });
            assert!(retired.load(Ordering::SeqCst));
            if mode == 1 {
                assert_eq!(verdict.unwrap(), Ok(()));
            } else {
                assert!(
                    verdict
                        .unwrap_err()
                        .downcast::<String>()
                        .unwrap()
                        .contains("WDB_OWNER_RESIDUAL 5/3")
                );
            }
        }
    }

    #[test]
    fn only_the_private_return_signal_can_end_a_fault_trial() {
        let result: Result<(), String> = fixture(|| {
            let frame = Frame::default();
            frame.selected.set(Some((5, 1)));
            frame.labels.set(Some(faults::<String>().unwrap().labels));
            frame.finish(Err(EXPECTED.into()))
        });
        assert!(result.is_ok());
        let unrelated =
            catch_unwind(|| fixture::<()>(|| std::panic::panic_any(42_u64))).unwrap_err();
        assert_eq!(unrelated.downcast_ref::<u64>(), Some(&42));
        let normal: Result<(), &str> = fixture(|| Err("ordinary fixture failure"));
        assert_eq!(normal, Err("ordinary fixture failure"));
    }

    #[test]
    fn the_owner_must_preserve_the_residual_without_continuing() {
        for (continued, outcome) in [
            (true, Ok(())),
            (true, Err(EXPECTED)),
            (false, Err(OTHER)),
            (false, Ok(())),
        ] {
            let verdict = catch_unwind(|| {
                fixture(|| {
                    let frame = Frame::default();
                    frame.selected.set(Some((7, 2)));
                    frame.labels.set(Some(faults::<String>().unwrap().labels));
                    if continued {
                        frame.after(7, ());
                    }
                    frame.finish(outcome)
                })
            });
            let message = verdict.unwrap_err().downcast::<String>().unwrap();
            assert!(message.contains("WDB_OWNER_RESIDUAL 7/2"));
        }
    }

    #[test]
    fn a_concrete_parse_error_must_match_the_entire_returned_diagnostic() {
        for mode in 1..=3 {
            let verdict = catch_unwind(|| {
                fixture(|| {
                    let pair = faults::<std::num::ParseIntError>().unwrap();
                    let frame = Frame::default();
                    frame.selected.set(Some((8, mode)));
                    frame.labels.set(Some(pair.labels));
                    let text = match mode {
                        1 => pair.expected.to_string(),
                        2 => format!("context: {}", pair.expected),
                        _ => pair.substituted.unwrap().to_string(),
                    };
                    frame.finish(Err::<(), _>(text))
                })
            });
            if mode == 1 {
                assert_eq!(verdict.unwrap(), Ok(()));
            } else {
                let message = verdict.unwrap_err().downcast::<String>().unwrap();
                assert!(message.contains(&format!("WDB_OWNER_RESIDUAL 8/{mode}")));
            }
        }
    }

    #[test]
    fn single_label_control_changes_the_returned_error_before_observation() {
        let original = faults::<std::path::StripPrefixError>()
            .unwrap()
            .expected
            .to_string();
        for (continued, text, should_change) in [
            (false, original.as_str(), true),
            (true, original.as_str(), false),
            (false, "unrelated", false),
        ] {
            let pending = Pending::default();
            let frame = Frame::default();
            let failure = faults::<std::path::StripPrefixError>().unwrap();
            assert!(failure.substituted.is_none());
            frame.selected.set(Some((9, 3)));
            frame.continued.set(continued);
            frame.labels.set(Some(failure.labels));
            frame.substitute_return.set(true);
            let out = frame.callback(&pending, Err::<(), _>(text.to_owned()));
            if should_change {
                assert_eq!(out.unwrap_err(), OTHER);
                let Returned(site, mode, continued, message, at_return) = pending.0.take().unwrap();
                assert_eq!((site, mode, continued, at_return), (9, 3, false, true));
                assert_eq!(message.unwrap(), OTHER);
            } else {
                assert_eq!(out.unwrap_err(), text);
                assert!(matches!(
                    pending.0.take(),
                    Some(Returned(9, 3, _, None, true))
                ));
            }
        }
        assert!(!Ok::<(), String>(()).substitute());
        assert!(!Err::<(), _>(std::fmt::Error).substitute());
    }

    #[test]
    fn genuine_errors_and_absence_are_never_recovered() {
        let frame = Frame::default();
        assert_eq!(Err::<(), _>("original").inject(&frame, 0), Err("original"));
        assert_eq!(None::<u8>.inject(&frame, 0), None);
        assert_eq!(frame.selected.get(), None);
        assert_eq!(
            error::<std::io::Error>(EXPECTED).unwrap().to_string(),
            EXPECTED
        );
        assert_eq!(error::<String>(OTHER).as_deref(), Some(OTHER));
        assert!(error::<u8>(EXPECTED).is_none());
    }
}

// Exercise production discovery against tiny workspaces without scanning the
// developer's checkout. The same fixtures run in the instrumented binary.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn hash(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
#[path = "plan/catalog.rs"]
mod catalog;
#[path = "../src/discovery.rs"]
mod discovery;

#[path = "plan/dispatch.rs"]
mod dispatch;
