# Publication, recovery and typed restore

The architecture changes invalidate earlier full-file pins even where
a guard kept the same inputs. The [unchanged-function review](architecture-revalidation.md)
is separate. This ledger covers edited functions in the core and typed
runtime. Its 110 rows include 56 links to individual decisions with the
same target, path, owner, configuration, kind, Boolean expression,
alternatives and condition text at `822c4c5f`. Each link preserves the
earlier scope after reviewing changes in the surrounding function.
The other rows document the current call path or test.

The 110 dispositions include 7 predicate reviews (P), 8 overlapping
records (C), 58 delegated propagations (D), 23 execution or dispatch
observations (E) and 14 invariants (I). D does not mean a fault was
injected at each call. E does not mean every outcome was observed.
The [manifest](current-scope.json) separately binds 22 controls and
their input tables to 28 mutations under `r1-publish-restore-`.
Use `cargo xtask try-mutations --case r1-publish-restore-` for feedback.
Qualification requires clean debug and release runs.

## Publication and recovery

| Storage poisoned | Packed append failed | Requires recovery | Witness |
| --- | --- | --- | --- |
| false | false | no | Healthy handle or refused pre-write read |
| true | false | yes | Ordinary commit I/O failure on eager storage |
| false | true | yes | Packed destination write fails before the first flush |

The first row pairs with each of the other two. Rust skips the right
operand when the left is true. The eager fixture has no packed source.
The streamed replacement sweep faults every operation before the first
flush. It checks the completed prefix, durable image, current revision,
retained bytes and refusal of further commits after a failed write.
The poisoned source test separately checks a successful append, then
interrupts the lease holder and requires RecoveryRequired on both access
and append. No test changes the order of publication barriers.

The retention allocation sweep tries retain, release and an empty commit
with redo, on both image formats. Each refused allocation must leave the
acknowledged image, memory charges and retained IDs intact. Reopening
checks revision, data revision and the bytes of every expected root.
The separate edited-transaction crash sweep accepts only the complete
old or complete new pair of data and bookmarks.

An active transaction owns its base until the terminal transition.
Successful observation has already resolved the requested collection.
Validation takes place under the publication gate before draft application.
These facts preserve the earlier pinned-collection and application arguments.
The checked key charge fits because a slice is bounded by isize::MAX and
the fixed point descriptor is smaller. The offset bounds still follow
from successful full writes through the new append wrapper. A failed
append returns before the offset update. Legacy visitation merges lazy
offsets without using the packed prefilter.

## Overlay and lookup pairs

| Decision | True witness | Change only the first input | Change only the second input |
| --- | --- | --- | --- |
| Collection and key match | Delete a in C, query a in C | Query a in the other collection after inserting it there | Query unchanged b in C |
| Neither deleted nor replaced | Unmodified packed BLOB exceeds materialization budget | Delete it, scan returns empty | Replace it, scan returns the new scalar |

The membership test also checks the remaining write slots and Closed after
abort. The packed test first counts and locates the BLOB without loading it.
The unaffected row must reach materialization. A delete or replacement
must skip the old payload before decoding. The published state still
participates in conflict detection.

## Typed catalog and restore

The format marker test separates missing collection, missing marker,
wrong version, wrong kind and version 1. A separate read failure must
remain an I/O error. The existing registration and lookup witnesses in
[the catalog review](typed-catalog-current.md) and
[the lookup review](typed-lookup-current.md) still exercise the same
predicates. The new slot check occurs after schema publication into
the draft. With one slot, refusal leaves revision and next collection ID
intact. With two slots, registration succeeds and both the live and draft
counts are checked. The new lookup reads the primary envelope once and
uses its schema. An index must still resolve a physically present field.

The merge test starts with desired IDs 1, 2, 4, 5 and 7. The live table
has IDs 1, 2, 3, 4 and 5. IDs 1 and 2 exchange unique claims, 4 is
unchanged, and 5 changes while keeping its claim. The forward merge
ends with only a desired row. Restoring the redo bookmark after reopen
ends with only a current row. Exhaustion of both inputs stops the loop.
The two tails independently flip the OR decision relative to exhaustion.
Both-present ordering includes less, equal and greater. The comparison
checks raw primary and index rows, retained roots and typed lookup results.
The normal restore creates no extra bookmark.

A six-row fixture with four write slots changes one row. Rewriting all
unchanged rows would exceed the cap. A missing checkpoint rejects before
publication. A second fixture injects wrong ownership on an unchanged
row, a malformed current owner, and malformed, same-ID or competing
owners on the incoming key. Only a competing unsigned owner produces
UniqueViolation. The other cases return IndexInconsistent. Both restore
entry points must preserve the revision, primary and index scans, checkpoint
list and the original checkpoint's lookup.

The fixed-width CRDT test runs both built-in record encoders with one
byte too few, exact capacity and one byte too many. Both refusals preserve
the sentinel bytes. The exact-size output decodes to the original value.

| Source | SHA-256 |
| --- | --- |
| `crates/weekend-db-typed/src/store.rs` | `0390d87d5fd488d111226ab6b823e5d1bc3dbc77cf0fef13e714538ba4e359a2` |
| `src/crdt.rs` | `3b2b0a4c39e4b76cece7cd69cc3158e4029470d156315fec90c567048141f8cf` |
| `src/engine.rs` | `748486ee1b1813c3041beafdd3b0ca46f470d945440273ed97f44c4d7c08f447` |
| `src/engine/pages.rs` | `1f8f27e91d29282bd2fae59649ceb5a08fd32b1fa3c42ecb2d5a0f5ef9a5a956` |
| `src/storage/codec.rs` | `163e7404d72eb4ae8d4b2c3ab3fd50abedfebd9b1ed6b2192743563823a9d873` |
| `src/storage/codec/packed.rs` | `139311fa125278dd59ee62ba52133d8a67340d37a75638a3a22009da127174fb` |
| `src/storage/codec/paging.rs` | `0abec3a817ac46be1bbbee8da96bea1fba7d8bcd2095c3f1e7220805c491240d` |
| `src/storage/file.rs` | `ac0db2d032219c30c5fe8349d830b66ab5128df18118d8ab5eee9ccab27a5071` |
| `src/storage/logical/stream.rs` | `a455b69e5d9baa7d38bb58fe53fd49e0e770d758b8800045a902f3970d1a1cc0` |
| `src/storage/mod.rs` | `0bfaa9388ac9bf0564e03a1f4cb75a2f6144d95ce53bea81ae69e2744c20e837` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:237:75–237:76 | 6860..6861 | try_propagation | create_file_with_options | Native creation and reopening pass options directly to the engine before typed initialization or admission. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:248:76–248:77 | 7381..7382 | try_propagation | open_file_with_options | Native creation and reopening pass options directly to the engine before typed initialization or admission. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:277:13–277:18 | 8464..8469 | match | from_database | Catalog admission distinguishes absent, unreadable, malformed and initialized stores. |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:280:36–280:59 | 8692..8715 | match_guard | from_database | Unsigned 1 accepts. Versions 0 and 2 and a byte string reject without altering the image. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:283:13–283:16 | 8814..8817 | for_iteration | from_database | [typed-store-current.md line 59](typed-store-current.md#L59) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:284:46–284:47 | 8877..8878 | try_propagation | from_database | [typed-store-current.md line 60](typed-store-current.md#L60) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:341:9–341:11 | 10788..10790 | if | table | [typed-catalog-current.md line 26](typed-catalog-current.md#L26) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:341:12–341:47 | 10791..10826 | short_circuit_or | table | [typed-catalog-current.md line 27](typed-catalog-current.md#L27) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:345:42–345:43 | 10961..10962 | try_propagation | table | [typed-catalog-current.md line 28](typed-catalog-current.md#L28) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:348:41–348:42 | 11094..11095 | try_propagation | table | [typed-catalog-current.md line 29](typed-catalog-current.md#L29) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:350:53–350:54 | 11208..11209 | try_propagation | table | [typed-catalog-current.md line 30](typed-catalog-current.md#L30) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:353:9–353:12 | 11303..11306 | for_iteration | table | [typed-catalog-current.md line 31](typed-catalog-current.md#L31) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:354:42–354:43 | 11387..11388 | try_propagation | table | [typed-catalog-current.md line 32](typed-catalog-current.md#L32) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:354:73–354:74 | 11418..11419 | try_propagation | table | [typed-catalog-current.md line 33](typed-catalog-current.md#L33) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:355:13–355:15 | 11433..11435 | if | table | [typed-catalog-current.md line 34](typed-catalog-current.md#L34) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:355:16–355:45 | 11436..11465 | short_circuit_and | table | [typed-catalog-current.md line 35](typed-catalog-current.md#L35) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:355:16–355:93 | 11436..11513 | short_circuit_or | table | [typed-catalog-current.md line 36](typed-catalog-current.md#L36) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:362:49–362:50 | 11708..11709 | try_propagation | table | [typed-catalog-current.md line 37](typed-catalog-current.md#L37) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:364:25–364:26 | 11801..11802 | try_propagation | table | [typed-catalog-current.md line 38](typed-catalog-current.md#L38) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:365:9–365:11 | 11812..11814 | if | table | [typed-catalog-current.md line 39](typed-catalog-current.md#L39) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:365:12–365:15 | 11815..11818 | pattern_test | table | [typed-catalog-current.md line 40](typed-catalog-current.md#L40) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:366:13–366:15 | 11857..11859 | if | table | [typed-catalog-current.md line 41](typed-catalog-current.md#L41) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:369:13–369:15 | 11965..11967 | if | table | [typed-catalog-current.md line 42](typed-catalog-current.md#L42) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:373:13–373:18 | 12118..12123 | match | table | [typed-catalog-current.md line 43](typed-catalog-current.md#L43) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:375:21–375:23 | 12249..12251 | if | table | [typed-catalog-current.md line 44](typed-catalog-current.md#L44) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:378:21–378:23 | 12430..12432 | if | table | [typed-catalog-current.md line 45](typed-catalog-current.md#L45) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:379:70–379:71 | 12532..12533 | try_propagation | table | [typed-catalog-current.md line 46](typed-catalog-current.md#L46) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:388:24–388:50 | 12901..12927 | match_guard | table | [typed-catalog-current.md line 47](typed-catalog-current.md#L47) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:393:58–393:59 | 13109..13110 | try_propagation | table | [typed-catalog-current.md line 48](typed-catalog-current.md#L48) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:396:33–396:34 | 13269..13270 | try_propagation | table | The transaction was just begun and schema publication does not close it. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:399:23–399:28 | 13371..13376 | match | table | [typed-catalog-current.md line 49](typed-catalog-current.md#L49) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:401:48–401:49 | 13478..13479 | try_propagation | table | [typed-catalog-current.md line 50](typed-catalog-current.md#L50) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:411:26–411:27 | 13827..13828 | try_propagation | table | [typed-catalog-current.md line 51](typed-catalog-current.md#L51) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:412:55–412:56 | 13884..13885 | try_propagation | table | [typed-catalog-current.md line 52](typed-catalog-current.md#L52) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:413:20–413:21 | 13906..13907 | try_propagation | table | [typed-catalog-current.md line 53](typed-catalog-current.md#L53) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:421:46–421:47 | 14186..14187 | try_propagation | restore_table | Draft failure precedes commit. Commit faults delegate to the engine publication and redo sweeps. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:421:56–421:57 | 14196..14197 | try_propagation | restore_table | Draft failure precedes commit. Commit faults delegate to the engine publication and redo sweeps. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:429:46–429:47 | 14521..14522 | try_propagation | restore_with_redo | Draft failure precedes commit. Commit faults delegate to the engine publication and redo sweeps. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:430:41–430:42 | 14563..14564 | try_propagation | restore_with_redo | Draft failure precedes commit. Commit faults delegate to the engine publication and redo sweeps. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:440:43–440:44 | 14832..14833 | try_propagation | restore_draft | Historical and live catalog reads and scans retain their own engine and typed error paths. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:441:53–441:54 | 14887..14888 | try_propagation | restore_draft | Historical and live catalog reads and scans retain their own engine and typed error paths. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:443:47–443:48 | 14974..14975 | try_propagation | restore_draft | Historical and live catalog reads and scans retain their own engine and typed error paths. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:444:45–444:46 | 15021..15022 | try_propagation | restore_draft | Historical and live catalog reads and scans retain their own engine and typed error paths. |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:462:46–462:47 | 15982..15983 | try_propagation | restore_draft | The loop has a head. Ordering consumes one side or both, so a key exists. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:463:33–463:34 | 16017..16018 | try_propagation | restore_draft | Raw key and record conversion delegate to the typed decoder before staging changes. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:465:17–465:22 | 16119..16124 | match | restore_draft | Both-sided records and one-sided tails select Some and None. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:467:95–467:96 | 16263..16264 | try_propagation | restore_draft | Raw key and record conversion delegate to the typed decoder before staging changes. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:472:41–472:42 | 16427..16428 | try_propagation | restore_draft | Physical record keys are derived for each present side. Equal rows skip the second decode. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:474:70–474:71 | 16544..16545 | try_propagation | restore_draft | Physical record keys are derived for each present side. Equal rows skip the second decode. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:475:13–475:16 | 16562..16565 | for_iteration | restore_draft | Exchanged claims traverse the loop. A missing side or unchanged keys supply empty work. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:476:42–476:43 | 16633..16634 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:483:46–483:47 | 16951..16952 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:486:13–486:16 | 16998..17001 | let_else | restore_draft | Exact equality continues after checking ownership. Changed rows enter staging. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:487:13–487:16 | 17051..17054 | for_iteration | restore_draft | Exchanged claims traverse the loop. A missing side or unchanged keys supply empty work. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:489:47–489:48 | 17190..17191 | try_propagation | restore_draft | Reservation uses the database allocator and propagates refusal before publication. |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:493:16–493:19 | 17296..17299 | pattern_test | restore_draft | Same match as the enclosing if-let and its named control. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:494:46–494:47 | 17369..17370 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:496:46–496:47 | 17438..17439 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:499:9–499:12 | 17473..17476 | for_iteration | restore_draft | Exchanged claims traverse the loop. A missing side or unchanged keys supply empty work. |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:500:16–500:19 | 17524..17527 | pattern_test | restore_draft | Same match as the enclosing if-let and its named control. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:500:58–500:59 | 17566..17567 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:506:56–506:57 | 17858..17859 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:506:58–506:59 | 17860..17861 | try_propagation | restore_draft | Raw observation, value creation or staging delegates to the engine. Any early error drops the private draft. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:709:41–709:42 | 24275..24276 | try_propagation | find | [typed-lookup-current.md line 63](typed-lookup-current.md#L63) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:713:94–713:95 | 24469..24470 | try_propagation | find | [typed-lookup-current.md line 64](typed-lookup-current.md#L64) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:715:25–715:26 | 24523..24524 | try_propagation | find | [typed-lookup-current.md line 65](typed-lookup-current.md#L65) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:716:44–716:45 | 24568..24569 | try_propagation | find | [typed-lookup-current.md line 66](typed-lookup-current.md#L66) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:718:8–718:95 | 24629..24716 | short_circuit_or | find | [typed-lookup-current.md line 67](typed-lookup-current.md#L67) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:718:34–718:94 | 24655..24715 | short_circuit_and | find | [typed-lookup-current.md line 68](typed-lookup-current.md#L68) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:724:5–724:8 | 24870..24873 | let_else | find | [typed-lookup-current.md line 69](typed-lookup-current.md#L69) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:724:87–724:88 | 24952..24953 | try_propagation | find | [typed-lookup-current.md line 70](typed-lookup-current.md#L70) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:727:5–727:8 | 24997..25000 | let_else | find | [typed-lookup-current.md line 71](typed-lookup-current.md#L71) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:727:68–727:69 | 25060..25061 | try_propagation | find | [typed-lookup-current.md line 72](typed-lookup-current.md#L72) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:730:63–730:64 | 25163..25164 | try_propagation | find | [typed-lookup-current.md line 73](typed-lookup-current.md#L73) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:732:47–732:48 | 25233..25234 | try_propagation | find | The shared primary lookup delegates ID encoding, owner presence and envelope validation to the existing typed checks. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:732:49–732:50 | 25235..25236 | try_propagation | find | The shared primary lookup delegates ID encoding, owner presence and envelope validation to the existing typed checks. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:733:41–733:42 | 25277..25278 | try_propagation | find | The shared primary lookup delegates ID encoding, owner presence and envelope validation to the existing typed checks. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:734:50–734:51 | 25329..25330 | try_propagation | find | The shared primary lookup delegates ID encoding, owner presence and envelope validation to the existing typed checks. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:738:36–738:37 | 25555..25556 | try_propagation | find | [typed-lookup-current.md line 77](typed-lookup-current.md#L77) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:742:44–742:45 | 25688..25689 | try_propagation | find | [typed-lookup-current.md line 78](typed-lookup-current.md#L78) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:743:41–743:42 | 25730..25731 | try_propagation | find | [typed-lookup-current.md line 79](typed-lookup-current.md#L79) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:744:73–744:74 | 25805..25806 | try_propagation | find | [typed-lookup-current.md line 80](typed-lookup-current.md#L80) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:752:52–752:53 | 26095..26096 | try_propagation | count | Read and draft counts validate table identity then delegate to snapshot or transaction count. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:753:46–753:47 | 26143..26144 | try_propagation | count | Read and draft counts validate table identity then delegate to snapshot or transaction count. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:777:44–777:45 | 27132..27133 | try_propagation | count | Read and draft counts validate table identity then delegate to snapshot or transaction count. |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:778:41–778:42 | 27175..27176 | try_propagation | count | Read and draft counts validate table identity then delegate to snapshot or transaction count. |
| E | weekend-db::weekend_db | src/crdt.rs:216:87–216:88 | 6896..6897 | try_propagation | encode | The exact-width encoder test checks Buffer on both adjacent lengths and intact rejected output. |
| E | weekend-db::weekend_db | src/crdt.rs:242:87–242:88 | 7597..7598 | try_propagation | encode | The exact-width encoder test checks Buffer on both adjacent lengths and intact rejected output. |
| I | weekend-db::weekend_db | src/engine.rs:797:46–797:47 | 28059..28060 | try_propagation | observe_collection | An active draft still owns the pinned base. Terminal calls reject before this access. |
| I | weekend-db::weekend_db | src/engine.rs:816:52–816:53 | 28918..28919 | try_propagation | observe | An active draft still owns the pinned base. Terminal calls reject before this access. |
| D | weekend-db::weekend_db | src/engine.rs:817:40–817:41 | 29006..29007 | try_propagation | observe | Missing point delegates to collection observation, including refusal at the shared observation cap. |
| I | weekend-db::weekend_db | src/engine.rs:833:37–833:38 | 29510..29511 | try_propagation | observe | [draft-application-outcomes.md line 38](draft-application-outcomes.md#L38) |
| I | weekend-db::weekend_db | src/engine.rs:854:31–854:32 | 30118..30119 | try_propagation | get | An active draft still owns the pinned base. Terminal calls reject before this access. |
| I | weekend-db::weekend_db | src/engine.rs:854:37–854:38 | 30124..30125 | try_propagation | get | Successful observation already resolved the ID on this pinned base. |
| I | weekend-db::weekend_db | src/engine.rs:927:49–927:50 | 32938..32939 | try_propagation | scan_records | An active draft still owns the pinned base. Terminal calls reject before this access. |
| I | weekend-db::weekend_db | src/engine.rs:927:55–927:56 | 32944..32945 | try_propagation | scan_records | Successful observation already resolved the ID on this pinned base. |
| E | weekend-db::weekend_db | src/engine.rs:928:9–928:12 | 32963..32966 | for_iteration | scan_records | [draft-application-outcomes.md line 40](draft-application-outcomes.md#L40) |
| E | weekend-db::weekend_db | src/engine.rs:938:68–938:69 | 33323..33324 | try_propagation | scan_records | [draft-application-outcomes.md line 41](draft-application-outcomes.md#L41) |
| I | weekend-db::weekend_db | src/engine.rs:946:71–946:72 | 33599..33600 | try_propagation | validate | An active draft still owns the pinned base. Terminal calls reject before this access. |
| E | weekend-db::weekend_db | src/engine.rs:979:9–979:12 | 34980..34983 | for_iteration | publish | [draft-application-outcomes.md line 42](draft-application-outcomes.md#L42) |
| I | weekend-db::weekend_db | src/engine.rs:987:40–987:41 | 35284..35285 | try_propagation | publish | [draft-catalog-lookups.md line 28](draft-catalog-lookups.md#L28) |
| E | weekend-db::weekend_db | src/engine.rs:989:65–989:66 | 35376..35377 | try_propagation | publish | [draft-application-outcomes.md line 43](draft-application-outcomes.md#L43) |
| E | weekend-db::weekend_db | src/engine/pages.rs:33:9–33:14 | 1009..1014 | match | visit | [engine-page-read-and-revision.md line 28](engine-page-read-and-revision.md#L28) |
| I | weekend-db::weekend_db | src/engine/pages.rs:177:11–177:12 | 5627..5628 | try_propagation | visit_paged | [encoder-value-invariants.md line 37](encoder-value-invariants.md#L37) |
| I | weekend-db::weekend_db | src/storage/codec.rs:512:37–512:38 | 17206..17207 | try_propagation | flush | [v2-scratch-current.md line 33](v2-scratch-current.md#L33) |
| I | weekend-db::weekend_db | src/storage/codec.rs:543:41–543:42 | 18295..18296 | try_propagation | object | [v2-scratch-current.md line 34](v2-scratch-current.md#L34) |
| D | weekend-db::weekend_db | src/storage/file.rs:487:40–487:41 | 15929..15930 | try_propagation | install_new | Destination path admission delegates to Location before the no-replace rename. |
| D | weekend-db::weekend_db | src/storage/file.rs:500:67–500:68 | 16336..16337 | try_propagation | compact_file_with_options | The selected allocator constructs the budget before any compaction file is opened. |
| E | weekend-db::weekend_db | src/storage/file.rs:580:41–580:42 | 19200..19201 | try_propagation | replace_file_impl | [v2-scratch-current.md line 69](v2-scratch-current.md#L69) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:111:72–111:77 | 3157..3162 | match | publish | Moving the publication parent returns Io, and restoring the path permits retry. No claim for every OS error. |
