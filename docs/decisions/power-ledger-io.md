# External acknowledgment ledger I/O

At `8fcecf5`, Linux arm64 strace identified ten writes and five syncs to the actual ledger while the controller ran one step to the acknowledgment boundary. Replaying EIO at each call independently checked the exact visible prefix, worker command delivery, controller exit and absence of CUT_READY. The verifier rejected every unterminated line. Failed syncs left complete text readable through the filesystem cache. These cases make no claim about persistence after loss of power.

Debug and release caught eight source substitutions that replaced each named error with a different diagnostic. The archive includes the frozen source, exact substitutions, driver and outputs. [Restored evidence checksum](power-ledger-io-8fcecf5.sha256)

| Source | SHA-256 |
| --- | --- |
| `tools/power_cut/main.rs` | `930446decc5f81d951dbf810e9dadf987d4828e71c200f6cfeb80496519815d3` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:113:29– | 3394..3395 | try_propagation | record | First write or terminating newline fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:114:20– | 3416..3417 | try_propagation | record | Final fsync on the ledger descriptor fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:138:54– | 4124..4125 | try_propagation | drive | Header failure precedes READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:154:36– | 4714..4715 | try_propagation | drive | READY failure prevents SEND. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:157:54– | 4866..4867 | try_propagation | drive | SEND failure precedes worker command delivery. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:165:44– | 5228..5229 | try_propagation | drive | ACK failure follows worker command delivery and prevents CUT. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:170:65– | 5483..5484 | try_propagation | drive | CUT failure prevents CUT_READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:186:11– | 6030..6031 | try_propagation | drive | Controller propagates the recording failure after child cleanup. |

## Native worker publication errors

At `90bd6e7`, the Linux controller-side test traced fsyncs between the actual worker READY and each ACK. Independent EIO injections at all three database flushes of edit, retain, overwrite and release preserved every preceding receipt and suppressed the in-flight receipt. The verifier accepted the reopened file against the resulting ledger. The six error substitutions replaced Io or OutcomeUnknown in each of the three worker publication calls. [Restored evidence checksum](power-worker-sync-90bd6e7.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:97:24– | 2977..2978 | try_propagation | worker | Edit commit propagates first-flush Io and later OutcomeUnknown before ACK. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:100:47– | 3071..3072 | try_propagation | worker | Retain failure suppresses the receipt and recovery checks the exact bookmark set. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:102:45– | 3134..3135 | try_propagation | worker | Release failure suppresses the receipt and recovery checks whether bookmark one remains. |

## Trial initialization

The Linux test injects one EIO per process, first checking which file descriptor each flush targets. The reopen runs read-only on the same kernel. Flushes 1–3 leave an unreadable image. Flushes 4–6 reopen revision 0 with no collection, 7–9 reopen revision 1 with an empty collection, and 10–11 reopen revision 2 with the seed as its only row. The first reopen in each revision group has no witness. Every readable revision has zero bookmarks. Debug and release detected all six substitutions of the two error codes at these three calls. [Evidence checksum](power-init-sync-c6f69f7.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:41:65– | 1244..1245 | try_propagation | init | File creation and initial publication propagate Io or OutcomeUnknown across flushes 1–5. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:42:35– | 1281..1282 | try_propagation | init | Collection creation propagates the exact error at flushes 6–8. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:45:16– | 1375..1376 | try_propagation | init | Seed commit propagates the exact error at flushes 9–11. |

## Worker closes its request pipe

At 3f67e6b, a worker consumed request 1, closed its request pipe, then returned ACK 1. This orders the close before request 2. The controller returned the native broken-pipe error, preserved SEND 2 after ACK 1, and emitted no cut marker. Ignoring the failed write changed the diagnostic to worker disconnect and failed the test in both profiles on macOS and Linux arm64. The subsequent flush operates on a concrete std::process::ChildStdin. In the pinned Rust 1.100.0 standard library it forwards to the implementation for a shared reference, which returns Ok(()) unconditionally on every target. Recheck this invariant on a toolchain or output-type change. The archive includes the standard library source and rustc revision. [Restored evidence checksum](power-request-pipe-3f67e6b.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:158:44– | 4912..4913 | try_propagation | drive | Broken request pipe after receipt 1 propagates before the controller tries to read receipt 2. |
| I | weekend-db::power-cut | tools/power_cut/main.rs:159:27– | 4941..4942 | try_propagation | drive | Rust 1.100.0 ChildStdin flush always succeeds. Real delivery errors occur on the preceding write. |
