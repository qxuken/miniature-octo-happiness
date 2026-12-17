//! Compare executed rows independently in each profile. In particular, never
//! complete a debug pair with a release observation, or vice versa.
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};

fn atom(row: u32, index: usize) -> u32 {
    (row >> (1 + 2 * index)) & 3
}

// Verify both the result and which operands really ran. A skipped operand
// cannot supply evidence for a pair. The postfix model has no side effects.
fn valid(formula: &str, width: usize, row: u32) -> bool {
    if !(2..=15).contains(&width) || row >> (2 * width + 1) != 0 {
        return false;
    }
    let mut stack = Vec::new();
    let mut index = 0;
    let mut observed = 0;
    for token in formula.bytes() {
        if token == b'x' {
            if index == width {
                return false;
            }
            let value = atom(row, index);
            if value == 3 {
                return false;
            }
            if value != 0 {
                observed |= 1u32 << index;
            }
            stack.push((value == 2, 1u32 << index));
            index += 1;
        } else {
            let (Some((right, b)), Some((left, a))) = (stack.pop(), stack.pop()) else {
                return false;
            };
            stack.push(match token {
                b'&' if left => (right, a | b),
                b'|' if !left => (right, a | b),
                b'&' | b'|' => (left, a),
                _ => return false,
            });
        }
    }
    index == width && stack == [(row & 1 == 1, observed)]
}

fn pairs(width: usize, rows: &[u32]) -> bool {
    (0..width).all(|i| {
        rows.iter().any(|&a| {
            a & 1 == 0
                && atom(a, i) == 1
                && rows.iter().any(|&b| {
                    b & 1 == 1
                        && atom(b, i) == 2
                        && (0..width).all(|j| {
                            j == i || atom(a, j) == 0 || atom(b, j) == 0 || atom(a, j) == atom(b, j)
                        })
                })
        })
    })
}

pub(super) fn classify(d: &Value, rows: &[u32]) -> &'static str {
    if rows.is_empty() {
        return "unseen";
    }
    let width = d["conditions"].as_array().unwrap().len();
    let all = match d["kind"].as_str().unwrap() {
        "match" => {
            let arms = d["alternatives"].as_array().unwrap().len();
            assert!(rows.iter().all(|&n| (n as usize) < arms));
            (0..arms).all(|n| rows.contains(&(n as u32)))
        }
        "for_iteration" => {
            assert!(rows.iter().all(|n| (1..=5).contains(n)));
            (1..=5).all(|n| rows.contains(&n))
        }
        _ if width == 1 => {
            assert!(rows.iter().all(|&n| n <= 1));
            rows.contains(&0) && rows.contains(&1)
        }
        _ => {
            let formula = d["boolean_postfix"].as_str().unwrap();
            for &row in rows {
                assert!(valid(formula, width, row), "{} {formula} {row}", d["id"]);
            }
            pairs(width, rows)
        }
    };
    if all { "complete" } else { "partial" }
}

#[test]
fn masked_inputs_and_inconsistent_results_cannot_supply_pairs() {
    // A && B: false/skip, true/false, true/true
    for row in [2, 12, 21] {
        assert!(valid("xx&", 2, row));
    }
    for row in [0, 3, 4, 6, 10, 13, 20, 22, 23, 85] {
        assert!(!valid("xx&", 2, row));
    }
    assert!(pairs(2, &[2, 12, 21]));
    assert!(!pairs(2, &[2, 21]));
    assert!(!pairs(2, &[12, 21]));
    // (A && B) || C: 0-0, 100, 11-, 0-1
    for row in [34, 44, 21, 67] {
        assert!(valid("xx&x|", 3, row));
    }
    assert!(pairs(3, &[34, 44, 21, 67]));
    assert!(!pairs(3, &[34, 44, 21]));
}

#[test]
fn a_break_does_not_count_as_exhaustion_and_a_default_arm_is_required() {
    let loop_site = serde_json::json!({"kind":"for_iteration","conditions":[{}]});
    assert_eq!(classify(&loop_site, &[1, 2, 3, 4]), "partial");
    assert_eq!(classify(&loop_site, &[1, 2, 3, 4, 5]), "complete");
    let arms = serde_json::json!({"kind":"match","conditions":[{}],"alternatives":["A","B","_"]});
    assert_eq!(classify(&arms, &[0, 0, 1]), "partial");
    assert_eq!(classify(&arms, &[0, 1, 2]), "complete");
}

#[test]
#[ignore = "requires both observe_tooling runs on this source"]
fn compare_profiles() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let read = |file: &str| -> Value {
        serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap()
    };
    let inventory = read("review/inventory.json");
    let review = read("review/review.json");
    assert_eq!(inventory["source_set_sha256"], review["source_set_sha256"]);
    let runs = ["debug", "release"].map(|mode| {
        let run = read(&format!("observed/{mode}/observations.json"));
        assert_eq!(run["profile"], mode);
        assert_eq!(run["host"], super::scope::host());
        assert_eq!(run["probe"], super::fingerprint());
        assert_eq!(run["source"], inventory["source_set_sha256"]);
        run
    });
    let mut totals = BTreeMap::<_, usize>::new();
    let mut table = String::from("id\ttier\tdisposition\tdebug\trelease\n");
    let records = review["records"].as_array().unwrap();
    let decisions = inventory["decisions"].as_array().unwrap();
    assert_eq!(records.len(), decisions.len());
    let mut seen = [0; 2];
    for (r, d) in records.iter().zip(decisions) {
        if r["scope"] != "tooling" {
            continue;
        }
        let id = r["id"].as_str().unwrap();
        assert_eq!(id, d["id"]);
        let target = d["target"].as_str().unwrap();
        let tier = r["tooling_tier"].as_str().unwrap();
        let status = r["disposition"].as_str().unwrap();
        let [debug, release] = [0, 1].map(|i| {
            let run = &runs[i];
            let Some(rows) = run["rows"][id].as_object() else {
                return "unseen";
            };
            seen[i] += 1;
            assert!(run["suites"][target].as_u64().unwrap() > 0);
            let codes = rows
                .keys()
                .map(|code| code.parse().unwrap())
                .collect::<Vec<_>>();
            classify(d, &codes)
        });
        let ledger = r["historical_rows"].as_array().unwrap().iter().any(|h| {
            h["reference"]
                .as_str()
                .is_some_and(|p| p.starts_with("docs/decisions/tooling-observed-"))
        });
        let controlled = r["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name.as_str().unwrap().starts_with("BATCH-"));
        if (ledger || controlled) && super::scope::scope().contains(id) {
            for outcome in [debug, release] {
                if ledger && tier == "C" {
                    assert_ne!(outcome, "unseen", "{id}");
                } else {
                    assert_eq!(outcome, "complete", "{id}");
                }
            }
        }
        table.push_str(&format!("{id}\t{tier}\t{status}\t{debug}\t{release}\n"));
        *totals.entry((tier, status, debug, release)).or_default() += 1;
    }
    for i in 0..2 {
        assert_eq!(seen[i], runs[i]["rows"].as_object().unwrap().len());
        assert!(seen[i] > 0);
    }
    for (key, count) in totals {
        println!("{key:?} {count}");
    }
    fs::write(root.join("observed/comparison.tsv"), table).unwrap();
}
