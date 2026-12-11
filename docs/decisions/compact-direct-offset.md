# Direct compaction write offset

The direct writer advances its offset once per nonempty part. For a part of length L at offset O, write_all starts at O, consumes exactly the count returned by each successful backend write and checks the offset addition before consuming those bytes. A zero or oversized count returns Io. An overflow, including on the final write, returns Limit. For write_all to return success, its final checked offset must therefore equal O + L. The caller uses the same starting offset and part length. Its repeated addition can never overflow after that success.

The transfer tests exercise a one-byte write at the maximum offset and rejection of invalid counts. The compaction rollover fixture checks that failure on the second nonempty part leaves the offset at the end of the first. The tight-budget fixture checks a failed prefix drain and an exact-byte retry.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/mod.rs` | `bd413224bf22d138e6ec857770ad6375d30a9ba59aec90aae18812b46aa5822c` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec.rs:537:41– | 18122..18123 | try_propagation | object | Successful write_all already validated the same final offset. |
