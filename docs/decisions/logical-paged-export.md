# Logical export from a paged v2 directory

The regression imports the checked-in logical v1 fixture into a v2 image and
recovers its paged directory. It arms the simulator after recovery. Each
subsequent read in a successful export is independently failed on retry.
The writer must propagate Io and stop at that exact read. A separate sweep
restricts output at every byte position and requires Limit and a prefix of
the fixture. The final retry must reproduce the complete fixture payload.

The collection map uses eight-byte little-endian IDs for all insertions,
including decoded collections. Traversal only propagates the visitor's error.
The collector reserves all slots first and only converts each ID and stores
the pair. Slice-based decode has already admitted at least 80 input bytes,
removed its eight-byte trailer and consumed its 16-byte header before it reads
the 16-byte identity. The streaming parser has a separate fallible input path.

| Source | SHA-256 |
|---|---|
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |
| `src/tree.rs` | `e3c91fcc090e72dd9852c0514e3e35af9cfcaad866ca624787f8c4f54df9ac1c` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/logical/decisions.rs` | `db876a76a6367f9cc3907ea077a18f027309c22af8c29599b3debead4e5a8f6f` |
| `tests/fixtures/logical-v1.bin` | `cde9a4fe2d3bc2505148e5001307e973fc10b7d018bd2569e0374edfdd1d1b94` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/storage/logical.rs:110:78– | 3700..3701 | try_propagation | data | Each collection key is the eight-byte representation of a collection ID. |
| I | weekend-db::weekend_db | src/storage/logical.rs:114:11– | 3777..3778 | try_propagation | data | After reservation the collecting visitor has only the infallible eight-byte ID conversion. |
| I | weekend-db::weekend_db | src/storage/logical.rs:454:33– | 16128..16129 | try_propagation | decode | The minimum slice length leaves at least 56 bytes for a 16-byte identity read. |
