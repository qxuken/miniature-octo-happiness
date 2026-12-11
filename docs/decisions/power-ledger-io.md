# External acknowledgment ledger I/O

At `8fcecf5`, Linux arm64 strace identified ten writes and five syncs to the actual ledger while the controller ran one step to the acknowledgment boundary. Replaying EIO at each call independently checked the exact visible prefix, worker command delivery, controller exit and absence of CUT_READY. The verifier rejected every unterminated line. Failed syncs left complete text readable through the filesystem cache. These cases make no claim about persistence after loss of power.

Debug and release caught eight source substitutions that replaced each named error with a different diagnostic. The archive includes the frozen source, exact substitutions, driver and outputs. [Restored evidence checksum](power-ledger-io-8fcecf5.sha256)

| Source | SHA-256 |
| --- | --- |
| `tools/power_cut/main.rs` | `4b7bfbb72d83ed651443d599139ee0fbdf6e0906e7a81713d9a615b74063c81b` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:136:29– | 3987..3988 | try_propagation | record | First write or terminating newline fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:137:20– | 4009..4010 | try_propagation | record | Final fsync on the ledger descriptor fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:161:54– | 4717..4718 | try_propagation | drive | Header failure precedes READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:177:36– | 5307..5308 | try_propagation | drive | READY failure prevents SEND. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:180:54– | 5459..5460 | try_propagation | drive | SEND failure precedes worker command delivery. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:188:44– | 5821..5822 | try_propagation | drive | ACK failure follows worker command delivery and prevents CUT. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:193:65– | 6076..6077 | try_propagation | drive | CUT failure prevents CUT_READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:208:11– | 6597..6598 | try_propagation | drive | Controller propagates the recording failure after child cleanup. |

## Native worker publication errors

At `90bd6e7`, the Linux controller-side test traced fsyncs between the actual worker READY and each ACK. Independent EIO injections at all three database flushes of edit, retain, overwrite and release preserved every preceding receipt and suppressed the in-flight receipt. The verifier accepted the reopened file against the resulting ledger. The six error substitutions replaced Io or OutcomeUnknown in each of the three worker publication calls. [Restored evidence checksum](power-worker-sync-90bd6e7.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:121:24– | 3588..3589 | try_propagation | worker | Edit commit propagates first-flush Io and later OutcomeUnknown before ACK. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:124:47– | 3682..3683 | try_propagation | worker | Retain failure suppresses the receipt and recovery checks the exact bookmark set. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:126:45– | 3745..3746 | try_propagation | worker | Release failure suppresses the receipt and recovery checks whether bookmark one remains. |

## Trial initialization

The Linux test injects one EIO per process, first checking which file descriptor each flush targets. The reopen runs read-only on the same kernel. Flushes 1–3 leave an unreadable image. Flushes 4–6 reopen revision 0 with no collection, 7–9 reopen revision 1 with an empty collection, and 10–11 reopen revision 2 with the seed as its only row. The first reopen in each revision group has no witness. Every readable revision has zero bookmarks. Debug and release detected all six substitutions of the two error codes at these three calls. [Evidence checksum](power-init-sync-c6f69f7.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:51:65– | 1535..1536 | try_propagation | init | File creation and initial publication propagate Io or OutcomeUnknown across flushes 1–5. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:52:35– | 1572..1573 | try_propagation | init | Collection creation propagates the exact error at flushes 6–8. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:54:16– | 1636..1637 | try_propagation | init | Seed commit propagates the exact error at flushes 9–11. |

## Worker closes its request pipe

At 3f67e6b, a worker consumed request 1, closed its request pipe, then returned ACK 1. This orders the close before request 2. The controller returned the native broken-pipe error, preserved SEND 2 after ACK 1, and emitted no cut marker. Ignoring the failed write changed the diagnostic to worker disconnect and failed the test in both profiles on macOS and Linux arm64. The subsequent flush operates on a concrete std::process::ChildStdin. In the pinned Rust 1.100.0 standard library it forwards to the implementation for a shared reference, which returns Ok(()) unconditionally on every target. Recheck this invariant on a toolchain or output-type change. The archive includes the standard library source and rustc revision. [Restored evidence checksum](power-request-pipe-3f67e6b.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:181:44– | 5505..5506 | try_propagation | drive | Broken request pipe after receipt 1 propagates before the controller tries to read receipt 2. |
| I | weekend-db::power-cut | tools/power_cut/main.rs:182:27– | 5534..5535 | try_propagation | drive | Rust 1.100.0 ChildStdin flush always succeeds. Real delivery errors occur on the preceding write. |

## Worker cleanup after a protocol error

At 885310e, a worker emitted an invalid UTF-8 byte after a valid reply to an ACK cut or a before-2 cut. The controller emitted CUT_READY, reported InvalidData and preserved the exact terminal ledger. Only the ACK cut included a receipt. Treating the read error as EOF made an invalid run succeed.

On Linux the worker also supplied its PID separately from the protocol. A valid complete reply led to one successful wait on that PID. An invalid reply left the worker alive, and the controller killed it before reaping it with SIGKILL status. A separate run injected ECHILD during the wait following a valid reply. The controller propagated the wait error and preserved the receipt. Debug and release detected skipping cleanup, unconditional cleanup, and changing the wait error. [Restored evidence checksum](power-controller-exit-885310e.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:197:46– | 6339..6340 | try_propagation | drive | Invalid bytes after the marker propagate InvalidData, while clean EOF permits the completed cut. |
| C | weekend-db::power-cut | tools/power_cut/main.rs:204:5– | 6498..6500 | if | drive | An invalid reply triggers one kill before wait. A valid reply reaches wait without signalling the worker. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:207:30– | 6584..6585 | try_propagation | drive | Successful wait and injected ECHILD target the worker PID after a valid receipt. |

Two worker decisions have infeasible alternatives. A successful read of the trial seed established collection membership in this immutable snapshot and validated the store ID. Snapshot::count repeats both lookups on the same handle and then reads the collection length without I/O or allocation. Missing collections therefore fail before count. The worker's unbounded sequence iterator also has no normal exhausted state. Rust 1.100.0 RangeFrom::next advances the integer and returns Some on every normal return. The worker breaks on input EOF. The external controller limits a trial to 4,096 requests. Revisit these conclusions if snapshot lookup, the loop range or the toolchain changes.

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::power-cut | tools/power_cut/main.rs:95:53– | 2733..2734 | try_propagation | worker | After the successful seed lookup the repeated store and collection checks cannot fail on the same immutable snapshot. |
| I | weekend-db::power-cut | tools/power_cut/main.rs:107:5– | 3053..3056 | for_iteration | worker | The pinned RangeFrom iterator returns Some on normal advancement. A complete input stream exits via the EOF break. |
