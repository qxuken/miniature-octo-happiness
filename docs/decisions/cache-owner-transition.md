# Ownership after a fallible cache fork

CacheState::make_mut takes an exclusive mutable reference. An owned cache skips the fork. A borrowed cache evaluates the fork before assigning the new state. An error returns immediately, leaving the borrowed state intact. A successful fork replaces it with Owned. The subsequent match therefore always sees the owned variant. The callback receives a reference to the cached data without access to the state being updated.

The refusal test checks that the original allocation is still shared after failure. On retry the draft changes independently, and another request for mutable access succeeds even when all new allocations are refused.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec.rs:424:9– | 14218..14223 | match | make_mut | Only Owned reaches this match after an optional successful fork. |
