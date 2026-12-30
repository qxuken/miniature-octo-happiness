//! Check the inventory against the actual Rust syntax, including sites
//! without a test witness. This never issues a behavioral disposition.
#[path = "../trace/arm_value.rs"]
mod arm_value;
use super::contract;
use quote::ToTokens;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Range,
    path::Path,
};
use syn::{
    Expr,
    spanned::Spanned,
    visit::{self, Visit},
};

#[derive(Default)]
struct Index<'a>(BTreeMap<(&'static str, usize, usize), (&'a Expr, Vec<String>)>);
impl<'a> Index<'a> {
    fn add(&mut self, kind: &'static str, token: impl Spanned, input: &'a Expr) {
        let pos = token.span().byte_range();
        assert!(
            self.0
                .insert((kind, pos.start, pos.end), (input, vec![]))
                .is_none()
        );
    }
}
impl<'a> Visit<'a> for Index<'a> {
    fn visit_expr(&mut self, n: &'a Expr) {
        match n {
            Expr::Try(t) => self.add("try_propagation", t.question_token, &t.expr),
            Expr::ForLoop(t) => self.add("for_iteration", t.for_token, &t.expr),
            Expr::While(t) => self.add("while", t.while_token, &t.cond),
            Expr::If(t) => self.add("if", t.if_token, &t.cond),
            Expr::Let(t) => self.add("pattern_test", t.let_token, &t.expr),
            Expr::Match(t) => {
                let pos = t.match_token.span.byte_range();
                let labels = t
                    .arms
                    .iter()
                    .map(|arm| arm.pat.to_token_stream().to_string())
                    .collect();
                self.0
                    .insert(("match", pos.start, pos.end), (&t.expr, labels));
                for arm in &t.arms {
                    if let Some((_, expr)) = &arm.guard {
                        self.add("match_guard", expr, expr);
                    }
                }
            }
            Expr::Binary(t) => match t.op {
                syn::BinOp::And(_) => self.add("short_circuit_and", n, n),
                syn::BinOp::Or(_) => self.add("short_circuit_or", n, n),
                _ => {}
            },
            _ => {}
        }
        visit::visit_expr(self, n);
    }
    fn visit_local(&mut self, local: &'a syn::Local) {
        if let Some(init) = &local.init
            && init.diverge.is_some()
        {
            self.add("let_else", local.let_token, &init.expr);
        }
        visit::visit_local(self, local);
    }
}

// Consume the claimed tree from right to left, matching operator kind,
// operand order and exact source slices. Parentheses are transparent.
fn tree(
    expr: &Expr,
    formula: &mut std::str::Bytes<'_>,
    atoms: &mut std::slice::Iter<'_, Value>,
    file: &str,
    src: &str,
) -> bool {
    match expr {
        Expr::Group(g) => tree(&g.expr, formula, atoms, file, src),
        Expr::Paren(p) => tree(&p.expr, formula, atoms, file, src),
        Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) => {
            let op = if matches!(b.op, syn::BinOp::And(_)) {
                b'&'
            } else {
                b'|'
            };
            formula.next_back() == Some(op)
                && tree(&b.right, formula, atoms, file, src)
                && tree(&b.left, formula, atoms, file, src)
        }
        _ => {
            formula.next_back() == Some(b'x')
                && atoms
                    .next_back()
                    .is_some_and(|a| slice(a, expr.span().byte_range(), file, src))
        }
    }
}

fn slice(v: &Value, pos: Range<usize>, file: &str, src: &str) -> bool {
    v["file"] == file
        && v["start_byte"] == pos.start
        && v["end_byte"] == pos.end
        && src
            .get(pos)
            .is_some_and(|s| v["source"] == s && v["sha256"] == format!("{:x}", Sha256::digest(s)))
}

fn matches(index: &Index<'_>, file: &str, src: &str, d: &Value) -> bool {
    let l = &d["location"];
    let (
        Some(start),
        Some(end),
        Some(kind),
        Some(target),
        Some(conditions),
        Some(arms),
        Some(formula),
    ) = (
        l["start_byte"].as_u64(),
        l["end_byte"].as_u64(),
        d["kind"].as_str(),
        d["target"].as_str(),
        d["conditions"].as_array(),
        d["alternatives"].as_array(),
        d["boolean_postfix"].as_str(),
    )
    else {
        return false;
    };
    let Some((expr, labels)) = index.0.get(&(kind, start as usize, end as usize)) else {
        return false;
    };
    if d["id"] != format!("{target}:{file}:{start}:{end}:{kind}")
        || !slice(l, start as usize..end as usize, file, src)
        || contract(kind, conditions.len(), arms).is_none()
        || (kind == "match" && arms != labels)
    {
        return false;
    }
    let (mut ops, mut atoms) = (formula.bytes(), conditions.iter());
    tree(expr, &mut ops, &mut atoms, file, src)
        && ops.next_back().is_none()
        && atoms.next_back().is_none()
}

// The opt-in runner checks actual assertion failures. The routine plan
// replay can still reject missing slots, reordered operators, duplicated
// bindings and rows that no longer resolve to a decision in this source.
fn qualified(test: &str) -> bool {
    test.contains("::")
        && test.split("::").all(|name| {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}

#[path = "../trace/flow_binding.rs"]
mod flow_binding;

fn propagation(d: &Value, row: &str) -> bool {
    d["kind"] == "try_propagation"
        && row
            .strip_suffix(" |")
            .and_then(|s| s.rsplit_once(" | "))
            .and_then(|(_, field)| field.split_once('='))
            .is_some_and(|(op, test)| qualified(test) && flow_binding::valid(op))
}

#[path = "../trace/loop_binding.rs"]
mod loop_binding;

fn bounded_loop(d: &Value, row: &str) -> bool {
    d["kind"] == "for_iteration"
        && row
            .strip_suffix(" |")
            .and_then(|r| r.rsplit_once(" | "))
            .and_then(|(_, op)| op.split_once('='))
            .is_some_and(|(op, t)| {
                qualified(t)
                    && loop_binding::survivors(op).is_some()
                    && loop_binding::matches_exit(d["id"].as_str().unwrap_or_default(), op, t)
            })
}

fn single_binding(d: &Value) -> bool {
    d["conditions"].as_array().is_some_and(|inputs| {
        inputs.len() == 1
            && inputs[0]["source"]
                .as_str()
                .is_some_and(|s| s.trim_start().starts_with("let "))
    })
}

fn binding(d: &Value, row: &str) -> bool {
    let Some((_, evidence)) = row.strip_suffix(" |").and_then(|r| r.rsplit_once(" | ")) else {
        return false;
    };
    let expected = match d["kind"].as_str().unwrap() {
        "match" => {
            let Some(arms) = d["alternatives"].as_array().filter(|a| a.len() >= 2) else {
                return false;
            };
            vec![
                if arm_value::replacements(d).is_some() {
                    "arm-value"
                } else {
                    "redirect"
                };
                arms.len()
            ]
        }
        "try_propagation" => vec!["reject", "accept"],
        "for_iteration" => vec!["omit"],
        "if" | "while" if single_binding(d) => vec!["gate"],
        "pattern_test" | "let_else" => vec!["gate"],
        "if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or" => {
            d["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| {
                    if c["source"]
                        .as_str()
                        .is_some_and(|s| s.trim_start().starts_with("let "))
                    {
                        "gate"
                    } else {
                        "invert"
                    }
                })
                .collect()
        }
        _ => return false,
    };
    let mut entries = evidence.split(", ");
    for (slot, operation) in expected.iter().enumerate() {
        let Some((op, test)) = entries.next().and_then(|v| v.split_once('=')) else {
            return false;
        };
        let alternate = match *operation {
            "redirect" if expected.len() > 2 => op == format!("previous/{slot}"),
            "invert" => [
                "transition",
                "second",
                "third",
                "fourth",
                "fifth",
                "sixth",
                "seventh",
                "eighth",
                "ninth",
                "tenth",
                "eleventh",
                "twelfth",
            ]
            .iter()
            .any(|name| op == format!("{name}/{slot}")),
            "gate" => [
                "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
            ]
            .iter()
            .any(|name| op == format!("{name}-gate/{slot}")),
            _ => false,
        };
        if (!alternate && op != format!("{operation}/{slot}")) || !qualified(test) {
            return false;
        }
    }
    entries.next().is_none()
}

#[test]
fn evidence_needs_each_ordered_operator_and_a_qualified_test() {
    let site = serde_json::json!({"kind":"try_propagation"});
    let loop_site = serde_json::json!({"kind":"for_iteration"});
    assert!(bounded_loop(&loop_site, "| E | prefix-0=tests::two |"));
    assert!(bounded_loop(&loop_site, "| E | next-0=tests::two |"));
    assert!(bounded_loop(&loop_site, "| E | calls-0-1-7=tests::two |"));
    assert!(!bounded_loop(&loop_site, "| E | calls-0-1-7=two |"));
    assert!(!bounded_loop(&loop_site, "| E | next-01=tests::two |"));
    assert!(!bounded_loop(&site, "| E | prefix-0=tests::two |"));
    assert!(!bounded_loop(&loop_site, "| E | prefix-02=tests::two |"));
    assert!(!bounded_loop(&loop_site, "| E | prefix-2=two |"));
    assert!(!bounded_loop(
        &loop_site,
        &format!("| E | prefix-{}=tests::two |", usize::MAX)
    ));
    let guard = serde_json::json!({"kind":"if","conditions":[{"source":"let Ok(x) = fetch()"}]});
    let dispatch = serde_json::json!({"kind":"match","alternatives":["0","_"]});
    let full = "| E | redirect/0=tests::zero, redirect/1=tests::fallback |";
    assert!(binding(&dispatch, full));
    assert!(!binding(&dispatch, "| E | redirect/0=tests::zero |"));
    assert!(!binding(&dispatch, &full.replace("/1", "/0")));
    assert!(!binding(&dispatch, &full.replace("redirect", "invert")));
    assert!(!binding(&dispatch, &full.replace("redirect", "previous")));
    let three = serde_json::json!({"kind":"match","alternatives":["0","1","_"]});
    let both = "| E | redirect/0=tests::zero, previous/1=tests::one, previous/2=tests::fallback |";
    assert!(binding(&three, both));
    assert!(!binding(&three, &both.replace("previous/2", "previous/1")));
    assert!(!binding(&guard, full));
    assert!(binding(&guard, "| E | gate/0=tests::matched |"));
    assert!(!binding(&guard, "| E | invert/0=tests::matched |"));
    let boolean = serde_json::json!({"kind":"if","conditions":[{"source":"valid"}]});
    assert!(binding(&boolean, "| E | transition/0=tests::later |"));
    assert!(!binding(&boolean, "| E | transition/1=tests::later |"));
    assert!(!binding(&guard, "| E | transition/0=tests::later |"));
    let pattern = serde_json::json!({"kind":"pattern_test"});
    assert!(binding(&pattern, "| E | gate/0=tests::matched |"));
    assert!(binding(&guard, "| E | second-gate/0=tests::matched |"));
    assert!(binding(&pattern, "| E | second-gate/0=tests::matched |"));
    for name in ["ninth", "tenth", "eleventh", "twelfth"] {
        assert!(binding(&boolean, &format!("| E | {name}/0=tests::later |")));
        assert!(!binding(
            &pattern,
            &format!("| E | {name}-gate/0=tests::later |")
        ));
    }
    assert!(!binding(&boolean, "| E | thirteenth/0=tests::later |"));
    let fallback = serde_json::json!({"kind":"let_else"});
    for name in ["third", "fourth", "fifth", "sixth", "seventh", "eighth"] {
        assert!(binding(&boolean, &format!("| E | {name}/0=tests::later |")));
        assert!(binding(
            &fallback,
            &format!("| E | {name}-gate/0=tests::later |")
        ));
        assert!(!binding(
            &fallback,
            &format!("| E | {name}/0=tests::later |")
        ));
    }
    assert!(binding(&boolean, "| E | second/0=tests::later |"));
    assert!(!binding(&boolean, "| E | second-gate/0=tests::later |"));
    assert!(!binding(&pattern, "| E | second/0=tests::matched |"));
    assert!(!binding(&boolean, "| E | second/1=tests::later |"));
    assert!(!binding(&pattern, "| E | invert/0=tests::matched |"));
    assert!(!binding(&pattern, "| E | gate/1=tests::matched |"));
    let chain = serde_json::json!({"kind":"if","conditions":[{"source":"ok"},{"source":"let Some(v) = s"}]});
    assert!(binding(&chain, "| E | invert/0=t::a, gate/1=t::b |"));
    assert!(!binding(&chain, "| E | invert/0=t::a, invert/1=t::b |"));
    let valid = "| E | reject/0=tests::pass, accept/1=tests::reject |";
    assert!(binding(&site, valid));
    let flow = "| E | propagate=tests::pass |";
    assert!(propagation(&site, flow));
    assert!(propagation(&site, "| E | exit-propagate=tests::pass |"));
    assert!(!propagation(
        &site,
        "| E | exit-exit-propagate=tests::pass |"
    ));
    assert!(!propagation(&site, "| E | exit-later-123=tests::pass |"));
    assert!(!propagation(&site, "| E | later-123=tests::a |"));
    assert!(propagation(
        &site,
        &format!("| E | later-{}=tests::a |", "b".repeat(64))
    ));
    assert!(!binding(&site, flow));
    assert!(!propagation(&site, valid));
    assert!(!propagation(&serde_json::json!({"kind":"if"}), flow));
    assert!(!propagation(&site, "| E | propagate=pass |"));
    assert!(!propagation(
        &site,
        "| E | propagate=a::b, propagate=a::b |"
    ));
    for bad in [
        valid.replace("accept", "reject"),
        valid.replace("/1", "/0"),
        valid.replace("tests::", ""),
        valid.replace(", accept/1=tests::reject", ""),
        valid.replace(" | reject", " | accept/1=tests::reject, reject"),
    ] {
        assert!(!binding(&site, &bad));
    }
}

#[test]
#[ignore = "requires cargo r1-review output"]
fn tier_a_source_bindings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| -> Value {
        serde_json::from_slice(&fs::read(root.join("target/r1/review").join(name)).unwrap())
            .unwrap()
    };
    let inv = read("inventory.json");
    let review = read("review.json");
    assert_eq!(inv["source_set_sha256"], review["source_set_sha256"]);
    let decisions = inv["decisions"].as_array().unwrap();
    let rows = review["records"].as_array().unwrap();
    assert_eq!(decisions.len(), rows.len());
    let mut files = BTreeMap::<&str, Vec<_>>::new();
    let targets = inv["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["target"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    let mut ids = BTreeSet::new();
    const ASSERTIONS: &str = "docs/decisions/tooling-observed-tier-a.md";
    const LOOPS: &str = "docs/decisions/tooling-loops.md";
    const FLOW: &str = "docs/decisions/tooling-propagation.md";
    let mut expected = BTreeSet::new();
    for ledger in [ASSERTIONS, FLOW, LOOPS] {
        let text = fs::read_to_string(root.join(ledger)).unwrap();
        let before = expected.len();
        for line in text.lines().filter(|s| s.starts_with("| E | ")) {
            assert!(
                expected.insert((ledger, line.to_string())),
                "duplicate {line}"
            );
        }
        assert!(expected.len() > before, "empty ledger {ledger}");
    }
    let mut bound = BTreeSet::new();
    for (d, r) in decisions.iter().zip(rows) {
        assert_eq!(d["id"], r["id"]);
        if r["tooling_tier"] == "A" {
            assert_eq!(d["target"], r["target"]);
            assert!(targets.contains(d["target"].as_str().unwrap()));
            assert!(ids.insert(d["id"].as_str().unwrap()));
            for entry in r["historical_rows"].as_array().unwrap().iter().filter(|h| {
                h["reference"] == ASSERTIONS || h["reference"] == FLOW || h["reference"] == LOOPS
            }) {
                let line = entry["row"].as_str().unwrap();
                assert_eq!(entry["status"], "E");
                let ledger = entry["reference"].as_str().unwrap();
                assert!(
                    expected.remove(&(ledger, line.to_owned()))
                        && bound.insert(d["id"].as_str().unwrap())
                );
                let check = if ledger == LOOPS {
                    bounded_loop
                } else if ledger == FLOW {
                    propagation
                } else {
                    binding
                };
                assert!(check(d, line), "{line}");
            }
            files
                .entry(d["location"]["file"].as_str().unwrap())
                .or_default()
                .push(d);
        }
    }
    assert!(expected.is_empty(), "unbound evidence {expected:?}");
    println!("Checked {} named Tier A decision bindings", bound.len());
    assert!(!files.is_empty());
    for (file, entries) in &files {
        let src = fs::read_to_string(root.join(file)).unwrap();
        assert_eq!(inv["files"][file], format!("{:x}", Sha256::digest(&src)));
        let ast = syn::parse_file(&src).unwrap();
        let mut index = Index::default();
        index.visit_file(&ast);
        for &d in entries {
            let check = |row: &Value| matches(&index, file, &src, row);
            assert!(check(d), "stale decision {}", d["id"]);
            let mut wrong = d.clone();
            wrong["target"] = Value::String("other::binary".into());
            assert!(!check(&wrong), "accepted wrong target {}", d["id"]);
            let mut wrong = d.clone();
            wrong["conditions"][0]["sha256"] = Value::String("0".repeat(64));
            assert!(!check(&wrong), "accepted wrong hash {}", d["id"]);
            let mut wrong = d.clone();
            wrong["alternatives"][0] = Value::String("missing route".into());
            assert!(!check(&wrong), "accepted changed outcome {}", d["id"]);
            let mut wrong = d.clone();
            wrong["conditions"][0]["end_byte"] = Value::from(0);
            assert!(!check(&wrong), "accepted wrong operand {}", d["id"]);
            let mut wrong = d.clone();
            wrong["boolean_postfix"] =
                Value::String(format!("{}x", d["boolean_postfix"].as_str().unwrap()));
            assert!(!check(&wrong), "accepted surplus condition {}", d["id"]);
        }
    }
    println!(
        "Matched {} Tier A bindings in {} files and rejected {} altered records",
        ids.len(),
        files.len(),
        ids.len() * 5
    );
}

#[test]
fn arm_values_are_restricted_to_the_reviewed_operation() {
    let mut d = serde_json::json!({"kind":"match","owner":"calibrate","location":{"file":"xtask/src/coverage.rs"},
        "conditions":[{"source":"old"}],"alternatives":["Some (v)","None"]});
    let row = "| E | arm-value/0=tests::some, arm-value/1=tests::none |";
    assert!(binding(&d, row));
    assert!(!binding(&d, &row.replace("arm-value/1", "redirect/1")));
    assert!(!binding(&d, &row.replace("arm-value/1", "arm-value/0")));
    d["conditions"][0]["source"] = Value::from("different");
    assert!(!binding(&d, row));
}
