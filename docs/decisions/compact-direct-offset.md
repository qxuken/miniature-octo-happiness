# Compaction write offsets and relocation cache lookups

The direct writer advances its offset once per nonempty part. For a part of length L at offset O, write_all starts at O, consumes exactly the count returned by each successful backend write and checks the offset addition before consuming those bytes. A zero or oversized count returns Io. An overflow, including on the final write, returns Limit. For write_all to return success, its final checked offset must therefore equal O + L. The caller uses the same starting offset and part length. Its repeated addition can never overflow after that success.

The buffered drain uses the same starting offset and pending slice for write_all and its subsequent addition. The slice length stays fixed until the addition succeeds and the buffer is cleared. The same proof applies.

The transfer tests exercise a one-byte write at the maximum offset and rejection of invalid counts. The compaction rollover fixture checks that failure on the second nonempty part leaves the offset at the end of the first. The tight-budget fixture checks a failed prefix drain and an exact-byte retry.

The three relocation lookups below each use an if-let with a single pattern. Each pattern result is the enclosing branch condition. Their existing controls force cache misses. The shared-BLOB fixture counts one copied extent across two retained leaves. The shared-page fixture counts exactly one additional leaf and one additional branch after a single edit and verifies every row of both snapshots.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/mod.rs` | `bd413224bf22d138e6ec857770ad6375d30a9ba59aec90aae18812b46aa5822c` |
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec.rs:537:41– | 18122..18123 | try_propagation | object | Successful write_all already validated the same final offset. |
| I | weekend-db::weekend_db | src/storage/codec.rs:506:37– | 17024..17025 | try_propagation | flush | Successful write_all already validated the same pending length and offset. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:414:30– | 14103..14106 | pattern_test | relocate_blobs | A cached descriptor selects the true arm of COMPACT-SHARED-BLOB. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:446:16– | 15513..15516 | pattern_test | copy_tree | A cached branch selects the true arm of COPY-TREE-REUSE-BRANCH. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:455:24– | 15908..15911 | pattern_test | copy_tree | A cached leaf selects the true arm of COPY-TREE-REUSE-LEAF. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |
