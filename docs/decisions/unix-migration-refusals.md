# Unix migration admission and source recovery

The storage capacity fixture creates different current and bookmarked values. It compares the complete source and directory contents after setup refusals, reopens both values, then damages the header checksum. The corrupt source stays byte-identical through the failed migration. After restoring the original bytes, migration to the packed format preserves identity, revision and both values.

| Source | SHA-256 |
| --- | --- |
| `src/storage/file.rs` | `cdd258ff78fe988260577017ad4ba8cfc88b0fe0873e23579448b2bd86552dcf` |
| `src/storage/file.rs` after appending the single-link device fixture | `2c28d0b5128d77b38e329da00658c22f127437ba47c79ac71f34d6c4fda37c61` |
| `src/storage/file.rs` with the cross-device fixture | `163b56d7ca532dd4a31b1b9c70d95e967f2410de319c6ea0b36377ecac9fcd12` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/file.rs:519:46– | 17127..17128 | try_propagation | migrate_file_with_hook | Invalid depth rejects observer budget setup before any callback. |
| E | weekend-db::weekend_db | src/storage/file.rs:522:71– | 17281..17282 | try_propagation | migrate_file_with_hook | A zero live-byte cap admits the zero-sized closure but refuses the shared mutex. No callback runs. |
| E | weekend-db::weekend_db | src/storage/file.rs:534:29– | 17655..17656 | try_propagation | migrate_file | An invalid depth rejects the ordinary migration before opening the database. Existing successful migration tests reopen both roots. |
| E | weekend-db::weekend_db | src/storage/file.rs:558:41– | 18429..18430 | try_propagation | replace_file_impl | A damaged header checksum returns Corrupt before scratch creation. Restoring the source and retrying migrates both revisions. |
