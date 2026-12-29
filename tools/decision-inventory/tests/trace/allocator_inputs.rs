//! Private, single-block delegate for the packaging workload allocator.
//! Both controls require an explicitly owned arena. No real Global result
//! can be rejected, retried or consumed by the mutation machinery.
use super::{Edits, Value, span};
use sha2::{Digest, Sha256};

const SOURCE: &str = include_str!("../../../../tests/support/allocator.rs");
const FIELD: &str = "last_request_size: AtomicUsize,";
const WITH_RIG: &str = "last_request_size: N, rig: Rig,";

pub(super) fn adapt(src: &str) -> String {
    assert_eq!(
        format!("{:x}", Sha256::digest(src)),
        "2d6f5f1cb4082252ee807d1303e35044b4dd9162df404bee73f01e49b18e0400",
        "review allocator ownership and call sites before adapting"
    );
    assert_eq!(src.matches(FIELD).count(), 1);
    assert_eq!(src.matches("Global.").count(), 3);
    let out = src.replace(FIELD, WITH_RIG).replace("Global.", "self.d_");
    assert_eq!(out.len(), src.len());
    out
}

pub(super) fn fixture(d: &Value) -> Option<&'static str> {
    if d["target"] != "weekend-resource-envelope::weekend-compound-resource"
        || d["location"]["file"] != "tests/support/allocator.rs"
        || d["kind"] != "try_propagation"
    {
        return None;
    }
    match (d["owner"].as_str()?, d["conditions"][0]["source"].as_str()?) {
        ("allocate", "self.check(layout)" | "Global.allocate(layout)") => {
            Some("allocator::tests_local::allocation_checks_both_refusals_before_publication")
        }
        ("grow", "self.check(new)" | "Global.grow(ptr, old, new)") => {
            Some("allocator::tests_local::growth_checks_both_refusals_and_retains_the_block")
        }
        _ => None,
    }
}

pub(super) fn edit(site: usize, d: &Value, edits: &mut Edits) -> Option<(&'static str, usize)> {
    fixture(d)?;
    let input = &d["conditions"][0];
    let range = span(input);
    assert_eq!(input["source"], &SOURCE[range.clone()]);
    // Unit and block failures both require an actual second attempt.
    // A refused grow leaves its original block live. A successful grow
    // in the arena is in place and never takes ownership of that storage.
    edits.surround(
        range,
        "self.d_trial(|| ".into(),
        &format!(", |slot| crate::__changes::selected({site},slot))"),
    );
    Some(("reject", 2))
}

#[test]
fn allocator_edits_bind_the_original_offsets_and_only_the_owned_trials() {
    use serde_json::json;
    let copy = adapt(SOURCE);
    assert_eq!(
        copy.replace(WITH_RIG, FIELD).replace("self.d_", "Global."),
        SOURCE
    );
    let changed = SOURCE.replace("Global.grow", "other.grow");
    assert!(std::panic::catch_unwind(|| adapt(&changed)).is_err());
    for (owner, operand) in [
        ("allocate", "self.check(layout)"),
        ("allocate", "Global.allocate(layout)"),
        ("grow", "self.check(new)"),
        ("grow", "Global.grow(ptr, old, new)"),
    ] {
        let start = SOURCE.find(operand).unwrap();
        let mut d = json!({
            "target":"weekend-resource-envelope::weekend-compound-resource",
            "location":{"file":"tests/support/allocator.rs"},
            "owner":owner, "kind":"try_propagation",
            "conditions":[{"source":operand, "start_byte":start,"end_byte":start+operand.len()}]
        });
        let mut edits = Edits::default();
        assert_eq!(edit(1, &d, &mut edits), Some(("reject", 2)));
        let new = edits.emit(&copy);
        let original = operand.replace("Global.", "self.d_");
        assert_eq!(
            new,
            copy.replace(
                &original,
                &format!("self.d_trial(|| {original}, |slot| crate::__changes::selected(1,slot))")
            )
        );
        d["owner"] = json!("deallocate");
        assert_eq!(fixture(&d), None);
    }
}
