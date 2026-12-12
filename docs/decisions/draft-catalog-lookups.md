# Collection presence during draft reads and publication

A transaction pins its base head at begin. Both point observation and collection
observation resolve the collection before returning success, including when a
dependency already exists. A later drop or create changes the published head
and leaves the pinned head intact. The next lookup of the same ID in the base
therefore succeeds. An ID created after begin fails at the first lookup.

Every staged write first observes either a present record or its collection.
When the collection disappears, validation finds either a missing record
revision or a missing collection revision and returns Conflict. With the commit
gate held, the publish loop starts with the validated head and replaces entries
under their original IDs. Deleting a record leaves its collection entry present.

The transaction regression drops a populated collection and creates a replacement.
It checks old and fresh point reads and scans, rejection of both a staged deletion
and a staged insertion, and the empty replacement after both commit attempts.

| Source | SHA-256 |
|---|---|
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |
| `tests/transactions.rs` | `3d0be314c9f5dbd6cfdd6c1a4b3094d607f723bf36f52e45b152d0a747b6c4f0` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/engine.rs:835:35– | 29318..29319 | try_propagation | get | observe resolved this collection in the immutable transaction base before overlay lookup. |
| I | weekend-db::weekend_db | src/engine.rs:903:53– | 31955..31956 | try_propagation | scan_records | observe_collection resolved this collection in the same immutable base even when it reused an observation. |
| I | weekend-db::weekend_db | src/engine.rs:957:40– | 34013..34014 | try_propagation | publish | Validation established collection presence for every staged write under the commit gate. Applying writes only replaces entries in this collection map. |
