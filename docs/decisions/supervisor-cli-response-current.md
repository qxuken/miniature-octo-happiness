# Supervisor CLI response delivery

Running `xtask supervise` with stdout redirected to a read-only file
previously returned exit zero and no JSON response. The owned child had
finished, its output was captured, and the separate file report correctly
reported a zero exit and verified cleanup. Calling Rust's stdout flush
still reproduced the false success because the standard stdout adapter
handles `EBADF` as success.

The supervisor and process-table commands write through a duplicate of
the inherited stdout descriptor, then flush the local buffer before
returning. A write failure remains a command error. The verified child
cleanup and saved terminal report retain their original outcome. The
integration test checks both commands and the unchanged recipient file.
The controls restore the standard stdout writer or drop the explicit
flush to check the two independent parts of response delivery.

The carried records below precede the changed CLI functions and their
source spans are identical to the previous proof.
[Supervisor output qualification](supervisor-output-flow-current.md)

| Source | SHA-256 |
| --- | --- |
| `xtask/src/supervise.rs` | `38dfdc2d4277992317fb1f675abc0ad57bb18059fa7ba6a8e7b26a4215bdf175` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| C | xtask::xtask | xtask/src/supervise.rs:234:12– | 6653..6656 | pattern_test | run_controlled | The same Some or None input drives the initial-report guard. |
| C | xtask::xtask | xtask/src/supervise.rs:255:12– | 7515..7518 | pattern_test | run_controlled | The same Some or None input drives the terminal-report guard. |
| C | xtask::xtask | xtask/src/supervise.rs:248:12– | 7250..7253 | pattern_test | run_controlled | The same Ok or Err input drives the recorded launch error. |
| E | xtask::xtask | xtask/src/supervise.rs:219:9– | 6078..6081 | for_iteration | run_controlled | Preflight inspects both outputs and the optional report. A rejected third path prevents both log acquisitions and preserves the existing report. |

## Qualification

Frozen `4a3ea5d79e45b819ff1a0cf1061b7106d6e388a4` used Rust 1.100.0. macOS passed 20
supervisor unit tests and six integration tests in each profile. Docker
Linux arm64/ext4 passed 23 unit tests and the same six integrations.
Both hosts detected the two response mutations in debug and release.
Strict Clippy passed on macOS, Linux and Windows MSVC x64.

Fresh extraction verified both false-success reproductions, the corrected
regression, 11 supervised commands and 1,059 source hashes per campaign.
The reconciliation leaves 7,343 tooling gaps.
[Frozen source and evidence checksums](supervisor-cli-response-4a3ea5d.sha256)
