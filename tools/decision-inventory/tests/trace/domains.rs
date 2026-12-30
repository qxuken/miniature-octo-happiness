//! Review constrained source outcomes independently of the complete abstract
//! model. No generated rows are added to an observation or replay receipt.
use super::{Model, Tree, observations};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

const LEDGER: &str = "docs/decisions/tooling-invariants.md";
type Rows = BTreeSet<u32>;

// Pin the mapping independently of the ledger. A rule for one expression
// cannot authorize another expression in the same owner.
fn rule(d: &Value) -> Option<&'static str> {
    let p = &d["location"];
    Some(
        match (
            p["file"].as_str()?,
            p["start_byte"].as_u64()?,
            p["end_byte"].as_u64()?,
        ) {
            ("fuzz/src/crash.rs", 2058, 2063) => "crash-mode",
            ("fuzz/src/crash.rs", 9207, 9210) => "chunk-width",
            ("fuzz/src/image.rs", 3523, 3528) => "image-mode",
            ("fuzz/src/snapshot.rs", 8939, 8944) => "snapshot-mode",
            ("fuzz/src/values.rs", 2418, 2423) => "value-mode",
            ("tools/quota/fixture.rs", 9477, 9482) => "quota-mode",
            ("examples/support/users.rs", 1525, 1530) => "schema-version",
            ("examples/support/users.rs", 15455, 15458) => "age-unit",
            ("tools/decision-inventory/src/review.rs", 22429, 22513) => "file-2",
            ("tools/decision-inventory/src/review.rs", 22429, 22561) => "file-3",
            ("tools/decision-inventory/src/review.rs", 22429, 22607) => "file-4",
            ("tools/decision-inventory/src/review.rs", 22429, 22736) => "file-5",
            ("tools/decision-inventory/src/review.rs", 22429, 23068) => "file-6",
            ("tools/decision-inventory/src/review.rs", 27769, 27772) => "unique-history",
            ("tools/resource-envelope/src/resilience.rs", 16200, 16205) => "second-fault",
            ("tools/resource-envelope/src/space.rs", 9097, 9102) => "space-mode",
            ("xtask/src/clean.rs", 2529, 2564) => "non-nested",
            ("xtask/src/macos_volume.rs", 755, 758) => "detach-exit",
            ("xtask/src/maintenance_space.rs", 49488, 49493) => "maintenance-profile",
            ("xtask/src/notices.rs", 1106, 1108) => "parent-component",
            ("xtask/src/notices.rs", 1165, 1167) => "current-component",
            ("xtask/src/quota_oracle.rs", 9039, 9042) => "live-barrier",
            ("xtask/src/r1_plan/qualify/dispatch/unix.rs", 5569, 5574) => "unix-worker",
            ("xtask/src/r1_plan/qualify/dispatch/unix/stage.rs", 4406, 4411) => "stage-worker",
            ("xtask/src/replica_progress.rs", 21688, 21690) => "exit-if",
            ("xtask/src/replica_progress.rs", 21691, 21820) => "exit-or",
            ("xtask/src/replica_progress.rs", 8711, 9215) => "file-present",
            ("xtask/src/support.rs", 12765, 12813) => "skipped-directory",
            ("xtask/src/trace_model.rs", 3694, 3699) => "valid-op",
            ("xtask/src/windows_trace.rs", 30254, 30259) => "fault-campaign",
            _ => return None,
        },
    )
}

fn constrained(d: &Value, admissible: impl Fn(usize) -> bool) -> Rows {
    let width = d["conditions"].as_array().unwrap().len();
    let mut tokens = d["boolean_postfix"].as_str().unwrap().bytes();
    let mut remaining = width;
    let tree = Tree::parse(&mut tokens, &mut remaining);
    assert_eq!((tokens.next(), remaining), (None, 0));
    (0..1 << width)
        .filter(|&bits| admissible(bits))
        .map(|bits| {
            let mut row = 0;
            let value = tree.eval(bits, &mut row);
            row | u32::from(value)
        })
        .collect()
}

fn domain(tag: &str, d: &Value) -> Rows {
    let arms = |n| (0..n).collect::<Rows>();
    match tag {
        "crash-mode" => (0..=u8::MAX).map(|n| u32::from((n % 5).min(3))).collect(),
        "chunk-width" => (0..=u8::MAX)
            .map(|flags| {
                let prefix = 4 * ((flags >> 2) & 3);
                u32::from(prefix % 4 == 0)
            })
            .collect(),
        "value-mode" => (0..=u8::MAX)
            .flat_map(|byte| {
                let op = u32::from(byte & 7);
                [op, if op >= 4 { op + 4 } else { op }]
            })
            .collect(),
        "image-mode" => (0..=9u32)
            .map(|mode| if mode > 1 { mode - 1 } else { mode })
            .collect(),
        "snapshot-mode" => (0..8)
            .map(|bits| match (bits & 4 != 0, bits & 2 != 0, bits & 1 != 0) {
                (false, false, true) => 0,
                (false, false, false) => 1,
                (false, true, true) | (true, true, _) => 2,
                (false, true, false) => 3,
                (true, false, true) => 4,
                (true, false, false) => 5,
            })
            .collect(),
        "age-unit" | "current-component" | "live-barrier" => Rows::from([1]),
        "parent-component" | "fault-campaign" => Rows::from([0]),
        "schema-version" | "stage-worker" => arms(3),
        "second-fault" | "valid-op" => arms(9),
        "quota-mode" => arms(4),
        "space-mode" => arms(5),
        "unix-worker" => arms(2),
        "unique-history" => Rows::from([1, 3, 4]),
        "detach-exit" => Rows::from([1, 2]),
        "maintenance-profile" => Rows::from([0, 2]),
        "file-present" => constrained(d, |bits| (bits ^ (bits >> 5)) & 1 == 0),
        "exit-if" | "exit-or" => constrained(d, |bits| (bits ^ (bits >> 2)) & 1 == 1),
        "non-nested" => constrained(d, |bits| bits != 3),
        "skipped-directory" => constrained(d, |bits| bits & 2 == 0),
        "file-2" | "file-3" | "file-4" | "file-5" | "file-6" => {
            constrained(d, |bits| bits & 2 != 0)
        }
        _ => panic!("unknown invariant {tag}"),
    }
}

fn exact(expected: &Rows, actual: &Rows) -> bool {
    !expected.is_empty() && expected == actual
}

fn controls(model: &Model, expected: &Rows) -> usize {
    assert!(!model.missing(expected).is_empty(), "unnecessary invariant");
    assert!(exact(expected, expected));
    for row in &model.possible {
        let mut changed = expected.clone();
        if !changed.remove(row) {
            changed.insert(*row);
        }
        assert!(!exact(expected, &changed), "accepted changed domain {row}");
    }
    model.possible.len()
}

pub(super) fn audit(inv: &Value, review: &Value, runs: &[Value; 2]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join(LEDGER)).unwrap();
    assert_eq!(
        review["reference_files"][LEDGER],
        format!("{:x}", Sha256::digest(text.as_bytes()))
    );
    let mut pins = BTreeSet::from(["xtask/src/r1_plan/qualify/dispatch/capture.rs"]);
    let mut tags = BTreeSet::new();
    let mut checked = 0;
    let mut negative = 0;
    for (d, r) in inv["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(review["records"].as_array().unwrap())
    {
        let entries = r["historical_rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| h["reference"] == LEDGER)
            .collect::<Vec<_>>();
        let Some(tag) = rule(d) else {
            assert!(entries.is_empty(), "unexpected invariant {}", d["id"]);
            continue;
        };
        assert_eq!(r["id"], d["id"]);
        assert_eq!(r["tooling_tier"], "A");
        assert_eq!(r["disposition"], "historical_scoped_disposition");
        assert!(tags.insert(tag), "duplicate rule {tag}");
        assert_eq!(entries.len(), 1, "missing invariant {tag}");
        let entry = entries[0];
        assert_eq!(entry["status"], "I");
        let row = entry["row"].as_str().unwrap();
        assert!(row.ends_with(&format!(" | {tag} |")));
        assert_eq!(
            text.lines()
                .nth(entry["ledger_line"].as_u64().unwrap() as usize - 1),
            Some(row)
        );
        pins.insert(d["location"]["file"].as_str().unwrap());
        let expected = domain(tag, d);
        let model = Model::new(d);
        negative += controls(&model, &expected);
        let applicable = match tag {
            "live-barrier" => cfg!(target_os = "linux"),
            "detach-exit" | "maintenance-profile" => cfg!(target_os = "macos"),
            _ => true,
        };
        for run in runs {
            let actual = observations(run, d["id"].as_str().unwrap());
            if applicable {
                assert!(
                    exact(&expected, &actual),
                    "{tag} {} expected {expected:?} observed {actual:?}",
                    run["profile"]
                );
            } else {
                assert!(
                    actual.is_empty(),
                    "review newly available host evidence for {tag}"
                );
            }
        }
        checked += usize::from(applicable);
    }
    assert_eq!(tags.len(), 30);
    assert_eq!(
        text.lines().filter(|s| s.starts_with("| I | ")).count(),
        tags.len()
    );
    for file in pins {
        let digest = format!("{:x}", Sha256::digest(fs::read(root.join(file)).unwrap()));
        assert_eq!(inv["files"][file], digest);
        assert!(
            text.contains(&format!("| `{file}` | `{digest}` |")),
            "stale domain source {file}"
        );
    }
    println!(
        "Checked {checked} constrained domains in both profiles, {} source invariants and {negative} altered domains",
        tags.len()
    );
}

#[test]
fn distinct_constraints_reject_missing_extra_and_swapped_rows() {
    let d = serde_json::json!({"conditions":[{},{},{},{}],"boolean_postfix":"xx&xx&|"});
    let allowed = domain("exit-if", &d);
    assert_eq!(allowed, Rows::from([21, 44, 194, 323]));
    let model = Model::new(&d);
    assert_eq!(model.missing(&allowed), ["atom-2"]);
    assert_eq!(controls(&model, &allowed), 7);
    assert!(!exact(&allowed, &Rows::from([21, 34, 194, 323])));
    assert!(!exact(&Rows::new(), &Rows::new()));
    assert!(!exact(
        &allowed,
        &constrained(&d, |bits| bits & 1 == (bits >> 2) & 1)
    ));
}

#[test]
fn missing_path_components_are_always_normal() {
    for path in [
        "..", ".", "a/.", "a/..", "./a/b", "a/../b", "a//b", ".hidden", "..hidden",
    ] {
        for ancestor in Path::new(path).ancestors() {
            if let Some(name) = ancestor.file_name() {
                assert!(name != "." && name != "..");
                assert_eq!(
                    ancestor.components().next_back(),
                    Some(std::path::Component::Normal(name))
                );
            }
        }
    }
}
