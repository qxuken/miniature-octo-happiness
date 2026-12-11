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
