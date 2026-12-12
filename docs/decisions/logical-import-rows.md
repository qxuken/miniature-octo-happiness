# Logical row admission and allocation failures

The same logical collection contains an unsigned scalar, an empty byte value,
and an 8 KiB byte value. With no staging writer, all three rows reside in the
record map. With the extended-format writer, the record map stays empty and
the packed directory serves the three rows. Re-encoding either head must
produce the original DATA bytes, including keys and write revisions.

For each mode the test measures the allocation request count of a successful
decode, starts a fresh trial for each refusal position, and checks both the
engine live-byte counter and the provider's outstanding bytes. The simulator
has no durable bytes after row decoding. A final retry re-encodes exactly.
This fixture exercises row preparation before publication.

| Source | SHA-256 |
|---|---|
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `src/storage/logical/decisions.rs` | `d93eaacdc91539ca8e8d20fa38a782d8de9fb9236649404c895d0fb15b820550` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| C | weekend-db::weekend_db | src/storage/logical.rs:373:21– | 13324..13326 | if | read_data | Branch follows the named Some pattern for the staging writer for each row. |
| C | weekend-db::weekend_db | src/storage/logical.rs:400:24– | 14561..14563 | if | read_data | Branch follows the named Some pattern for the optional collection stage. |
