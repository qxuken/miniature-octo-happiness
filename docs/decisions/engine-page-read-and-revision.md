# Page lookup failures and the final streamed write revision

The fixture writes a witnessed format-4 image with a current revision of 2^64 − 2 and bookmark 1 at revision 2. A streamed replacement of 4,033 bytes commits revision 2^64 − 1. After reopen a second attempt returns Exhausted before input consumption, writes or syncs. The test compares the entire durable image and live allocation count, then reopens again and copies both the final payload and the bookmarked three-byte value.

For each of the legacy and packed directory representations, the point-read fixture refuses the first backend read during revision lookup, value lookup and deletion. Each operation returns Io with exactly one attempted read. The draft retains its count, record revision and value. A successful deletion retry changes only the draft. The original snapshot and durable image remain intact.

The existing ordered-edit fixture compares mixed memory and disk rows to a BTreeMap after every operation. The alias fixture demonstrates one load for consecutive references to the same v2 value: A, A, B, A causes three reads at A, B, A. The snapshot BLOB fixture copies a 2 MiB packed value under a 128 KiB live budget and checks the output prefix after a refused legacy-directory read.

| Source | SHA-256 |
| --- | --- |
| `src/engine/pages.rs` | `852430396a605ed5d982743baa191fac95016f2be117f30ae7dde1b8bdd1998b` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/engine/pages.rs:310:40– | 10569..10570 | try_propagation | put_blob | observe requires the collection. validate checks its revision or the observed present key under the same publication gate. A dropped collection conflicts before this lookup. |
| E | weekend-db::weekend_db | src/engine/pages.rs:344:9– | 11599..11601 | if | copy_blob | Packed streaming, unbacked eager copying and paged legacy copying are observed. A packed value larger than the live budget distinguishes the streaming path. |
| C | weekend-db::weekend_db | src/engine/pages.rs:344:12– | 11602..11679 | short_circuit_and | copy_blob | Without a base there is no backing variant to match. |
| E | weekend-db::weekend_db | src/engine/pages.rs:76:9– | 2116..2121 | match | revision | The merged-row fixture checks the exact revision of memory, packed and legacy disk rows. |
| E | weekend-db::weekend_db | src/engine/pages.rs:83:9– | 2356..2361 | match | load | Merged visitation compares loaded values for all three row representations. |
| E | weekend-db::weekend_db | src/engine/pages.rs:98:9– | 2879..2882 | let_else | row | An empty unbacked collection returns None. Both reopened formats resolve present disk keys. |
| E | weekend-db::weekend_db | src/engine/pages.rs:12:9– | 310..315 | match | revision | Both backing formats return the original record revision and retry after a refused read. |
| E | weekend-db::weekend_db | src/engine/pages.rs:124:9– | 3820..3822 | if | edit | The materialization fixture edits an unbacked collection. The capacity fixture checks additions, replacements and deletions over both directory formats. |
| C | weekend-db::weekend_db | src/engine/pages.rs:124:12– | 3823..3826 | pattern_test | edit | Presence of backing also selects the enclosing if-let. |
| E | weekend-db::weekend_db | src/engine/pages.rs:143:13– | 4591..4593 | if | edit | Deleting a disk key leaves it hidden; reinsertion restores it with the new revision. |
| E | weekend-db::weekend_db | src/engine/pages.rs:18:9– | 541..546 | match | find | Both backing formats return the expected value and propagate the first I/O refusal. |
| E | weekend-db::weekend_db | src/engine/pages.rs:214:17– | 7120..7122 | if | visit_values | A first value needs loading, a consecutive alias reuses it, and a changed or revisited offset is loaded again. |
| C | weekend-db::weekend_db | src/engine/pages.rs:214:20– | 7123..7187 | short_circuit_and | visit_values | The offset equality comparison requires a previous value. |
| E | weekend-db::weekend_db | src/engine/pages.rs:28:9– | 937..942 | match | visit | Both directory visitors merge the original rows with the same ordered draft edits. |
