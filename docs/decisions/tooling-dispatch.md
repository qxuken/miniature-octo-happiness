# Command dispatch replay

These two E rows cover routing from a command variant to the expected
Rust expression. Delegate execution, actual argument values, native
platform availability and CLI parsing remain separate obligations.

[Replay](../../tools/decision-inventory/tests/plan/dispatch.rs) parses the
pinned Rust source with syn and checks the full prologue, tail match,
ordered patterns, variant declarations and target gates against a
[separate routing table](../../tools/decision-inventory/tests/plan/dispatch.tsv).
The test compiles the source patterns with inert unit payloads. Each
destination is the complete tokenized call or block, including flags and
argument order. For each platform projection the unmodified routes must
all agree. Replacing any one destination with a different one must fail
only that route. The generated program cannot invoke an actual worker.

| Dispatch | Linux | macOS | Windows |
|---|---:|---:|---:|
| Task | 54 | 53 | 25 |
| Qualification | 15 | 15 | Module excluded |

The Linux Task count includes one structural fallback. QuotaGuest returns
before the tail match. The early-return fixture exercises that choice
separately. The fallback does not count as a naturally executed arm.
Identical expressions may be shared by different host gates.
VerifyWindows is an offline Unix controller. WindowsConsumers checks
its host requirements after routing.

Run the following on a clean checkout after `cargo r1-review`.

```sh
cargo test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml --test plan -- --include-ignored
cargo test --offline --locked --release --manifest-path tools/decision-inventory/Cargo.toml --test plan -- --include-ignored
```

| Source | SHA-256 |
| --- | --- |
| `xtask/src/main.rs` | `94fda91735587cd23d86a2c09023f793b38153ba31dd801bdaa560afbff77a67` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | xtask::xtask | xtask/src/main.rs:405:5–405:10 | 13509..13514 | match | execute | task-routes |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:286:9–286:14 | 10125..10130 | match | run | qualification-routes |
