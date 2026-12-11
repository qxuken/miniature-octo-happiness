# External acknowledgment ledger I/O

At `8fcecf5`, Linux arm64 strace identified ten writes and five syncs to the actual ledger while the controller ran one step to the acknowledgment boundary. Replaying EIO at each call independently checked the exact visible prefix, worker command delivery, controller exit and absence of CUT_READY. The verifier rejected every unterminated line. Failed syncs left complete text readable through the filesystem cache. These cases make no claim about persistence after loss of power.

Debug and release caught eight source substitutions that replaced each named error with a different diagnostic. The archive includes the frozen source, exact substitutions, driver and outputs. [Restored evidence checksum](power-ledger-io-8fcecf5.sha256)

| Source | SHA-256 |
| --- | --- |
| `tools/power_cut/main.rs` | `422afd70cd53abafdeb76f552e9edc3d8260c325ac1b419df95e5e8ebac0e6f5` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::power-cut | tools/power_cut/main.rs:113:29– | 3394..3395 | try_propagation | record | First write or terminating newline fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:114:20– | 3416..3417 | try_propagation | record | Final fsync on the ledger descriptor fails with EIO. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:132:54– | 4089..4090 | try_propagation | drive | Header failure precedes READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:148:36– | 4679..4680 | try_propagation | drive | READY failure prevents SEND. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:151:54– | 4831..4832 | try_propagation | drive | SEND failure precedes worker command delivery. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:159:44– | 5193..5194 | try_propagation | drive | ACK failure follows worker command delivery and prevents CUT. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:164:65– | 5448..5449 | try_propagation | drive | CUT failure prevents CUT_READY. |
| E | weekend-db::power-cut | tools/power_cut/main.rs:180:11– | 5995..5996 | try_propagation | drive | Controller propagates the recording failure after child cleanup. |
