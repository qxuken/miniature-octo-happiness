//! In the disposable FFI model, observe calls without changing signatures,
//! pointer construction, return codes or the positions of decision sites.
use sha2::{Digest, Sha256};

pub(super) fn adapt(src: &str) -> String {
    assert_eq!(
        format!("{:x}", Sha256::digest(src)),
        "f905795854b2abf39ed250b5931a879bd4b6afbdada9498188a4cd96fad648f9",
        "review ownership and call arguments before changing the FFI model"
    );
    let start = src.find("pub fn ffi_ops(").unwrap();
    let (decls, calls) = src.split_at(start);
    assert!(!src.contains("spy_"));
    for (name, count) in [
        ("open", 1),
        ("value_make", 2),
        ("value_clone", 1),
        ("value_bytes", 3),
        ("map_set", 1),
        ("map_get", 1),
        ("value_release", 6),
        ("close", 2),
    ] {
        let needle = format!("wdb_{name}(");
        assert_eq!(decls.matches(&needle).count(), 1, "{name}");
        assert_eq!(calls.matches(&needle).count(), count, "{name}");
    }
    assert_eq!(calls.matches("wdb_").count(), 17);
    format!("{decls}{}", calls.replace("wdb_", "spy_"))
}

#[test]
fn ffi_observation_preserves_declarations_and_rejects_call_drift() {
    let src = include_str!("../../../../fuzz/src/foreign.rs");
    let output = adapt(src);
    assert_eq!(output.matches("spy_").count(), 17);
    assert_eq!(output.replace("spy_", "wdb_"), src);
    let stale = src.replace("wdb_close(owners", "other_close(owners");
    assert!(std::panic::catch_unwind(|| adapt(&stale)).is_err());
    let changed_slot = src.replace(
        "wdb_value_release(values[destination])",
        "wdb_value_release(values[index])",
    );
    assert!(std::panic::catch_unwind(|| adapt(&changed_slot)).is_err());
    assert!(std::panic::catch_unwind(|| adapt(&format!("{src}wdb_again()"))).is_err());
}
