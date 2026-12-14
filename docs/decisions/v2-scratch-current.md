# V2 private replacement scratch decisions

Only native replacement opts into the V2 scratch path. Non-V2 files
keep the packed writer. On V2 the same graph takes the staged path
for a caller-owned destination and the bounded path for a private
scratch file. The first write moves from header offset zero to the
append start. Both traces contain three syncs and finish with identical
bytes. The allocation sweep requires the original error at lease sharing
and encoder preparation, including after earlier drains. Its directed
test is `private_v2_scratch_streams_before_header_and_survives_refusals`.
The three named controls are `r1-storage-scratch-select`,
`r1-storage-scratch-share` and `r1-storage-scratch-encode`.

The rows below carry forward the indicated dispositions from 771ed477.
Each matches the previous target, source expression, owner, kind,
conditions, alternatives, Boolean formula and configuration. The new
writer constructor changes buffering only. Offset checks still use
the same slice and offset on both sides of a successful exact write.
Value traversal, comparison bounds and recovery are unchanged. The
native change passes the scratch flag after source admission and
lease checks. These references preserve earlier evidence scope.
They do not establish compiler MC/DC or execution on new platforms.

| Source | SHA-256 |
| --- | --- |
| `src/storage/mod.rs` | `6bf962f54510832408af078ff1c425395898b1553031851474b1eed67f563105` |
| `src/storage/codec.rs` | `888d470fa07474c0a8bc660124f17e635cbae14f58abebe137e6ef25aa8e9ea9` |
| `src/storage/file.rs` | `eb4efbf01adb3ec59f5aac8ec8b0bb7bacd07293890ecf050c290b831949af23` |

| Status | Target | Position | Bytes | Kind | Owner | Prior evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec.rs:424:9–424:14 | 14218..14223 | match | make_mut | [cache-owner-transition.md line 13](cache-owner-transition.md#L13) |
| I | weekend-db::weekend_db | src/storage/codec.rs:512:37–512:38 | 17215..17216 | try_propagation | flush | [compact-direct-offset.md line 20](compact-direct-offset.md#L20) |
| I | weekend-db::weekend_db | src/storage/codec.rs:543:41–543:42 | 18313..18314 | try_propagation | object | [compact-direct-offset.md line 19](compact-direct-offset.md#L19) |
| I | weekend-db::weekend_db | src/storage/codec.rs:688:33–688:34 | 22907..22908 | try_propagation | object_with_crc | [recovery-extent-bounds.md line 24](recovery-extent-bounds.md#L24) |
| I | weekend-db::weekend_db | src/storage/codec.rs:741:67–741:68 | 24887..24888 | try_propagation | value | [encoder-value-invariants.md line 38](encoder-value-invariants.md#L38) |
| I | weekend-db::weekend_db | src/storage/codec.rs:742:56–742:57 | 24948..24949 | try_propagation | value | [encoder-value-invariants.md line 39](encoder-value-invariants.md#L39) |
| I | weekend-db::weekend_db | src/storage/codec.rs:743:57–743:58 | 25016..25017 | try_propagation | value | [encoder-value-invariants.md line 40](encoder-value-invariants.md#L40) |
| I | weekend-db::weekend_db | src/storage/codec.rs:744:54–744:55 | 25074..25075 | try_propagation | value | [encoder-value-invariants.md line 41](encoder-value-invariants.md#L41) |
| I | weekend-db::weekend_db | src/storage/codec.rs:745:56–745:57 | 25144..25145 | try_propagation | value | [encoder-value-invariants.md line 42](encoder-value-invariants.md#L42) |
| I | weekend-db::weekend_db | src/storage/codec.rs:756:40–756:41 | 25588..25589 | try_propagation | value | [encoder-value-invariants.md line 43](encoder-value-invariants.md#L43) |
| I | weekend-db::weekend_db | src/storage/codec.rs:757:40–757:41 | 25639..25640 | try_propagation | value | [encoder-value-invariants.md line 44](encoder-value-invariants.md#L44) |
| I | weekend-db::weekend_db | src/storage/codec.rs:758:63–758:64 | 25705..25706 | try_propagation | value | [encoder-value-invariants.md line 45](encoder-value-invariants.md#L45) |
| I | weekend-db::weekend_db | src/storage/codec.rs:847:15–847:16 | 29222..29223 | try_propagation | data | [encoder-value-invariants.md line 46](encoder-value-invariants.md#L46) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1048:73–1048:74 | 35519..35520 | try_propagation | count | [storage-length-width.md line 35](storage-length-width.md#L35) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1177:91–1177:92 | 39517..39518 | try_propagation | object | [storage-length-width.md line 36](storage-length-width.md#L36) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:9–1199:11 | 40419..40421 | if | object | [recovery-extent-bounds.md line 65](recovery-extent-bounds.md#L65) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:12–1199:66 | 40422..40476 | short_circuit_and | object | [recovery-extent-bounds.md line 25](recovery-extent-bounds.md#L25) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:12–1206:47 | 40422..40740 | short_circuit_or | object | [recovery-extent-bounds.md line 66](recovery-extent-bounds.md#L66) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1200:17–1206:46 | 40493..40739 | short_circuit_and | object | [recovery-extent-bounds.md line 67](recovery-extent-bounds.md#L67) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1204:43–1204:44 | 40664..40665 | try_propagation | object | [recovery-extent-bounds.md line 26](recovery-extent-bounds.md#L26) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1226:9–1226:11 | 41629..41631 | if | object | [recovery-extent-bounds.md line 51](recovery-extent-bounds.md#L51) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1226:12–1226:90 | 41632..41710 | short_circuit_and | object | [witness-prefix-and-cached-parents.md line 13](witness-prefix-and-cached-parents.md#L13) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1290:39–1290:40 | 44509..44510 | try_propagation | object | [recovery-extent-bounds.md line 27](recovery-extent-bounds.md#L27) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1320:13–1320:15 | 45647..45649 | if | value_inner | [witness-prefix-and-cached-parents.md line 14](witness-prefix-and-cached-parents.md#L14) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1351:24–1351:26 | 46949..46951 | if | verify_shape | [witness-prefix-and-cached-parents.md line 15](witness-prefix-and-cached-parents.md#L15) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1376:73–1376:74 | 47923..47924 | try_propagation | verify_shape | [recovery-extent-bounds.md line 28](recovery-extent-bounds.md#L28) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1733:25–1733:26 | 60948..60949 | try_propagation | recover_after_header | [recovery-extent-bounds.md line 29](recovery-extent-bounds.md#L29) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1734:69–1734:70 | 61019..61020 | try_propagation | recover_after_header | [storage-length-width.md line 37](storage-length-width.md#L37) |
| E | weekend-db::weekend_db | src/storage/file.rs:318:17–318:19 | 10830..10832 | if | open_flags | [unix-binding-rechecks.md line 15](unix-binding-rechecks.md#L15) |
| E | weekend-db::weekend_db | src/storage/file.rs:348:9–348:12 | 11775..11778 | for_iteration | scratch | [unix-binding-rechecks.md line 16](unix-binding-rechecks.md#L16) |
| E | weekend-db::weekend_db | src/storage/file.rs:36:9–36:14 | 1178..1183 | match | retry | [unix-binding-rechecks.md line 17](unix-binding-rechecks.md#L17) |
| E | weekend-db::weekend_db | src/storage/file.rs:349:13–349:16 | 11818..11821 | for_iteration | scratch | [unix-binding-rechecks.md line 18](unix-binding-rechecks.md#L18) |
| E | weekend-db::weekend_db | src/storage/file.rs:414:9–414:11 | 13733..13735 | if | event | [unix-binding-rechecks.md line 19](unix-binding-rechecks.md#L19) |
| C | weekend-db::weekend_db | src/storage/file.rs:414:12–414:15 | 13736..13739 | pattern_test | event | [unix-binding-rechecks.md line 20](unix-binding-rechecks.md#L20) |
| E | weekend-db::weekend_db | src/storage/file.rs:519:46–519:47 | 17127..17128 | try_propagation | migrate_file_with_hook | [unix-migration-refusals.md line 13](unix-migration-refusals.md#L13) |
| E | weekend-db::weekend_db | src/storage/file.rs:522:71–522:72 | 17281..17282 | try_propagation | migrate_file_with_hook | [unix-migration-refusals.md line 14](unix-migration-refusals.md#L14) |
| E | weekend-db::weekend_db | src/storage/file.rs:534:29–534:30 | 17655..17656 | try_propagation | migrate_file | [unix-migration-refusals.md line 15](unix-migration-refusals.md#L15) |
| E | weekend-db::weekend_db | src/storage/file.rs:558:41–558:42 | 18429..18430 | try_propagation | replace_file_impl | [unix-migration-refusals.md line 16](unix-migration-refusals.md#L16) |
| E | weekend-db::weekend_db | src/storage/file.rs:122:9–122:11 | 3985..3987 | if | drop | [unix-binding-rechecks.md line 21](unix-binding-rechecks.md#L21) |
| C | weekend-db::weekend_db | src/storage/file.rs:148:12–148:15 | 4687..4690 | pattern_test | lock | [unix-binding-rechecks.md line 22](unix-binding-rechecks.md#L22) |
| I | weekend-db::weekend_db | src/storage/file.rs:216:77–216:78 | 6921..6922 | try_propagation | new_in | [unix-binding-rechecks.md line 23](unix-binding-rechecks.md#L23) |
| E | weekend-db::weekend_db | src/storage/file.rs:230:17–230:19 | 7592..7594 | if | new_in | [unix-binding-rechecks.md line 24](unix-binding-rechecks.md#L24) |
| E | weekend-db::weekend_db | src/storage/file.rs:282:37–282:38 | 9446..9447 | try_propagation | acquire_open_lease | [unix-binding-rechecks.md line 25](unix-binding-rechecks.md#L25) |
| E | weekend-db::weekend_db | src/storage/file.rs:290:22–290:27 | 9865..9870 | match | check_lease | [unix-binding-rechecks.md line 26](unix-binding-rechecks.md#L26) |
