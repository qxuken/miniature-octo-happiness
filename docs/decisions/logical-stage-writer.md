# Logical import writer ownership

LogicalStage::collection constructs the encoder with a FreshFile destination. It then wraps a builder borrowing that encoder in LogicalRows and passes a mutable reference to the row callback. The tuple field is private, and this is the only LogicalRows constructor. Its value and blob methods can write through the encoder but never replace its AppendBytes variant. The let-else in blob therefore always finds FreshFile when an import streams an external payload.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:531:9– | 18760..18763 | let_else | blob | The sole LogicalRows constructor selects FreshFile for the entire callback lifetime. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |
