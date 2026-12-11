# Merging ordered edits into existing packed leaves

The original seven keys increase by 32 from 32 through 224. Two 1,400-byte
values fit per leaf, giving four leaves. One transaction inserts keys 0,
48 and 255, replaces 64, and removes 160. The fixture checks that exactly
three leaves were appended, reopens the database and compares the complete
ordered rows of the new and retained revisions to independent BTreeMaps.

At old key 32, the prefix loop consumes key 0 and stops at key 48. At key
64 it consumes key 48 and leaves 64 for replacement. Removing 160 exhausts
the edits in its leaf, so 192 is copied unchanged. The last leaf contains
224 followed by insertion 255. The untouched 96/128 leaf is reused whole.

| Edit available | Edit key vs old key | Consume in prefix loop | Apply as replacement or deletion |
|---|---|---|---|
| No | comparison skipped | No | No |
| Yes | Less | Yes | Re-evaluate with next edit |
| Yes | Equal | No | Yes |
| Yes | Greater | No | No |

The key comparison has no operand when the edit slice is empty. The scoped
rows below record that short circuit. Separate controls cover presence,
strict ordering, equality, trailing edits and reuse of an untouched leaf.

| Source | SHA-256 |
|---|---|
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |
| `tests/packed_directory.rs` | `a03c6f450c64a76efdddaf670b64824eb5493eeb99416ebf4562ffdcc3c48cf1` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| E | weekend-db::weekend_db | src/storage/codec/packed/write.rs:154:13– | 5156..5161 | while | rewrite | Consumes strictly earlier edits and stops on equal, greater or exhausted input. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:154:19– | 5162..5235 | short_circuit_and | rewrite | An exhausted slice skips the prefix key comparison. |
| E | weekend-db::weekend_db | src/storage/codec/packed/write.rs:160:13– | 5337..5339 | if | rewrite | Equal keys apply the edit. Greater or exhausted input preserves the existing row. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:160:16– | 5340..5414 | short_circuit_and | rewrite | An exhausted slice skips the equality comparison. |
| E | weekend-db::weekend_db | src/storage/codec/packed/write.rs:169:9– | 5599..5602 | for_iteration | rewrite | Only the last changed leaf has a trailing insertion in this fixture. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |
