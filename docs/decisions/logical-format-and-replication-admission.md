# Logical export representations and snapshot CLI admission

The format test creates two revisions containing a nested inline value and different 512 KiB byte values. It retains the older root and exports the canonical stream. For each restore target (v2, packed v3 and extended v4), it verifies the installed format, revisions, both byte sequences and nested values after reopen. Both eager and streaming re-export must reproduce the canonical bytes. The extended streaming reader has a 256 KiB engine budget, small enough to distinguish visiting a BLOB in chunks from materializing its value. The preflight controls exercise both physical encoders through allocation refusals.

Three snapshot CLI error propagations have stricter caller preconditions than the reusable functions they call. A 32-digit ASCII hex string always fits in a u128. The argument parser and native follower accept the same inclusive byte range, including the default. In poll the database has just opened from a file and remains local to the command. Its writer is present and healthy, recovery has checked for a nonzero file identity, and argument admission has checked for a nonzero stream ID. No intervening operation can publish or poison that database. The command still propagates errors if those contracts change. The CLI tests compare both ends of the transfer range, exercise every ASCII byte at each hex digit position, and distinguish local revision from the reopened follower's durable receipt.

| Source | SHA-256 |
| --- | --- |
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `tests/logical_stream.rs` | `bebef1a50a7f065fcfffbe0e6d8dfe12d6e2b90498ff337a3a0c3525f2cc67c3` |
| `apps/weekend-replicate/src/native.rs` | `18b6deede9e1a7c1f2a9fb4a291557c1ea13742aa096296c0837cf0c3409a6bb` |
| `apps/weekend-replicate/src/native/tests.rs` | `8b6030868ee47e6ba1fea9508ab4f278332d589faafe94a103fa915d3f10d887` |
| `apps/weekend-replicate/tests/cli.rs` | `0f0fb3789f066ac02c923ef77d552d9f33e85e5f8efda4eb054733bb7c03796f` |
| `src/replication/mod.rs` | `c7f680b469a49649d7123e7dd04ee2658b0f9e232de2682436476a0e9ac73419` |
| `src/replication/follower.rs` | `2fe3c1dfb103f9614360162059309ae0db6ad68199387ce2fd1b4cd7397cdca0` |
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/logical.rs:562:5– | 19626..19628 | if | preflight | All three preflight formats admit the fixture. V2 and packed allocation-refusal controls independently check error propagation. |
| E | weekend-db::weekend_db | src/storage/logical.rs:120:13– | 4011..4013 | if | data | Eager and paged recoveries re-export both revisions byte-for-byte. |
| C | weekend-db::weekend_db | src/storage/logical.rs:120:16– | 4014..4017 | pattern_test | data | Base presence also determines the enclosing if-let. |
| E | weekend-db::weekend_db | src/storage/logical.rs:122:17– | 4118..4120 | if | data | The paged v2 directory and both packed formats use the same canonical wire. V4 streams an external value larger than the engine budget. |
| C | weekend-db::weekend_db | src/storage/logical.rs:122:20– | 4121..4124 | pattern_test | data | The backing variant also determines the enclosing if-let. |
| E | weekend-db::weekend_db | src/storage/logical.rs:126:25– | 4374..4379 | match | data | The extended fixture exports inline map/list/scalar nodes and both external BLOB bodies. |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:275:87– | 10801..10802 | try_propagation | main | The local verified file and checked stream identity meet the primary constructor preconditions before polling. |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:44:41– | 2145..2146 | try_propagation | identity | Exactly 32 ASCII hex digits fit in u128. The test varies each character at every position. |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:202:51– | 8146..8147 | try_propagation | main | Only already validated bytes or the valid default reach the setter. Direct tests compare both boundaries and rejected neighbors. |
