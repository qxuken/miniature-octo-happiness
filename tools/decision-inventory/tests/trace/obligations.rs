//! Derive the possible event rows independently of the observation classifier.
//! The full truth table is a test input for the classifier only. A real witness
//! must come from a single profile's unmodified observation report.
use super::check::classify;
use serde_json::Value;
use std::collections::BTreeSet;
#[path = "domains.rs"]
mod domains;
#[path = "receipts.rs"]
mod receipts;
#[path = "reuse.rs"]
mod reuse;

enum Tree {
    Leaf(usize),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
}

impl Tree {
    // Consume the expression from the root, numbering leaves right to left.
    fn parse(tokens: &mut std::str::Bytes<'_>, count: &mut usize) -> Self {
        match tokens.next_back().unwrap() {
            b'x' => {
                *count -= 1;
                Self::Leaf(*count)
            }
            op => {
                let right = Box::new(Self::parse(tokens, count));
                let left = Box::new(Self::parse(tokens, count));
                match op {
                    b'&' => Self::And(left, right),
                    b'|' => Self::Or(left, right),
                    _ => panic!("unknown Boolean operator"),
                }
            }
        }
    }
    fn eval(&self, bits: usize, trace: &mut u32) -> bool {
        match self {
            Self::Leaf(i) => {
                let value = bits & (1 << i) != 0;
                *trace |= (1 + u32::from(value)) << (2 * i + 1);
                value
            }
            Self::And(a, b) => a.eval(bits, trace) && b.eval(bits, trace),
            Self::Or(a, b) => a.eval(bits, trace) || b.eval(bits, trace),
        }
    }
}

// Multiple input assignments can encode the same short-circuit row. A valid
// pair has a completion of both rows differing in just the selected atom.
struct Obligation {
    name: String,
    witnesses: BTreeSet<(u32, u32)>,
}
struct Model {
    possible: BTreeSet<u32>,
    required: Vec<Obligation>,
}

impl Model {
    fn new(d: &Value) -> Self {
        let width = d["conditions"].as_array().unwrap().len();
        if width == 1 {
            let labels: Vec<_> = match d["kind"].as_str().unwrap() {
                "for_iteration" => vec![
                    (1, "first"),
                    (2, "later"),
                    (3, "end-empty"),
                    (4, "end-one"),
                    (5, "end-many"),
                ],
                "match" => d["alternatives"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .enumerate()
                    .map(|(i, _)| (i as u32, "arm"))
                    .collect(),
                "try_propagation" => vec![(0, "residual"), (1, "continued")],
                "pattern_test" | "let_else" | "if" | "while" | "match_guard" => {
                    vec![(0, "false"), (1, "true")]
                }
                other => panic!("unexpected unary decision {other}"),
            };
            assert!(!labels.is_empty());
            return Self {
                possible: labels.iter().map(|(code, _)| *code).collect(),
                required: labels
                    .into_iter()
                    .map(|(code, name)| Obligation {
                        name: if name == "arm" {
                            format!("arm-{code}")
                        } else {
                            name.to_owned()
                        },
                        witnesses: BTreeSet::from([(code, code)]),
                    })
                    .collect(),
            };
        }
        assert!((2..=15).contains(&width));
        let mut tokens = d["boolean_postfix"].as_str().unwrap().bytes();
        let mut count = width;
        let tree = Tree::parse(&mut tokens, &mut count);
        assert_eq!((tokens.next(), count), (None, 0));
        let table = (0..1 << width)
            .map(|bits| {
                let mut row = 0;
                let value = tree.eval(bits, &mut row);
                row | u32::from(value)
            })
            .collect::<Vec<_>>();
        let required = (0..width)
            .map(|i| {
                let witnesses = table
                    .iter()
                    .enumerate()
                    .filter_map(|(bits, &lo)| {
                        let hi = table[bits | (1 << i)];
                        (lo & 1 == 0 && hi & 1 == 1).then_some((lo, hi))
                    })
                    .collect::<BTreeSet<_>>();
                assert!(!witnesses.is_empty());
                Obligation {
                    name: format!("atom-{i}"),
                    witnesses,
                }
            })
            .collect();
        Self {
            possible: table.into_iter().collect(),
            required,
        }
    }
    fn missing(&self, rows: &BTreeSet<u32>) -> Vec<&str> {
        assert!(rows.is_subset(&self.possible), "impossible observation");
        self.required
            .iter()
            .filter(|o| {
                !o.witnesses
                    .iter()
                    .any(|(x, y)| rows.contains(x) && rows.contains(y))
            })
            .map(|o| o.name.as_str())
            .collect()
    }

    // Suggest a small set of additional fixture outcomes, retaining every
    // existing observation in this profile. These are inputs to design, never
    // observations. Prefer pairs that can reuse an existing short-circuit row.
    fn additions(&self, d: &Value, rows: &BTreeSet<u32>) -> BTreeSet<u32> {
        let mut trial = rows.clone();
        for obligation in &self.required {
            let &(lo, hi) = obligation
                .witnesses
                .iter()
                .min_by_key(|(a, b)| {
                    usize::from(!trial.contains(a)) + usize::from(!trial.contains(b))
                })
                .unwrap();
            trial.extend([lo, hi]);
        }
        // A later pair can make an earlier suggestion redundant. The result
        // is irredundant, with no promise of a global minimum.
        for row in trial.difference(rows).copied().collect::<Vec<_>>() {
            trial.remove(&row);
            if !self.missing(&trial).is_empty() {
                trial.insert(row);
            }
        }
        assert!(self.missing(&trial).is_empty());
        let complete = |set: &BTreeSet<u32>| {
            classify(d, &set.iter().copied().collect::<Vec<_>>()) == "complete"
        };
        assert!(complete(&trial));
        let extra = trial.difference(rows).copied().collect::<BTreeSet<_>>();
        for row in &extra {
            trial.remove(row);
            assert!(!complete(&trial));
            trial.insert(*row);
        }
        extra
    }

    // Remove every possible low or high witness for one obligation at a time.
    // Duplicating all surviving evidence must not restore independence.
    fn controls(&self, d: &Value, evidence: &BTreeSet<u32>) -> usize {
        let verdict = |rows: &BTreeSet<u32>| {
            let codes = rows.iter().copied().collect::<Vec<_>>();
            let result = classify(d, &codes);
            let expected = if rows.is_empty() {
                "unseen"
            } else if self.missing(rows).is_empty() {
                "complete"
            } else {
                "partial"
            };
            assert_eq!(result, expected, "{}", d["id"]);
            result
        };
        assert_eq!(verdict(evidence), "complete");
        let mut cuts = BTreeSet::new();
        for o in &self.required {
            for high in [false, true] {
                let cut = o
                    .witnesses
                    .iter()
                    .map(|&(a, b)| if high { b } else { a })
                    .collect::<BTreeSet<_>>();
                let kept = evidence.difference(&cut).copied().collect::<BTreeSet<_>>();
                assert!(self.missing(&kept).contains(&o.name.as_str()));
                if cuts.insert(kept.clone()) {
                    let expected = verdict(&kept);
                    assert_ne!(expected, "complete");
                    let duplicated = kept.iter().chain(&kept).copied().collect::<Vec<_>>();
                    assert_eq!(classify(d, &duplicated), expected);
                }
            }
        }
        cuts.len()
    }
}

fn event(d: &Value, code: u32) -> String {
    let width = d["conditions"].as_array().unwrap().len();
    if width == 1 {
        return code.to_string();
    }
    let mask: String = (0..width)
        .map(|i| match (code >> (1 + 2 * i)) & 3 {
            0 => '-',
            1 => '0',
            2 => '1',
            _ => unreachable!(),
        })
        .collect();
    format!("{mask}={}", code & 1)
}

#[test]
fn fixture_plans_reuse_actual_rows_and_keep_skipped_inputs_unknown() {
    let site = serde_json::json!({"kind":"if","conditions":[{},{}],"boolean_postfix":"xx&"});
    let model = Model::new(&site);
    assert_eq!(event(&site, 2), "0-=0");
    assert_eq!(event(&site, 12), "10=0");
    assert_eq!(event(&site, 21), "11=1");
    assert_eq!(
        model.additions(&site, &BTreeSet::from([2, 21])),
        BTreeSet::from([12])
    );
    assert_eq!(
        model.additions(&site, &BTreeSet::from([12, 21])),
        BTreeSet::from([2])
    );
    assert!(model.additions(&site, &model.possible).is_empty());
}

fn observations(run: &Value, id: &str) -> BTreeSet<u32> {
    let Some(entries) = run["rows"].get(id) else {
        return BTreeSet::new();
    };
    let entries = entries.as_object().unwrap();
    assert!(!entries.is_empty());
    entries
        .iter()
        .map(|(key, fixture)| {
            assert!(fixture.as_str().is_some_and(|s| !s.trim().is_empty()));
            let number = key.parse::<u32>().unwrap();
            assert_eq!(number.to_string(), *key);
            number
        })
        .collect()
}

#[test]
fn never_pool_profiles_or_replace_an_independent_pair_with_a_branch() {
    let d = serde_json::json!({"kind":"if","conditions":[{},{}],"boolean_postfix":"xx&"});
    let m = Model::new(&d);
    assert_eq!(m.possible, BTreeSet::from([2, 12, 21]));
    assert_eq!(m.missing(&BTreeSet::from([2, 21])), ["atom-1"]);
    assert_eq!(m.missing(&BTreeSet::from([12, 21])), ["atom-0"]);
    assert_eq!(m.controls(&d, &m.possible), 3);
    let arms = serde_json::json!({"kind":"match","conditions":[{}],"alternatives":["A","A","_"]});
    assert_eq!(
        Model::new(&arms).missing(&BTreeSet::from([0, 2])),
        ["arm-1"]
    );
    let loop_site = serde_json::json!({"kind":"for_iteration","conditions":[{}]});
    assert_eq!(
        Model::new(&loop_site).missing(&BTreeSet::from([1, 2, 3, 4])),
        ["end-many"]
    );
}

#[test]
#[should_panic(expected = "impossible observation")]
fn a_skipped_operand_cannot_be_invented() {
    let d = serde_json::json!({"kind":"if","conditions":[{},{}],"boolean_postfix":"xx&"});
    Model::new(&d).missing(&BTreeSet::from([10]));
}

#[test]
#[ignore = "requires r1-review and both corresponding observation profiles"]
fn audit_all() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let read = |name: &str| -> Value {
        serde_json::from_slice(&std::fs::read(root.join(name)).unwrap()).unwrap()
    };
    let inv = read("review/inventory.json");
    let review = read("review/review.json");
    assert_eq!(review["source_set_sha256"], inv["source_set_sha256"]);
    let runs = ["debug", "release"].map(|profile| {
        let run = read(&format!("observed/{profile}/observations.json"));
        assert_eq!(run["source"], inv["source_set_sha256"]);
        assert_eq!(run["probe"], super::fingerprint());
        assert_eq!(run["profile"], profile);
        assert_eq!(run["host"], super::scope::host());
        run
    });
    let decisions = inv["decisions"].as_array().unwrap();
    let records = review["records"].as_array().unwrap();
    assert_eq!(records.len(), decisions.len());
    domains::audit(&inv, &review, &runs);
    let mut report = String::from("id\twork\tcontrols\tdebug_missing\trelease_missing\n");
    let mut plan =
        String::from("id\towner\tprofile\tstate\tneeded\tproposed_events\tobserved_leads\n");
    let mut additions = [0usize; 2];
    let mut reuse = reuse::Reuse::default();
    let (mut sites, mut open, mut cuts, mut complete) = (0, 0, 0, 0);
    let mut observed_cuts = [0usize; 2];
    let mut ids = BTreeSet::new();
    let mut seen = [0usize; 2];
    for (d, r) in decisions.iter().zip(records) {
        let id = d["id"].as_str().unwrap();
        assert_eq!(id, r["id"]);
        assert!(ids.insert(id));
        for (i, run) in runs.iter().enumerate() {
            if run["rows"].get(id).is_some() {
                assert_eq!(r["scope"], "tooling", "{id}");
                assert!(
                    run["suites"][d["target"].as_str().unwrap()]
                        .as_u64()
                        .unwrap()
                        > 0
                );
                seen[i] += 1;
            }
        }
        if r["tooling_tier"] != "A" {
            continue;
        }
        sites += 1;
        let model = Model::new(d);
        let negative = model.controls(d, &model.possible);
        cuts += negative;
        let missing = [0, 1].map(|index| {
            let run = &runs[index];
            let rows = observations(run, id);
            let missing = model.missing(&rows);
            assert_eq!(
                missing.is_empty(),
                classify(d, &rows.iter().copied().collect::<Vec<_>>()) == "complete",
                "{id}"
            );
            if missing.is_empty() {
                observed_cuts[index] += model.controls(d, &rows);
            }
            if r["disposition"] == "G" {
                let extra = model.additions(d, &rows);
                additions[index] += extra.len();
                let state = if run["suites"].get(d["target"].as_str().unwrap()).is_none() {
                    "outside-suites"
                } else if rows.is_empty() {
                    "unseen"
                } else if extra.is_empty() {
                    "needs-control"
                } else {
                    "partial"
                };
                let proposed = extra.into_iter().map(|n| event(d, n)).collect::<Vec<_>>();
                let leads = rows
                    .iter()
                    .map(|&n| {
                        let key = n.to_string();
                        let names = run["witnesses"][id][&key].as_array().unwrap();
                        assert!(names.contains(&run["rows"][id][&key]));
                        format!("{}@{}", event(d, n), names[0].as_str().unwrap())
                    })
                    .collect::<Vec<_>>();
                plan.push_str(&format!(
                    "{id}\t{}\t{}\t{state}\t{}\t{}\t{}\n",
                    d["owner"].as_str().unwrap(),
                    run["profile"].as_str().unwrap(),
                    missing.join(","),
                    proposed.join(","),
                    leads.join(",")
                ));
            }
            missing.join(",")
        });
        if r["disposition"] == "G" {
            open += 1;
            reuse.add(d, &runs);
            complete += usize::from(missing.iter().all(String::is_empty));
            let work = r["suggestion"]["work"].as_str().unwrap();
            report.push_str(&format!(
                "{id}\t{work}\t{negative}\t{}\t{}\n",
                missing[0], missing[1]
            ));
        }
    }
    let counts = review["individual_gap_counts"].as_object().unwrap();
    assert_eq!(
        counts.get("tooling"),
        (open > 0).then(|| serde_json::json!(open)).as_ref()
    );
    for (i, run) in runs.iter().enumerate() {
        assert!(seen[i] > 0);
        assert_eq!(seen[i], run["rows"].as_object().unwrap().len());
    }
    assert!(sites > 0);
    println!(
        "{sites} Tier A models, {cuts} missing-evidence controls and duplicates, {open} open, {complete} with both natural profiles complete"
    );
    println!(
        "Missing-evidence controls on complete natural rows in debug and release {observed_cuts:?}"
    );
    std::fs::write(root.join("observed/obligations.tsv"), report).unwrap();
    assert_eq!(plan.lines().count(), 1 + 2 * open);
    println!("Additional fixture events proposed per profile {additions:?}");
    std::fs::write(root.join("observed/fixture-plan.tsv"), plan).unwrap();
    std::fs::write(root.join("observed/fixture-reuse.tsv"), reuse.report()).unwrap();
}
