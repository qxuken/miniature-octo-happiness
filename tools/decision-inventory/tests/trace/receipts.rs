//! Cross-check the short replay against the exploration which supplied its
//! candidates. Discovery may try other tests first. A pin may not substitute
//! one of those tests when the reviewed test no longer catches the change.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

type Pins = BTreeMap<(String, String), String>;

fn pins(records: &[Value], ledger: &str) -> Pins {
    let mut expected = Pins::new();
    for record in records {
        for h in record["historical_rows"].as_array().unwrap() {
            if h["reference"] != ledger {
                continue;
            }
            assert_eq!(h["status"], "E");
            let id = record["id"].as_str().unwrap();
            let cell = h["row"]
                .as_str()
                .unwrap()
                .strip_suffix(" |")
                .unwrap()
                .rsplit_once(" | ")
                .unwrap()
                .1;
            for field in cell.split(", ") {
                let (op, name) = field.split_once('=').unwrap();
                assert!(
                    expected
                        .insert((id.into(), op.into()), name.into())
                        .is_none()
                );
            }
        }
    }
    assert!(!expected.is_empty());
    expected
}

fn key(row: &Value) -> (String, String) {
    let op = match row["binding"].as_str() {
        Some(binding) => binding.into(),
        None => format!(
            "{}/{}",
            row["change"].as_str().unwrap(),
            row["slot"].as_u64().unwrap()
        ),
    };
    (row["id"].as_str().unwrap().into(), op)
}

// The two negative propagation controls and the loop omissions must be
// activated assertions. A next-call omission also needs its first survivor.
fn agrees(expected: &Pins, full: &[Value], short: &[Value]) -> bool {
    let index = full
        .iter()
        .map(|row| (key(row), row))
        .collect::<BTreeMap<_, _>>();
    if index.len() != full.len() {
        return false;
    }
    let mut pending = expected.clone();
    for row in short {
        let k = key(row);
        let (Some(name), Some(&explored)) = (pending.remove(&k), index.get(&k)) else {
            return false;
        };
        if k.1.contains('/') {
            let hit = json!([name, "assertion"]);
            if row["trials"] != json!([hit])
                || explored["trials"].as_array().and_then(|a| a.last()) != Some(&hit)
            {
                return false;
            }
        } else {
            let pass = json!(["survived", true]);
            let fail = json!(["assertion", true]);
            let trials = if k.1.starts_with("next-") {
                json!([pass, pass, pass, pass, fail, fail, pass, fail])
            } else if k.1.starts_with("prefix-") {
                json!([pass, pass, pass, pass, fail, fail, fail])
            } else if k.1 == "propagate" || k.1.starts_with("later-") {
                json!([pass, pass, fail, fail])
            } else {
                return false;
            };
            if row != explored || row["test"] != name || row["outcomes"] != trials {
                return false;
            }
        }
    }
    pending.is_empty()
}

#[test]
fn replay_requires_exactly_one_detection_per_pin() {
    let pin = Pins::from([(("site".into(), "redirect/0".into()), "t::a".into())]);
    let full = [
        json!({"id":"site","change":"redirect","slot":0,"trials":[["t::b","survived"],["t::a","assertion"]]}),
    ];
    let short = [json!({"id":"site","change":"redirect","slot":0,"trials":[["t::a","assertion"]]})];
    assert!(agrees(&pin, &full, &short));
    assert!(!agrees(&pin, &full, &[]));
    assert!(!agrees(&pin, &[], &short));
    assert!(!agrees(&pin, &full, &full));
    assert!(!agrees(&pin, &full, &[short[0].clone(), short[0].clone()]));
    for bad in [json!(["t::a", "survived"]), json!(["t::b", "assertion"])] {
        let mut wrong = short.clone();
        wrong[0]["trials"][0] = bad;
        assert!(!agrees(&pin, &full, &wrong));
        assert!(!agrees(&pin, &wrong, &short));
    }
}

#[test]
fn matching_reports_cannot_hide_missing_activation() {
    let pin = Pins::from([(("site".into(), "propagate".into()), "t::a".into())]);
    let mut rows = [json!({"id":"site","binding":"propagate","test":"t::a",
        "outcomes":[["survived",true],["survived",true],["assertion",true],["assertion",true]]})];
    assert!(agrees(&pin, &rows, &rows));
    rows[0]["outcomes"][3][1] = json!(false);
    assert!(!agrees(&pin, &rows, &rows));
}

#[test]
#[ignore = "requires the three full comparisons and reviewed replays in both profiles"]
fn check_replays() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let read = |file: &str| -> Value {
        serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap()
    };
    let review = read("review/review.json");
    let probe = super::super::fingerprint();
    // Independently pin the runner inputs so two equally stale reports fail.
    let mut runner = Sha256::new();
    for name in [
        "tier_a",
        "switches",
        "propagation",
        "flow_probe",
        "loop_probe",
        "loops",
        "redirect",
    ] {
        runner.update(
            fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/trace/{name}.rs")))
                .unwrap(),
        );
    }
    let runner = format!("{:x}", runner.finalize());
    for mode in ["debug", "release"] {
        let obs = read(&format!("observed/{mode}/observations.json"));
        assert_eq!(obs["profile"], mode);
        assert_eq!(obs["probe"], probe);
        assert_eq!(obs["source"], review["source_set_sha256"]);
        let hash = format!("{:x}", Sha256::digest(serde_json::to_vec(&obs).unwrap()));
        for (ledger, full, short) in [
            ("observed-tier-a", "results", "reviewed"),
            ("loops", "loops", "loops-reviewed"),
            ("propagation", "propagation", "propagation-reviewed"),
        ] {
            let expected = pins(
                review["records"].as_array().unwrap(),
                &format!("docs/decisions/tooling-{ledger}.md"),
            );
            let [a, b] = [full, short].map(|name| {
                let report = read(&format!("tier-a/{mode}/{name}.json"));
                for field in ["profile", "probe", "source"] {
                    assert_eq!(report[field], obs[field]);
                }
                assert_eq!(report["observations"], hash);
                assert_eq!(report["runner"], runner);
                report
            });
            assert!(
                agrees(
                    &expected,
                    a["cases"].as_array().unwrap(),
                    b["cases"].as_array().unwrap()
                ),
                "{mode} {ledger}"
            );
            println!(
                "{mode} {ledger} matched {} reviewed controls",
                expected.len()
            );
        }
    }
}
