//! Replay the emitted plan without importing the classifier, pair builder
//! or ledger evaluator. CI runs this after the single strict reconciliation.
use serde_json::Value;
use std::{fs, path::Path};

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
    for (d, r) in decisions.iter().zip(records) {
        let id = d["id"].as_str().unwrap();
        assert_eq!(id, r["id"]);
        let tooling = review["target_scopes"][d["target"].as_str().unwrap()] == "tooling";
        assert_eq!(tooling, r["scope"] == "tooling", "{id}");
        assert_eq!(r.get("tooling_tier").is_some(), tooling, "{id}");
        if tooling {
            assert!(
                matches!(r["tooling_tier"].as_str(), Some("A" | "B" | "C")),
                "{id}"
            );
        }
        let open = tooling && r["disposition"] == "G";
        assert_eq!(r.get("suggestion").is_some(), open, "{id}");
        let width = d["conditions"].as_array().unwrap().len();
        let boolean = matches!(
            d["kind"].as_str(),
            Some("if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or")
        );
        let pairs = r["suggestion"].get("draft_pairs");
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
    assert!(checked > 0);
    println!("Replayed {checked} tooling pairs");
}
