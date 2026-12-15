# CLI database limits and bounded service notices

The snapshot binary parses the leading database profile. With no flag
the slice stays intact. With the flag, the parser consumes exactly two
arguments. The all-fields test supplies nine distinct values and checks
the entire limits structure and the remaining command. Repeating each
field in turn exercises every duplicate bit. The existing profile test
checks an unknown name, a missing separator, an invalid integer, a depth
above 64 and defaults for omitted fields. The missing-argument case
requires the same invalid-input error. The admin binary has a separate
tooling record and receives no credit from the snapshot tests.

Both services compile the same notice sink. The channel test synchronizes
on delivery and worker completion. The existing stalled-sink test checks
a full queue independently. The table uses a healthy, empty queue for
the first two rows. The byte boundary uses a two-byte UTF-8 character.

| Message | Over 4,096 bytes | Send unavailable or failed | Count a drop |
| --- | --- | --- | --- |
| 4,096 bytes | false | false | no |
| 4,097 bytes | true | masked, queue has space | yes |
| short, worker finished | false | true | yes |
| short, queue full | false | true | yes |

The first two rows isolate size, the first and third isolate delivery.
The worker continues on a successful emit and exits when the sink
rejects the stop message. A send after shutdown increments the counter.
The producer owns the completion receiver exclusively during Drop.
No production code locks its mutex, so no safe production call can
poison it. Shutdown still bounds the wait for a stalled receiver.

The manifest binds 11 controls to 24 mutations under `r1-app-support-`.
The remaining rows record iteration, overlapping syntax and the mutex
invariant. These are source-level dispositions.

| Source | SHA-256 |
| --- | --- |
| `apps/support/db_limits.rs` | `67d552df555109a4fcafa85c389dab42f8719ba25de5170526c21bdff6b1cf25` |
| `apps/support/notices.rs` | `85027cfbec5baf293cb90dbd530c9bf040dcb3776bd450e23c5e914473320c31` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-replicate::weekend-replicate | apps/support/db_limits.rs:12:5–12:8 | 473..476 | for_iteration | parse | All nine slots iterate to completion and a duplicate interrupts the loop. |
| E | weekend-replicate::weekend-replicate | apps/support/notices.rs:51:17–51:20 | 1556..1559 | for_iteration | new | The worker emits two messages in order and stops on the second. |
| C | weekend-replicate::weekend-replicate | apps/support/notices.rs:67:9–67:11 | 2023..2025 | if | report | Same two conditions as the short-circuit drop control in this target. |
| I | weekend-replicate::weekend-replicate | apps/support/notices.rs:100:9–100:11 | 2940..2942 | if | drop | Exclusive access to the receiver without any prior production lock guard. |
| C | weekend-replicate::weekend-replicate | apps/support/notices.rs:100:12–100:15 | 2943..2946 | pattern_test | drop | Same get_mut result as the Drop guard. |
| E | write-coordinator::write-coordinator | apps/support/notices.rs:51:17–51:20 | 1556..1559 | for_iteration | new | The worker emits two messages in order and stops on the second. |
| C | write-coordinator::write-coordinator | apps/support/notices.rs:67:9–67:11 | 2023..2025 | if | report | Same two conditions as the short-circuit drop control in this target. |
| I | write-coordinator::write-coordinator | apps/support/notices.rs:100:9–100:11 | 2940..2942 | if | drop | Exclusive access to the receiver without any prior production lock guard. |
| C | write-coordinator::write-coordinator | apps/support/notices.rs:100:12–100:15 | 2943..2946 | pattern_test | drop | Same get_mut result as the Drop guard. |
