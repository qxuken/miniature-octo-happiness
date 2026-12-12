# Storage length conversion on qualified ABIs

The release profiles use 64-bit pointers on Linux, macOS and Windows.
Every unsigned 64-bit value is representable in usize on these ABIs. The
checked conversions below therefore succeed once their inputs are available.
A truncated input, an oversized logical value or an out-of-file extent can
still fail at a separate decision. Narrower ABIs retain a portability
obligation. This review does not qualify them.

Blob::read checks Value::bytes_weight before adding the 64-byte object
header. Limits::validate caps max_bytes and max_value_bytes at isize::MAX.
Successful admission bounds the payload length by isize::MAX, which leaves
room for the header in u64 on every qualified target. File alignment and
allocation still have their own fallible checks.

The public streaming regression offers isize::MAX, isize::MAX + 1 and
u64::MAX bytes with the largest valid logical limits. It verifies refusal
before input consumption or backend I/O, then compares the durable image
and reopens both current and retained payloads. The first length fits the
byte limit but exceeds the logical value limit once its overhead is included.

| Source | SHA-256 |
|---|---|
| `src/engine/pages.rs` | `852430396a605ed5d982743baa191fac95016f2be117f30ae7dde1b8bdd1998b` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/codec/packed/blob.rs` | `98c768913a3830d32053f7d9877baefa44151adbbd4ece74ffec9476e96f5927` |
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `src/value.rs` | `4477b09ef3c95ff68afcf5be12724e614199899c13785a5f178e48b08b444b11` |
| `tests/packed_blobs.rs` | `f8eff4a0f691a5e8ed7d893ac454844af1b7932b61025e503eceb50b28234c2e` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| D | weekend-db::weekend_db | src/engine/pages.rs:284:68– | 9456..9457 | try_propagation | put_blob | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec.rs:1042:73– | 35328..35329 | try_propagation | count | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec.rs:1171:91– | 39326..39327 | try_propagation | object | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec.rs:1728:69– | 60828..60829 | try_propagation | recover_after_header | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:43:70– | 1414..1415 | try_propagation | read | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| I | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:48:39– | 1612..1613 | try_propagation | read | Prior validated byte admission bounds the payload; its length plus the header fits in u64. |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:51:35– | 1690..1691 | try_propagation | read | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:75:70– | 2667..2668 | try_propagation | verify_blob | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:204:73– | 7058..7059 | try_propagation | visit | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
| D | weekend-db::weekend_db | src/storage/logical.rs:255:71– | 9026..9027 | try_propagation | count | The successful unsigned 64-bit input converts exactly on qualified 64-bit ABIs. Narrower ABI behavior remains delegated. |
