# Draft application and terminal commit states

Each accepted assignment charges the old or new value exactly once. New
assignments charge their value before appending a write. Replacements update
the stored write and its charge together after checking the budget. Deletes
carry zero value weight. The two arithmetic invariants below concern the
intermediate sums. The transaction cap comparison can still reject a replacement.

The overlay tests use an independently ordered row model and refuse allocations
one at a time on a fresh fixture. The durable preparation test compares exact
bytes and current and retained rows on reopen. The public error and resulting
draft state distinguish four commit outcomes.

| Commit result | Draft state | Existing mutation suffix under `r1-assign-commit-commit-` |
|---|---|---|
| Success | Committed | success-state |
| Conflict | Aborted | conflict-state |
| Io before root publication | Aborted | io-state |
| Preparation allocation failure | Failed | preparation-state |

The publication fault sweep also checks OutcomeUnknown after the append
barrier and observes Failed. In debug and release, the hosted Linux receipts
at 1b5bb9b show each of the four mutations failing its named state assertion.
The engine source and those test functions are unchanged at abc704b.
[Hosted mutation archive checksum](hosted-r1-linux-1b5bb9b.sha256)

| Source | SHA-256 |
|---|---|
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |
| `src/value.rs` | `4477b09ef3c95ff68afcf5be12724e614199899c13785a5f178e48b08b444b11` |
| `tests/transactions.rs` | `3d0be314c9f5dbd6cfdd6c1a4b3094d607f723bf36f52e45b152d0a747b6c4f0` |
| `tests/engine_decisions.rs` | `db773b5becf49d0fec60ade92531b1da6fbff9c5e5c77fb26c9789902f2f5ec8` |
| `tests/durability.rs` | `8c5afda34f5b9ab67a83d3d48fe80ddde0bf613be5fcc12731a35e4cd88b4b6f` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/engine.rs:814:37– | 28708..28709 | try_propagation | observe | Key admission bounds length by isize::MAX. Adding the fixed Point size fits in usize on the supported targets. The subsequent total transaction charge can still fail. |
| I | weekend-db::weekend_db | src/engine.rs:862:37– | 30416..30417 | try_propagation | assign | Draft bytes include the previous weight. Subtracting it leaves at most isize::MAX, and the new admitted value weighs at most isize::MAX. Their sum fits in usize. |
| E | weekend-db::weekend_db | src/engine.rs:904:9– | 31974..31977 | for_iteration | scan_records | An empty overlay returns the base rows. Mixed deletions and upserts finish in binary key order and match the independent BTreeMap. |
| E | weekend-db::weekend_db | src/engine.rs:914:68– | 32334..32335 | try_propagation | scan_records | The allocation sweep refuses path copies during overlay application. It verifies the error, unchanged published rows, active draft and surviving observations before a successful scan. |
| E | weekend-db::weekend_db | src/engine.rs:949:9– | 33709..33712 | for_iteration | publish | A read-only commit advances publication with no record edits. At the collection cap a staged insertion fits after deletion and the committed rows show both changes. |
| E | weekend-db::weekend_db | src/engine.rs:959:65– | 34105..34106 | try_propagation | publish | The preparation sweep includes replacement and removal failures before publication. Failed candidates preserve the durable image and both roots, and the successful candidate reopens with the new rows. |
