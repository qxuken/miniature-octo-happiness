//! The packaging model's pointer guards are never ordinary two-way
//! switches. Only reject a valid request or skip an otherwise valid
//! copy/drop, and only in a fixture with independent ownership checks.
use super::{Edits, Value, span};
use sha2::{Digest, Sha256};

const SOURCE: &str = include_str!("../../../../probe/rust/src/lib.rs");

pub(super) fn fixture(d: &Value) -> Option<&'static str> {
    if d["target"] != "weekend-probe::weekend_probe"
        || d["location"]["file"] != "probe/rust/src/lib.rs"
    {
        return None;
    }
    // Review the branch bodies as well as their operands when the probe
    // changes. A successful guard must still lead to the same early exit.
    assert_eq!(
        format!("{:x}", Sha256::digest(SOURCE)),
        "222e5f2f579448b9776748c7cee9d2efdacc63ae6b1b03208f68aa50dcb984c6",
        "review probe guard directions before changing the packaging model"
    );
    let inputs = d["conditions"]
        .as_array()?
        .iter()
        .map(|c| c["source"].as_str())
        .collect::<Option<Vec<_>>>()?;
    match (d["owner"].as_str()?, d["kind"].as_str()?, inputs.as_slice()) {
        ("input", "if", ["len > MAX_BYTES" | "len == 0" | "bytes.is_null()"])
        | ("output", "if", ["out.is_null()"])
        | ("wrap", "let_else", ["owner.handles.get().checked_add(1)"]) => {
            Some("tests_local::valid_slots_and_saturated_handle_count")
        }
        ("wp_close", "let_else", ["db.as_ref()"])
        | ("wp_close", "if", ["db_ref.owner.handles.get() != 0"])
        | ("wp_release", "if", ["!value.is_null()"]) => {
            Some("tests_local::last_release_and_close_each_retire_one_owner")
        }
        (
            "wp_make",
            "if" | "short_circuit_or",
            ["!matches!(kind, 1..=3)", "bytes.is_null()", "len != 0"],
        )
        | ("wp_make", "short_circuit_and", ["bytes.is_null()", "len != 0"])
        | (
            "wp_map_set",
            "if" | "short_circuit_or",
            [
                "!Rc::ptr_eq(&map.owner, &value.owner)",
                "key.is_null()",
                "len != 0",
            ],
        )
        | ("wp_map_set", "short_circuit_and", ["key.is_null()", "len != 0"])
        | ("wp_map_get", "if" | "short_circuit_and", ["key.is_null()", "len != 0"]) => {
            Some("tests_local::live_and_empty_inputs_round_trip_in_the_same_map")
        }
        (
            "wp_read_bytes",
            "if",
            ["required.is_null()" | "capacity < bytes.len()" | "!bytes.is_empty()"],
        )
        | ("wp_read_bytes", "if" | "short_circuit_and", ["buffer.is_null()", "capacity != 0"]) => {
            Some("tests_local::exact_read_and_size_query_keep_their_distinct_results")
        }
        _ => None,
    }
}

pub(super) fn edit(site: usize, d: &Value, edits: &mut Edits) -> (&'static str, usize) {
    assert!(fixture(d).is_some());
    assert_ne!(d["kind"], "let_else"); // original successful-binding gate
    let inputs = d["conditions"].as_array().unwrap();
    // Group a nested operand so the surrounding && / || keeps its precedence.
    let (left, right) = if inputs.len() == 1 {
        ("", "")
    } else {
        ("(", ")")
    };
    for (slot, input) in inputs.iter().enumerate() {
        let range = span(input);
        assert_eq!(input["source"], &SOURCE[range.clone()]);
        // A single selector can invert a false rejection operand to
        // true. Null, size and ownership failures can never be bypassed.
        // The two positive predicates can only suppress their effects.
        let op = match input["source"].as_str().unwrap() {
            "!value.is_null()" | "!bytes.is_empty()" => "&& !",
            _ => "|| ",
        };
        edits.surround(
            range,
            left.into(),
            &format!(" {op}crate::__changes::selected({site},{slot}){right}"),
        );
    }
    ("invert", inputs.len())
}

#[test]
fn probe_guards_never_enable_a_copy_or_free_or_bypass_an_error() {
    use serde_json::json;
    let site = |owner: &str, source: &str| {
        let start = SOURCE.find(source).unwrap();
        json!({
            "target":"weekend-probe::weekend_probe", "location":{"file":"probe/rust/src/lib.rs"},
            "owner":owner, "kind":"if",
            "conditions":[{"source":source,"start_byte":start,"end_byte":start+source.len()}]
        })
    };
    for (owner, source, op) in [
        ("input", "len > MAX_BYTES", "|| "),
        ("output", "out.is_null()", "|| "),
        ("wp_read_bytes", "required.is_null()", "|| "),
        ("wp_read_bytes", "capacity < bytes.len()", "|| "),
        ("wp_read_bytes", "!bytes.is_empty()", "&& !"),
        ("wp_release", "!value.is_null()", "&& !"),
    ] {
        let d = site(owner, source);
        let mut edits = Edits::default();
        assert_eq!(edit(7, &d, &mut edits), ("invert", 1));
        let expected = format!("{source} {op}crate::__changes::selected(7,0)");
        assert_eq!(edits.emit(SOURCE), SOURCE.replacen(source, &expected, 1));
        for key in ["target", "owner", "kind", "location", "conditions"] {
            let mut other = d.clone();
            other[key] = json!("different");
            assert_eq!(fixture(&other), None);
        }
    }
    assert!(fixture(&site("wp_release", "value.is_null()")).is_none());
    assert!(fixture(&site("wp_close", "!bytes.is_empty()")).is_none());
}

#[test]
fn both_buffer_operands_can_only_reject_a_request() {
    use serde_json::json;
    let expression = "buffer.is_null() && capacity != 0";
    let conditions = expression
        .split(" && ")
        .map(|source| {
            let start = SOURCE.find(source).unwrap();
            json!({"source":source, "start_byte":start, "end_byte":start+source.len()})
        })
        .collect::<Vec<_>>();
    let mut d = json!({
        "target":"weekend-probe::weekend_probe", "location":{"file":"probe/rust/src/lib.rs"},
        "owner":"wp_read_bytes", "kind":"short_circuit_and", "conditions":conditions,
    });
    let mut edits = Edits::default();
    assert_eq!(edit(4, &d, &mut edits), ("invert", 2));
    let expected = "(buffer.is_null() || crate::__changes::selected(4,0)) && (capacity != 0 || crate::__changes::selected(4,1))";
    assert_eq!(edits.emit(SOURCE), SOURCE.replace(expression, expected));
    d["conditions"].as_array_mut().unwrap().reverse();
    assert_eq!(fixture(&d), None);
}
