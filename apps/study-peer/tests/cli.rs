#[path = "../../../tests/support/coverage_child.rs"]
mod coverage_child;
use coverage_child::Capture;
use std::process::Command;
#[test]
fn cli_dispatch_rejects_invalid_shapes_and_accepts_help() {
    let bin = env!("CARGO_BIN_EXE_study-peer");
    for args in [vec!["--help"], vec!["-h"]] {
        let output = Command::new(bin).args(args).captured().unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        assert!(output.stdout.starts_with(b"study-peer keygen "));
    }
    for args in [
        vec![],
        vec!["unknown"],
        vec!["wrong", "unused"],
        vec!["wrong", "p", "a", "11111111111111111111111111111111"],
        vec!["wrong", "p", "a", "id", "l", "r", "c", "pin"],
        vec!["run", "p", "a", "id", "l", "r", "c", "pin", "--bad"],
        vec!["init", "p", "c", "11111111111111111111111111111111"],
    ] {
        assert!(
            !Command::new(bin)
                .args(args)
                .captured()
                .unwrap()
                .status
                .success()
        );
    }
}
