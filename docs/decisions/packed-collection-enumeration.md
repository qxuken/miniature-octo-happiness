# Packed collection and deletion enumeration

Collection IDs enter the head map through an eight-byte little-endian key.
Creating or publishing a collection uses that encoding. Recovery, logical
import and the packed encoder rebuild the map using the same encoding.
Dropping a collection removes its key. This makes the width check in
packed DATA encoding an invariant for heads produced by the engine.

Before visiting the head map, the encoder reserves one slot per collection.
The visitor converts the key and pushes one row. Tree traversal returns an
error only when the visitor returns an error. The deletion collector also
reserves space before traversal, including both record edits and deletions.
Its visitor appends one deletion per key and always returns success.
Allocation refusal on either reservation is tracked separately.

The packed-copy regression compares the updated, deleted and unchanged rows
across the original and compacted files and verifies their retained version.
The logical capacity fixture checks the nested metadata and every byte of two
different BLOB revisions after the destination is reopened.

| Source | SHA-256 |
|---|---|
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/tree.rs` | `e3c91fcc090e72dd9852c0514e3e35af9cfcaad866ca624787f8c4f54df9ac1c` |
| `tests/packed_directory.rs` | `e5db3e770ac2b44bfaf4eafb137ade3ad8a975b604683ff5905543c56d55bfe0` |
| `tests/logical_stream.rs` | `4df4dab35872270fd053a54d0f5aac6c066573966ac1a505b1a1133afd61d6d4` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:249:19– | 8569..8570 | try_propagation | packed_collection | The visitor has a reserved slot for each deletion and returns Ok after pushing it. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:278:76– | 9473..9474 | try_propagation | packed_data | The head map stores IDs as eight-byte little-endian keys. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:282:11– | 9541..9542 | try_propagation | packed_data | After reservation the only fallible visitor expression is the invariant ID conversion. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |
