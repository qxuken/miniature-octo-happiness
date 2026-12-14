# Revalidation of unchanged runtime functions

The architecture work changed whole-file pins. We rebuilt the inventory
and review from `822c4c5f` with its own tool and compared it with
`e10e4bda`. The older review reported no individual runtime gaps.
The new tests and [edited functions](publication-restore-current.md)
have separate evidence.

These 391 rows require a unique byte-identical enclosing function in the
same file in both trees. The comparison used the outer function span from
`syn`, including its signature and body. We required the same target,
owner, decision kind, configuration, Boolean formula, ordered alternatives,
decision text and condition text. All spans relative to the start of the
function and all expression digests matched. We also checked the prior
reference documents byte for byte. Each link points to the exact earlier
row. No line-number-only or partial function matches are included.

The original scopes remain in force. P preserves 28 predicate reviews,
C covers 36 overlapping syntax records, E preserves 90 execution or
dispatch observations, D delegates 193 propagation sites, and I preserves
44 documented invariants. Delegation does not establish fault injection at
that site. The width arguments remain limited to the specified ABIs.
This comparison supplies no new native platform runs or compiler coverage.

The review of callers treated the new draft release and storage append
paths separately. The unchanged assignment bound still uses a charged
value and a checked replacement. The encoder still selects getters by
immutable value kind. The packed reader still checks the complete parent
chain. The typed reads keep physical presence distinct from projection
defaults. The changed restore and lookup routines receive their own rows.

| Source | SHA-256 |
| --- | --- |
| `apps/study-peer/src/native.rs` | `4bd9e5c5a124a4dda66b37c6741ba418a4457b3d1ef57d62682d744d604e6883` |
| `apps/study-peer/src/native/admission.rs` | `2f2b97dc88445965bcc9a5ab9eea47676f5f76b620e0f23c0f03c50f85438a2f` |
| `apps/study-peer/src/native/protocol.rs` | `78dbf484dab58555b5a066b5c1cfef3df5b8f3970d651d656c8a4579a4fc11e9` |
| `apps/weekend-replicate/src/native.rs` | `0d2ee121cf7f10526789ec5ac1d21c5ae59928c0bac4a5ebeb4a86b9efa3447a` |
| `apps/weekend-replicate/src/native/admission.rs` | `439b7b713ae19b052e981a0c2bc3f1b4fed16a897c8de46ec8b97da15f0aff70` |
| `apps/weekend-tasks/src/lib.rs` | `e0a0b09e77adf33e6f66d37cbf09890a1199575dcc17d47ce0ffc8eac126acfe` |
| `apps/weekend-tasks/src/main.rs` | `c9d0a6d32a4adea1c88222dfa64ac532044e3c5d4f3ead7abb648de2ed9fa9bb` |
| `apps/write-coordinator/src/native.rs` | `73352eafdc9b66a6fbee04ccbe323f1907865d5ff5fa31ccb646494dfccd7406` |
| `apps/write-coordinator/src/native/protocol.rs` | `3eae2be3c756df906a9d947efdb5d1a1a5214accaa6f5e6d9136b0d31c2ec105` |
| `apps/write-coordinator/src/native/service.rs` | `ac7fc242b53f7ae1b91d6e80870cde629b3e7de20e2fbf0e6726e968e02f023d` |
| `crates/weekend-db-typed/src/store.rs` | `0390d87d5fd488d111226ab6b823e5d1bc3dbc77cf0fef13e714538ba4e359a2` |
| `src/crdt.rs` | `3b2b0a4c39e4b76cece7cd69cc3158e4029470d156315fec90c567048141f8cf` |
| `src/engine.rs` | `748486ee1b1813c3041beafdd3b0ca46f470d945440273ed97f44c4d7c08f447` |
| `src/engine/pages.rs` | `1f8f27e91d29282bd2fae59649ceb5a08fd32b1fa3c42ecb2d5a0f5ef9a5a956` |
| `src/ffi.rs` | `6f10370e578eaae914b477257b4361f01b56972f6531998d6770868494719761` |
| `src/memory.rs` | `e7d95433a721a4ba61c9202e33611484d9016ecc5e2c71e096a9708af828e3f5` |
| `src/storage/codec.rs` | `163e7404d72eb4ae8d4b2c3ab3fd50abedfebd9b1ed6b2192743563823a9d873` |
| `src/storage/codec/packed.rs` | `139311fa125278dd59ee62ba52133d8a67340d37a75638a3a22009da127174fb` |
| `src/storage/codec/packed/blob.rs` | `bff948812058f14d392314e2e839d8996545bbd2a9d9bfc41625ae9e5b025b5c` |
| `src/storage/file.rs` | `ac0db2d032219c30c5fe8349d830b66ab5128df18118d8ab5eee9ccab27a5071` |
| `src/storage/logical/stream.rs` | `a455b69e5d9baa7d38bb58fe53fd49e0e770d758b8800045a902f3970d1a1cc0` |
| `src/storage/macos.rs` | `2736f1c6662ff9c30351d5d3a33f87b91221380da81b4e59d08d6a2d67c38891` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:60:9–60:12 | 1957..1960 | for_iteration | parse | [study-listener-current.md line 38](study-listener-current.md#L38) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:74:5–74:10 | 2392..2397 | match | expected_receipt | [study-listener-current.md line 39](study-listener-current.md#L39) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:86:5–86:10 | 2718..2723 | match | main | [study-listener-current.md line 40](study-listener-current.md#L40) |
| D | study-peer::study-peer | apps/study-peer/src/native.rs:178:75–178:76 | 6466..6467 | try_propagation | initialize | [study-listener-current.md line 41](study-listener-current.md#L41) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:468:5–468:10 | 17662..17667 | match | launch_workers | [study-listener-current.md line 37](study-listener-current.md#L37) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:37:9–37:14 | 958..963 | match | report | [study-listener-retirement-current.md line 30](study-listener-retirement-current.md#L30) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:54:9–54:14 | 1440..1445 | match | record | [study-listener-retirement-current.md line 31](study-listener-retirement-current.md#L31) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:103:17–103:22 | 2820..2825 | while | receive_with | [study-listener-retirement-current.md line 32](study-listener-retirement-current.md#L32) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:103:23–103:26 | 2826..2829 | pattern_test | receive_with | [study-listener-retirement-current.md line 33](study-listener-retirement-current.md#L33) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:106:35–106:40 | 3033..3038 | match | receive_with | [study-listener-retirement-current.md line 34](study-listener-retirement-current.md#L34) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:135:25–135:30 | 4390..4395 | match | receive_with | [study-listener-retirement-current.md line 35](study-listener-retirement-current.md#L35) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:137:36–137:39 | 4485..4488 | pattern_test | receive_with | [study-listener-retirement-current.md line 36](study-listener-retirement-current.md#L36) |
| E | study-peer::study-peer | apps/study-peer/src/native/admission.rs:158:9–158:12 | 5465..5468 | for_iteration | receive_with | [study-listener-retirement-current.md line 37](study-listener-retirement-current.md#L37) |
| E | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:22:21–22:26 | 638..643 | match | new | [study-protocol-current.md line 54](study-protocol-current.md#L54) |
| P | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:27:9–27:11 | 805..807 | if | new | [study-protocol-current.md line 55](study-protocol-current.md#L55) |
| D | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:34:26–34:27 | 1045..1046 | try_propagation | parse | [study-protocol-current.md line 35](study-protocol-current.md#L35) |
| P | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:35:9–35:11 | 1056..1058 | if | parse | [study-protocol-current.md line 36](study-protocol-current.md#L36) |
| C | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:35:12–35:72 | 1059..1119 | short_circuit_or | parse | [study-protocol-current.md line 37](study-protocol-current.md#L37) |
| D | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:38:30–38:31 | 1239..1240 | try_propagation | parse | [study-protocol-current.md line 38](study-protocol-current.md#L38) |
| I | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:38:61–38:62 | 1270..1271 | try_propagation | parse | [study-protocol-current.md line 39](study-protocol-current.md#L39) |
| E | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:102:5–102:8 | 3521..3524 | for_iteration | edit | [study-protocol-current.md line 52](study-protocol-current.md#L52) |
| P | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:104:9–104:11 | 3589..3591 | if | edit | [study-protocol-current.md line 53](study-protocol-current.md#L53) |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:49:41–49:42 | 2350..2351 | try_propagation | identity | [logical-format-and-replication-admission.md line 28](logical-format-and-replication-admission.md#L28) |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:28:11–28:14 | 733..736 | pattern_test | reap | [snapshot-reaper-fixture-current.md line 29](snapshot-reaper-fixture-current.md#L29) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:165:17–165:22 | 5300..5305 | match | admit_with | [snapshot-reaper-fixture-current.md line 25](snapshot-reaper-fixture-current.md#L25) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:174:35–174:40 | 5719..5724 | match | admit_with | [snapshot-reaper-fixture-current.md line 26](snapshot-reaper-fixture-current.md#L26) |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:195:28–195:31 | 6625..6628 | pattern_test | admit_with | [snapshot-reaper-fixture-current.md line 27](snapshot-reaper-fixture-current.md#L27) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:241:5–241:8 | 8073..8076 | for_iteration | join_handshakes | [snapshot-reaper-fixture-current.md line 28](snapshot-reaper-fixture-current.md#L28) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:43:43–43:44 | 1068..1069 | try_propagation | attach | [command-line.md line 340](command-line.md#L340) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:44:49–44:50 | 1119..1120 | try_propagation | attach | [command-line.md line 341](command-line.md#L341) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:45:57–45:58 | 1178..1179 | try_propagation | attach | [command-line.md line 342](command-line.md#L342) |
| P | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:46:9–46:11 | 1189..1191 | if | attach | [command-line.md line 343](command-line.md#L343) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:46:48–46:49 | 1228..1229 | try_propagation | attach | [command-line.md line 344](command-line.md#L344) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:46:61–46:62 | 1241..1242 | try_propagation | attach | [command-line.md line 345](command-line.md#L345) |
| I | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:48:17–48:19 | 1291..1293 | if | attach | [command-line.md line 346](command-line.md#L346) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:48:38–48:39 | 1312..1313 | try_propagation | attach | [command-line.md line 347](command-line.md#L347) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:50:38–50:39 | 1396..1397 | try_propagation | attach | [command-line.md line 348](command-line.md#L348) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:56:72–56:73 | 1653..1654 | try_propagation | attach | [command-line.md line 349](command-line.md#L349) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:57:61–57:62 | 1716..1717 | try_propagation | attach | [command-line.md line 350](command-line.md#L350) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:60:15–60:16 | 1774..1775 | try_propagation | attach | [command-line.md line 351](command-line.md#L351) |
| P | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:65:9–65:11 | 1920..1922 | if | add | [command-line.md line 352](command-line.md#L352) |
| C | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:65:12–65:61 | 1923..1972 | short_circuit_or | add | [command-line.md line 353](command-line.md#L353) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:69:45–69:46 | 2131..2132 | try_propagation | add | [command-line.md line 354](command-line.md#L354) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:69:75–69:76 | 2161..2162 | try_propagation | add | [command-line.md line 355](command-line.md#L355) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:72:64–72:65 | 2290..2291 | try_propagation | add | [command-line.md line 356](command-line.md#L356) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:76:15–76:16 | 2418..2419 | try_propagation | add | [command-line.md line 357](command-line.md#L357) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:88:14–88:15 | 2737..2738 | try_propagation | add | [command-line.md line 358](command-line.md#L358) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:100:53–100:54 | 3030..3031 | try_propagation | update | [command-line.md line 359](command-line.md#L359) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:101:63–101:64 | 3094..3095 | try_propagation | update | [command-line.md line 360](command-line.md#L360) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:109:53–109:54 | 3351..3352 | try_propagation | remove | [command-line.md line 361](command-line.md#L361) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:110:63–110:64 | 3415..3416 | try_propagation | remove | [command-line.md line 362](command-line.md#L362) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:112:38–112:39 | 3477..3478 | try_propagation | remove | [command-line.md line 363](command-line.md#L363) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:137:36–137:37 | 4392..4393 | try_propagation | demo | [command-line.md line 367](command-line.md#L367) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:138:49–138:50 | 4443..4444 | try_propagation | demo | [command-line.md line 368](command-line.md#L368) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:150:7–150:8 | 4747..4748 | try_propagation | demo | [command-line.md line 369](command-line.md#L369) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:151:38–151:39 | 4787..4788 | try_propagation | demo | [command-line.md line 370](command-line.md#L370) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:152:42–152:43 | 4831..4832 | try_propagation | demo | [command-line.md line 371](command-line.md#L371) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:164:7–164:8 | 5153..5154 | try_propagation | demo | [command-line.md line 372](command-line.md#L372) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:170:7–170:8 | 5299..5300 | try_propagation | demo | [command-line.md line 373](command-line.md#L373) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:172:42–172:43 | 5364..5365 | try_propagation | demo | [command-line.md line 374](command-line.md#L374) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:177:7–177:8 | 5501..5502 | try_propagation | demo | [command-line.md line 375](command-line.md#L375) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:178:44–178:45 | 5547..5548 | try_propagation | demo | [command-line.md line 376](command-line.md#L376) |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:180:29–180:30 | 5652..5653 | try_propagation | demo | [command-line.md line 377](command-line.md#L377) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:34:8–34:10 | 1618..1620 | if | open | [command-line.md line 285](command-line.md#L285) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:35:33–35:34 | 1662..1663 | try_propagation | open | [command-line.md line 286](command-line.md#L286) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:37:31–37:32 | 1707..1708 | try_propagation | open | [command-line.md line 287](command-line.md#L287) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:55:5–55:7 | 2182..2184 | if | print_task | [command-line.md line 288](command-line.md#L288) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:58:5–58:7 | 2273..2275 | if | print_task | [command-line.md line 289](command-line.md#L289) |
| C | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:58:8–58:11 | 2276..2279 | pattern_test | print_task | [command-line.md line 290](command-line.md#L290) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:240:5–240:10 | 8432..8437 | match | main | [command-line.md line 338](command-line.md#L338) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:244:13–244:15 | 8545..8547 | if | main | [command-line.md line 339](command-line.md#L339) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native.rs:44:5–44:10 | 1562..1567 | match | run | [coordinator-client-io-current.md line 62](coordinator-client-io-current.md#L62) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native.rs:167:5–167:8 | 5993..5996 | for_iteration | client | [coordinator-client-io-current.md line 63](coordinator-client-io-current.md#L63) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native.rs:201:8–201:11 | 6963..6966 | pattern_test | exchange | [coordinator-client-io-current.md line 64](coordinator-client-io-current.md#L64) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/protocol.rs:69:5–69:10 | 2087..2092 | match | handle | [coordinator-legacy-boundaries-current.md line 65](coordinator-legacy-boundaries-current.md#L65) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:37:5–37:8 | 941..944 | for_iteration | dispatch_requests | [coordinator-service-errors-current.md line 60](coordinator-service-errors-current.md#L60) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:54:11–54:14 | 1497..1500 | pattern_test | reap_connections | [coordinator-service-errors-current.md line 50](coordinator-service-errors-current.md#L50) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:171:5–171:10 | 5970..5975 | while | serve_connections | [coordinator-service-errors-current.md line 52](coordinator-service-errors-current.md#L52) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:171:11–171:14 | 5976..5979 | pattern_test | serve_connections | [coordinator-service-errors-current.md line 53](coordinator-service-errors-current.md#L53) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:191:8–191:11 | 6634..6637 | pattern_test | report_connection | [coordinator-service-errors-current.md line 61](coordinator-service-errors-current.md#L61) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:225:19–225:24 | 7536..7541 | match | serve_connection_with | [coordinator-service-errors-current.md line 54](coordinator-service-errors-current.md#L54) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:238:5–238:10 | 7917..7922 | match | serve_connection_with | [coordinator-service-errors-current.md line 55](coordinator-service-errors-current.md#L55) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:245:26–245:31 | 8250..8255 | match | serve_connection_with | [coordinator-service-errors-current.md line 56](coordinator-service-errors-current.md#L56) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:262:9–262:14 | 8890..8895 | match | next_connection | [coordinator-service-errors-current.md line 57](coordinator-service-errors-current.md#L57) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:271:9–271:14 | 9177..9182 | match | next_connection | [coordinator-service-errors-current.md line 58](coordinator-service-errors-current.md#L58) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:288:5–288:8 | 9657..9660 | for_iteration | join_workers | [coordinator-service-errors-current.md line 59](coordinator-service-errors-current.md#L59) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:108:9–108:48 | 2532..2571 | short_circuit_and | is_consistent | [typed-store-current.md line 28](typed-store-current.md#L28) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:108:9–108:72 | 2532..2595 | short_circuit_and | is_consistent | [typed-store-current.md line 29](typed-store-current.md#L29) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:146:21–146:22 | 3797..3798 | try_propagation | field | [typed-store-current.md line 30](typed-store-current.md#L30) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:149:20–149:21 | 3899..3900 | try_propagation | uint | [typed-store-current.md line 31](typed-store-current.md#L31) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:152:5–152:7 | 3991..3993 | if | id_key | [typed-catalog-current.md line 60](typed-catalog-current.md#L60) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:159:77–159:78 | 4199..4200 | try_propagation | row_id | [typed-store-current.md line 32](typed-store-current.md#L32) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:160:15–160:16 | 4217..4218 | try_propagation | row_id | [typed-store-current.md line 33](typed-store-current.md#L33) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:172:43–172:44 | 4520..4521 | try_propagation | parse | [typed-catalog-current.md line 61](typed-catalog-current.md#L61) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:173:9–173:11 | 4531..4533 | if | parse | [typed-catalog-current.md line 62](typed-catalog-current.md#L62) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:176:39–176:40 | 4656..4657 | try_propagation | parse | [typed-catalog-current.md line 63](typed-catalog-current.md#L63) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:176:41–176:42 | 4658..4659 | try_propagation | parse | [typed-catalog-current.md line 64](typed-catalog-current.md#L64) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:177:9–177:12 | 4669..4672 | for_iteration | parse | [typed-catalog-current.md line 65](typed-catalog-current.md#L65) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:177:30–177:31 | 4690..4691 | try_propagation | parse | [typed-catalog-current.md line 66](typed-catalog-current.md#L66) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:179:29–179:30 | 4747..4748 | try_propagation | parse | [typed-catalog-current.md line 67](typed-catalog-current.md#L67) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:188:46–188:47 | 5054..5055 | try_propagation | parse | [typed-catalog-current.md line 70](typed-catalog-current.md#L70) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:189:43–189:44 | 5099..5100 | try_propagation | parse | [typed-catalog-current.md line 71](typed-catalog-current.md#L71) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:190:46–190:47 | 5147..5148 | try_propagation | parse | [typed-catalog-current.md line 72](typed-catalog-current.md#L72) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:193:12–193:52 | 5192..5232 | short_circuit_or | parse | [typed-catalog-current.md line 74](typed-catalog-current.md#L74) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:199:35–199:36 | 5427..5428 | try_propagation | encode | [typed-store-current.md line 34](typed-store-current.md#L34) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:200:9–200:12 | 5438..5441 | for_iteration | encode | [typed-store-current.md line 35](typed-store-current.md#L35) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:201:56–201:57 | 5518..5519 | try_propagation | encode | [typed-store-current.md line 36](typed-store-current.md#L36) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:201:58–201:59 | 5520..5521 | try_propagation | encode | [typed-store-current.md line 37](typed-store-current.md#L37) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:204:19–204:20 | 5565..5566 | try_propagation | encode | [typed-store-current.md line 38](typed-store-current.md#L38) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:205:60–205:61 | 5626..5627 | try_propagation | encode | [typed-store-current.md line 39](typed-store-current.md#L39) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:205:62–205:63 | 5628..5629 | try_propagation | encode | [typed-store-current.md line 40](typed-store-current.md#L40) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:206:57–206:58 | 5686..5687 | try_propagation | encode | [typed-store-current.md line 41](typed-store-current.md#L41) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:206:59–206:60 | 5688..5689 | try_propagation | encode | [typed-store-current.md line 42](typed-store-current.md#L42) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:207:60–207:61 | 5749..5750 | try_propagation | encode | [typed-store-current.md line 43](typed-store-current.md#L43) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:207:62–207:63 | 5751..5752 | try_propagation | encode | [typed-store-current.md line 44](typed-store-current.md#L44) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:208:41–208:42 | 5793..5794 | try_propagation | encode | [typed-store-current.md line 45](typed-store-current.md#L45) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:213:41–213:42 | 5895..5896 | try_propagation | memory | [typed-store-current.md line 46](typed-store-current.md#L46) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:220:72–220:73 | 6134..6135 | try_propagation | create_on | [typed-catalog-current.md line 76](typed-catalog-current.md#L76) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:226:63–226:64 | 6334..6335 | try_propagation | open_on | [typed-store-current.md line 47](typed-store-current.md#L47) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:254:59–254:60 | 7626..7627 | try_propagation | compact_file | [typed-store-current.md line 50](typed-store-current.md#L50) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:260:9–260:11 | 7922..7924 | if | initialize | [typed-store-current.md line 51](typed-store-current.md#L51) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:263:9–263:12 | 8022..8025 | for_iteration | initialize | [typed-store-current.md line 52](typed-store-current.md#L52) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:264:13–264:15 | 8058..8060 | if | initialize | [typed-store-current.md line 53](typed-store-current.md#L53) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:264:38–264:39 | 8083..8084 | try_propagation | initialize | [typed-store-current.md line 54](typed-store-current.md#L54) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:269:60–269:61 | 8275..8276 | try_propagation | initialize | [typed-store-current.md line 55](typed-store-current.md#L55) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:269:62–269:63 | 8277..8278 | try_propagation | initialize | [typed-store-current.md line 56](typed-store-current.md#L56) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:270:20–270:21 | 8299..8300 | try_propagation | initialize | [typed-store-current.md line 57](typed-store-current.md#L57) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:297:43–297:44 | 9281..9282 | try_propagation | compact_to | [typed-store-current.md line 61](typed-store-current.md#L61) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:300:56–300:57 | 9391..9392 | try_propagation | checkpoint | [typed-store-current.md line 62](typed-store-current.md#L62) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:303:34–303:35 | 9481..9482 | try_propagation | history | [typed-store-current.md line 63](typed-store-current.md#L63) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:306:40–306:41 | 9591..9592 | try_propagation | release_checkpoint | [typed-store-current.md line 64](typed-store-current.md#L64) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:321:52–321:53 | 10043..10044 | try_propagation | read_retained | [typed-store-current.md line 65](typed-store-current.md#L65) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:331:39–331:40 | 10400..10401 | try_propagation | write | [typed-store-current.md line 66](typed-store-current.md#L66) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:332:9–332:11 | 10411..10413 | if | write | [typed-store-current.md line 67](typed-store-current.md#L67) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:335:26–335:27 | 10526..10527 | try_propagation | write | [typed-store-current.md line 68](typed-store-current.md#L68) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:512:5–512:7 | 17992..17994 | if | info | [typed-catalog-current.md line 54](typed-catalog-current.md#L54) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:516:63–516:64 | 18223..18224 | try_propagation | info | [typed-catalog-current.md line 55](typed-catalog-current.md#L55) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:517:59–517:60 | 18283..18284 | try_propagation | info | [typed-catalog-current.md line 56](typed-catalog-current.md#L56) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:519:6–519:7 | 18321..18322 | try_propagation | info | [typed-catalog-current.md line 57](typed-catalog-current.md#L57) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:520:5–520:7 | 18328..18330 | if | info | [typed-catalog-current.md line 58](typed-catalog-current.md#L58) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:520:8–520:78 | 18331..18401 | short_circuit_or | info | [typed-catalog-current.md line 59](typed-catalog-current.md#L59) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:531:40–531:41 | 18630..18631 | try_propagation | decode | [typed-store-current.md line 81](typed-store-current.md#L81) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:535:90–535:91 | 18806..18807 | try_propagation | decode | [typed-store-current.md line 82](typed-store-current.md#L82) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:536:41–536:42 | 18849..18850 | try_propagation | decode | [typed-store-current.md line 83](typed-store-current.md#L83) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:550:29–550:30 | 19096..19097 | try_propagation | get | [typed-store-current.md line 84](typed-store-current.md#L84) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:551:47–551:48 | 19145..19146 | try_propagation | get | [typed-store-current.md line 85](typed-store-current.md#L85) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:551:49–551:50 | 19147..19148 | try_propagation | get | [typed-store-current.md line 86](typed-store-current.md#L86) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:560:29–560:30 | 19363..19364 | try_propagation | list | [typed-store-current.md line 87](typed-store-current.md#L87) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:561:48–561:49 | 19413..19414 | try_propagation | list | [typed-store-current.md line 88](typed-store-current.md#L88) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:563:34–563:35 | 19479..19480 | try_propagation | list | [typed-store-current.md line 89](typed-store-current.md#L89) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:564:5–564:8 | 19486..19489 | for_iteration | list | [typed-store-current.md line 90](typed-store-current.md#L90) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:565:50–565:51 | 19562..19563 | try_propagation | list | [typed-store-current.md line 91](typed-store-current.md#L91) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:565:59–565:60 | 19571..19572 | try_propagation | list | [typed-store-current.md line 92](typed-store-current.md#L92) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:580:24–580:29 | 19899..19904 | match | index_key | [typed-store-current.md line 125](typed-store-current.md#L125) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:583:47–583:48 | 20032..20033 | try_propagation | index_key | [typed-store-current.md line 126](typed-store-current.md#L126) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:587:36–587:37 | 20147..20148 | try_propagation | index_key | [typed-store-current.md line 127](typed-store-current.md#L127) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:591:36–591:37 | 20257..20258 | try_propagation | index_key | [typed-store-current.md line 128](typed-store-current.md#L128) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:595:36–595:37 | 20364..20365 | try_propagation | index_key | [typed-store-current.md line 129](typed-store-current.md#L129) |
| I | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:598:40–598:41 | 20460..20461 | try_propagation | index_key | [typed-store-current.md line 130](typed-store-current.md#L130) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:618:90–618:91 | 21099..21100 | try_propagation | record_keys | [typed-lookup-current.md line 39](typed-lookup-current.md#L39) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:619:25–619:26 | 21126..21127 | try_propagation | record_keys | [typed-lookup-current.md line 40](typed-lookup-current.md#L40) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:621:43–621:44 | 21225..21226 | try_propagation | record_keys | [typed-lookup-current.md line 41](typed-lookup-current.md#L41) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:622:5–622:8 | 21232..21235 | for_iteration | record_keys | [typed-lookup-current.md line 42](typed-lookup-current.md#L42) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:623:9–623:11 | 21266..21268 | if | record_keys | [typed-lookup-current.md line 43](typed-lookup-current.md#L43) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:623:12–623:15 | 21269..21272 | pattern_test | record_keys | [typed-lookup-current.md line 44](typed-lookup-current.md#L44) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:623:12–624:92 | 21269..21394 | short_circuit_and | record_keys | [typed-lookup-current.md line 45](typed-lookup-current.md#L45) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:623:44–623:45 | 21301..21302 | try_propagation | record_keys | [typed-lookup-current.md line 46](typed-lookup-current.md#L46) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:624:16–624:19 | 21318..21321 | pattern_test | record_keys | [typed-lookup-current.md line 47](typed-lookup-current.md#L47) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:624:91–624:92 | 21393..21394 | try_propagation | record_keys | [typed-lookup-current.md line 48](typed-lookup-current.md#L48) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:641:41–641:42 | 21807..21808 | try_propagation | index_state | [typed-lookup-current.md line 49](typed-lookup-current.md#L49) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:644:5–644:8 | 21897..21900 | for_iteration | index_state | [typed-lookup-current.md line 50](typed-lookup-current.md#L50) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:644:60–644:61 | 21952..21953 | try_propagation | index_state | [typed-lookup-current.md line 51](typed-lookup-current.md#L51) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:646:38–646:39 | 22015..22016 | try_propagation | index_state | [typed-lookup-current.md line 52](typed-lookup-current.md#L52) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:647:44–647:45 | 22061..22062 | try_propagation | index_state | [typed-lookup-current.md line 53](typed-lookup-current.md#L53) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:648:9–648:12 | 22072..22075 | for_iteration | index_state | [typed-lookup-current.md line 54](typed-lookup-current.md#L54) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:648:68–648:69 | 22131..22132 | try_propagation | index_state | [typed-lookup-current.md line 55](typed-lookup-current.md#L55) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:651:72–651:73 | 22259..22260 | try_propagation | index_state | [typed-lookup-current.md line 56](typed-lookup-current.md#L56) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:656:5–656:8 | 22373..22376 | for_iteration | index_state | [typed-lookup-current.md line 57](typed-lookup-current.md#L57) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:657:9–657:11 | 22415..22417 | if | index_state | [typed-lookup-current.md line 58](typed-lookup-current.md#L58) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:667:5–667:8 | 22934..22937 | for_iteration | index_state | [typed-index-allocator-current.md line 53](typed-index-allocator-current.md#L53) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:667:72–667:73 | 23001..23002 | try_propagation | index_state | [typed-lookup-current.md line 59](typed-lookup-current.md#L59) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:681:5–681:8 | 23408..23411 | for_iteration | index_state | [typed-lookup-current.md line 60](typed-lookup-current.md#L60) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:682:9–682:14 | 23445..23450 | match | index_state | [typed-lookup-current.md line 61](typed-lookup-current.md#L61) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:684:26–684:68 | 23602..23644 | match_guard | index_state | [typed-lookup-current.md line 62](typed-lookup-current.md#L62) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:757:62–757:63 | 26379..26380 | try_propagation | check_indexes | [typed-store-current.md line 93](typed-store-current.md#L93) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:782:9–782:11 | 27292..27294 | if | checked | [typed-store-current.md line 94](typed-store-current.md#L94) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:786:9–786:14 | 27471..27476 | match | checked | [typed-store-current.md line 95](typed-store-current.md#L95) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:792:17–792:19 | 27628..27630 | if | checked | [typed-store-current.md line 96](typed-store-current.md#L96) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:800:67–800:68 | 27948..27949 | try_propagation | check_indexes | [typed-store-current.md line 97](typed-store-current.md#L97) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:806:63–806:64 | 28286..28287 | try_propagation | rebuild_indexes | [typed-lookup-current.md line 81](typed-lookup-current.md#L81) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:808:13–808:16 | 28356..28359 | for_iteration | rebuild_indexes | [typed-lookup-current.md line 82](typed-lookup-current.md#L82) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:809:17–809:19 | 28404..28406 | if | rebuild_indexes | [typed-lookup-current.md line 83](typed-lookup-current.md#L83) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:814:55–814:56 | 28640..28641 | try_propagation | rebuild_indexes | [typed-lookup-current.md line 84](typed-lookup-current.md#L84) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:817:13–817:16 | 28687..28690 | for_iteration | rebuild_indexes | [typed-lookup-current.md line 85](typed-lookup-current.md#L85) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:823:17–823:19 | 29000..29002 | if | rebuild_indexes | [typed-lookup-current.md line 86](typed-lookup-current.md#L86) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:824:69–824:70 | 29095..29096 | try_propagation | rebuild_indexes | [typed-lookup-current.md line 87](typed-lookup-current.md#L87) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:824:71–824:72 | 29097..29098 | try_propagation | rebuild_indexes | [typed-lookup-current.md line 88](typed-lookup-current.md#L88) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:846:56–846:57 | 29944..29945 | try_propagation | insert | [typed-store-current.md line 98](typed-store-current.md#L98) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:850:13–850:15 | 30073..30075 | if | insert | [typed-store-current.md line 99](typed-store-current.md#L99) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:850:51–850:52 | 30111..30112 | try_propagation | insert | [typed-store-current.md line 100](typed-store-current.md#L100) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:850:53–850:54 | 30113..30114 | try_propagation | insert | [typed-store-current.md line 101](typed-store-current.md#L101) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:858:14–858:15 | 30394..30395 | try_propagation | insert | [typed-store-current.md line 102](typed-store-current.md#L102) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:859:82–859:83 | 30478..30479 | try_propagation | insert | [typed-store-current.md line 103](typed-store-current.md#L103) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:859:84–859:85 | 30480..30481 | try_propagation | insert | [typed-store-current.md line 104](typed-store-current.md#L104) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:870:56–870:57 | 30792..30793 | try_propagation | update | [typed-store-current.md line 105](typed-store-current.md#L105) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:871:61–871:62 | 30855..30856 | try_propagation | update | [typed-store-current.md line 106](typed-store-current.md#L106) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:872:63–872:64 | 30919..30920 | try_propagation | update | [typed-store-current.md line 107](typed-store-current.md#L107) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:873:13–873:15 | 30934..30936 | if | update | [typed-store-current.md line 108](typed-store-current.md#L108) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:876:35–876:36 | 31068..31069 | try_propagation | update | [typed-store-current.md line 109](typed-store-current.md#L109) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:877:80–877:81 | 31150..31151 | try_propagation | update | [typed-store-current.md line 110](typed-store-current.md#L110) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:882:56–882:57 | 31336..31337 | try_propagation | delete | [typed-store-current.md line 111](typed-store-current.md#L111) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:894:56–894:57 | 31805..31806 | try_propagation | migrate | [typed-lookup-current.md line 89](typed-lookup-current.md#L89) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:903:14–903:15 | 32102..32103 | try_propagation | migrate | [typed-lookup-current.md line 90](typed-lookup-current.md#L90) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:905:13–905:16 | 32148..32151 | for_iteration | migrate | [typed-lookup-current.md line 91](typed-lookup-current.md#L91) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:905:62–905:63 | 32197..32198 | try_propagation | migrate | [typed-lookup-current.md line 92](typed-lookup-current.md#L92) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:910:42–910:43 | 32381..32382 | try_propagation | migrate | [typed-lookup-current.md line 93](typed-lookup-current.md#L93) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:912:18–912:19 | 32443..32444 | try_propagation | migrate | [typed-lookup-current.md line 94](typed-lookup-current.md#L94) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:939:56–939:57 | 33648..33649 | try_propagation | migrate_ids | [typed-lookup-current.md line 95](typed-lookup-current.md#L95) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:948:14–948:15 | 33945..33946 | try_propagation | migrate_ids | [typed-lookup-current.md line 96](typed-lookup-current.md#L96) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:950:13–950:16 | 33991..33994 | for_iteration | migrate_ids | [typed-migration-recovery-current.md line 61](typed-migration-recovery-current.md#L61) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:952:56–952:57 | 34091..34092 | try_propagation | migrate_ids | [typed-lookup-current.md line 97](typed-lookup-current.md#L97) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:952:58–952:59 | 34093..34094 | try_propagation | migrate_ids | [typed-lookup-current.md line 98](typed-lookup-current.md#L98) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:960:18–960:19 | 34420..34421 | try_propagation | migrate_ids | [typed-lookup-current.md line 99](typed-lookup-current.md#L99) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:973:71–973:72 | 34797..34798 | try_propagation | migrate_record | [typed-store-current.md line 112](typed-store-current.md#L112) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:983:57–983:58 | 35145..35146 | try_propagation | migrate_record | [typed-store-current.md line 113](typed-store-current.md#L113) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:984:10–984:11 | 35157..35158 | try_propagation | migrate_record | [typed-store-current.md line 114](typed-store-current.md#L114) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:998:29–998:30 | 35569..35570 | try_propagation | put_raw | [typed-lookup-current.md line 100](typed-lookup-current.md#L100) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1001:38–1001:39 | 35648..35649 | try_propagation | put_raw | [typed-lookup-current.md line 101](typed-lookup-current.md#L101) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1003:25–1003:26 | 35711..35712 | try_propagation | put_raw | [typed-lookup-current.md line 102](typed-lookup-current.md#L102) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1007:25–1007:26 | 35834..35835 | try_propagation | put_raw | [typed-lookup-current.md line 103](typed-lookup-current.md#L103) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1009:51–1009:52 | 35958..35959 | try_propagation | put_raw | [typed-lookup-current.md line 104](typed-lookup-current.md#L104) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1011:9–1011:12 | 36023..36026 | for_iteration | put_raw | [typed-lookup-current.md line 105](typed-lookup-current.md#L105) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1012:41–1012:42 | 36091..36092 | try_propagation | put_raw | [typed-lookup-current.md line 106](typed-lookup-current.md#L106) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1016:9–1016:12 | 36223..36226 | for_iteration | put_raw | [typed-lookup-current.md line 107](typed-lookup-current.md#L107) |
| C | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1017:16–1017:19 | 36270..36273 | pattern_test | put_raw | [typed-index-allocator-current.md line 54](typed-index-allocator-current.md#L54) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1017:62–1017:63 | 36316..36317 | try_propagation | put_raw | [typed-lookup-current.md line 108](typed-lookup-current.md#L108) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1027:9–1027:12 | 36696..36699 | for_iteration | put_raw | [typed-lookup-current.md line 109](typed-lookup-current.md#L109) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1032:9–1032:12 | 36860..36863 | for_iteration | put_raw | [typed-lookup-current.md line 110](typed-lookup-current.md#L110) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1034:70–1034:71 | 37014..37015 | try_propagation | put_raw | [typed-lookup-current.md line 111](typed-lookup-current.md#L111) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1041:29–1041:30 | 37250..37251 | try_propagation | remove_raw | [typed-store-current.md line 115](typed-store-current.md#L115) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1042:9–1042:12 | 37261..37264 | let_else | remove_raw | [typed-store-current.md line 116](typed-store-current.md#L116) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1042:57–1042:58 | 37309..37310 | try_propagation | remove_raw | [typed-store-current.md line 117](typed-store-current.md#L117) |
| E | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1045:9–1045:12 | 37367..37370 | for_iteration | remove_raw | [typed-store-current.md line 118](typed-store-current.md#L118) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1045:71–1045:72 | 37429..37430 | try_propagation | remove_raw | [typed-store-current.md line 119](typed-store-current.md#L119) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1045:73–1045:74 | 37431..37432 | try_propagation | remove_raw | [typed-store-current.md line 120](typed-store-current.md#L120) |
| P | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1047:13–1047:15 | 37505..37507 | if | remove_raw | [typed-store-current.md line 121](typed-store-current.md#L121) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1047:42–1047:43 | 37534..37535 | try_propagation | remove_raw | [typed-store-current.md line 122](typed-store-current.md#L122) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1050:42–1050:43 | 37689..37690 | try_propagation | remove_raw | [typed-store-current.md line 123](typed-store-current.md#L123) |
| D | weekend-db-typed::weekend_db_typed | crates/weekend-db-typed/src/store.rs:1052:44–1052:45 | 37745..37746 | try_propagation | remove_raw | [typed-store-current.md line 124](typed-store-current.md#L124) |
| C | weekend-db::weekend_db | src/crdt.rs:53:12–54:36 | 1464..1526 | short_circuit_or | validate | [crdt.md line 219](crdt.md#L219) |
| C | weekend-db::weekend_db | src/crdt.rs:53:12–55:41 | 1464..1567 | short_circuit_or | validate | [crdt.md line 220](crdt.md#L220) |
| E | weekend-db::weekend_db | src/crdt.rs:91:9–91:12 | 2405..2408 | for_iteration | join | [crdt.md line 245](crdt.md#L245) |
| P | weekend-db::weekend_db | src/crdt.rs:97:9–97:11 | 2608..2610 | if | increment | [crdt.md line 246](crdt.md#L246) |
| D | weekend-db::weekend_db | src/crdt.rs:103:33–103:34 | 2827..2828 | try_propagation | increment | [crdt.md line 247](crdt.md#L247) |
| P | weekend-db::weekend_db | src/crdt.rs:119:9–119:11 | 3331..3333 | if | from_le_bytes | [crdt.md line 248](crdt.md#L248) |
| D | weekend-db::weekend_db | src/crdt.rs:142:71–142:72 | 4102..4103 | try_propagation | insert | [crdt.md line 250](crdt.md#L250) |
| D | weekend-db::weekend_db | src/crdt.rs:223:57–223:58 | 7092..7093 | try_propagation | decode | [crdt.md line 252](crdt.md#L252) |
| D | weekend-db::weekend_db | src/crdt.rs:248:73–248:74 | 7777..7778 | try_propagation | decode | [crdt.md line 254](crdt.md#L254) |
| D | weekend-db::weekend_db | src/crdt.rs:284:50–284:51 | 8913..8914 | try_propagation | encode | [crdt.md line 255](crdt.md#L255) |
| P | weekend-db::weekend_db | src/crdt.rs:285:9–285:11 | 8924..8926 | if | encode | [crdt.md line 256](crdt.md#L256) |
| D | weekend-db::weekend_db | src/crdt.rs:285:39–285:40 | 8954..8955 | try_propagation | encode | [crdt.md line 257](crdt.md#L257) |
| D | weekend-db::weekend_db | src/crdt.rs:332:56–332:57 | 10511..10512 | try_propagation | write | [crdt.md line 186](crdt.md#L186) |
| D | weekend-db::weekend_db | src/crdt.rs:356:38–356:39 | 11224..11225 | try_propagation | enroll | [crdt.md line 189](crdt.md#L189) |
| D | weekend-db::weekend_db | src/crdt.rs:364:57–364:58 | 11478..11479 | try_propagation | enroll | [crdt.md line 190](crdt.md#L190) |
| D | weekend-db::weekend_db | src/crdt.rs:364:59–364:60 | 11480..11481 | try_propagation | enroll | [crdt.md line 191](crdt.md#L191) |
| D | weekend-db::weekend_db | src/crdt.rs:365:20–365:21 | 11502..11503 | try_propagation | enroll | [crdt.md line 192](crdt.md#L192) |
| D | weekend-db::weekend_db | src/crdt.rs:409:35–409:36 | 12571..12572 | try_propagation | read_at | [crdt.md line 198](crdt.md#L198) |
| D | weekend-db::weekend_db | src/crdt.rs:413:63–413:64 | 12721..12722 | try_propagation | state_at | [crdt.md line 199](crdt.md#L199) |
| D | weekend-db::weekend_db | src/crdt.rs:417:49–417:50 | 12849..12850 | try_propagation | local_state | [crdt.md line 200](crdt.md#L200) |
| D | weekend-db::weekend_db | src/crdt.rs:418:84–418:85 | 12935..12936 | try_propagation | local_state | [crdt.md line 201](crdt.md#L201) |
| D | weekend-db::weekend_db | src/crdt.rs:418:86–418:87 | 12937..12938 | try_propagation | local_state | [crdt.md line 202](crdt.md#L202) |
| D | weekend-db::weekend_db | src/crdt.rs:427:56–427:57 | 13214..13215 | try_propagation | value | [crdt.md line 205](crdt.md#L205) |
| P | weekend-db::weekend_db | src/crdt.rs:439:9–439:11 | 13554..13556 | if | require_healthy | [crdt.md line 208](crdt.md#L208) |
| D | weekend-db::weekend_db | src/crdt.rs:448:31–448:32 | 13936..13937 | try_propagation | update | [crdt.md line 209](crdt.md#L209) |
| D | weekend-db::weekend_db | src/crdt.rs:450:73–450:74 | 14049..14050 | try_propagation | update | [crdt.md line 210](crdt.md#L210) |
| D | weekend-db::weekend_db | src/crdt.rs:450:75–450:76 | 14051..14052 | try_propagation | update | [crdt.md line 211](crdt.md#L211) |
| D | weekend-db::weekend_db | src/crdt.rs:452:45–452:46 | 14136..14137 | try_propagation | update | [crdt.md line 212](crdt.md#L212) |
| D | weekend-db::weekend_db | src/crdt.rs:453:55–453:56 | 14193..14194 | try_propagation | update | [crdt.md line 213](crdt.md#L213) |
| D | weekend-db::weekend_db | src/crdt.rs:454:59–454:60 | 14254..14255 | try_propagation | update | [crdt.md line 214](crdt.md#L214) |
| D | weekend-db::weekend_db | src/crdt.rs:454:61–454:62 | 14256..14257 | try_propagation | update | [crdt.md line 215](crdt.md#L215) |
| D | weekend-db::weekend_db | src/crdt.rs:459:56–459:57 | 14412..14413 | try_propagation | check_local_edit | [crdt.md line 216](crdt.md#L216) |
| D | weekend-db::weekend_db | src/crdt.rs:475:31–475:32 | 14968..14969 | try_propagation | push_authenticated | [crdt.md line 222](crdt.md#L222) |
| D | weekend-db::weekend_db | src/crdt.rs:476:57–476:58 | 15027..15028 | try_propagation | push_authenticated | [crdt.md line 223](crdt.md#L223) |
| D | weekend-db::weekend_db | src/crdt.rs:477:36–477:37 | 15065..15066 | try_propagation | push_authenticated | [crdt.md line 224](crdt.md#L224) |
| D | weekend-db::weekend_db | src/crdt.rs:478:45–478:46 | 15112..15113 | try_propagation | push_authenticated | [crdt.md line 225](crdt.md#L225) |
| D | weekend-db::weekend_db | src/crdt.rs:479:65–479:66 | 15179..15180 | try_propagation | push_authenticated | [crdt.md line 226](crdt.md#L226) |
| D | weekend-db::weekend_db | src/crdt.rs:490:45–490:46 | 15615..15616 | try_propagation | serve_authenticated | [crdt.md line 229](crdt.md#L229) |
| D | weekend-db::weekend_db | src/crdt.rs:491:31–491:32 | 15648..15649 | try_propagation | serve_authenticated | [crdt.md line 230](crdt.md#L230) |
| D | weekend-db::weekend_db | src/crdt.rs:493:73–493:74 | 15761..15762 | try_propagation | serve_authenticated | [crdt.md line 231](crdt.md#L231) |
| D | weekend-db::weekend_db | src/crdt.rs:493:75–493:76 | 15763..15764 | try_propagation | serve_authenticated | [crdt.md line 232](crdt.md#L232) |
| D | weekend-db::weekend_db | src/crdt.rs:503:63–503:64 | 16203..16204 | try_propagation | serve_authenticated | [crdt.md line 238](crdt.md#L238) |
| D | weekend-db::weekend_db | src/crdt.rs:503:65–503:66 | 16205..16206 | try_propagation | serve_authenticated | [crdt.md line 239](crdt.md#L239) |
| D | weekend-db::weekend_db | src/crdt.rs:504:24–504:25 | 16231..16232 | try_propagation | serve_authenticated | [crdt.md line 240](crdt.md#L240) |
| D | weekend-db::weekend_db | src/crdt.rs:540:36–540:37 | 17299..17300 | try_propagation | count_at | [crdt.md line 241](crdt.md#L241) |
| D | weekend-db::weekend_db | src/crdt.rs:553:54–553:55 | 17921..17922 | try_propagation | push_authenticated | [crdt.md line 243](crdt.md#L243) |
| C | weekend-db::weekend_db | src/engine.rs:137:9–137:11 | 3388..3390 | if | publish | [published-directory.md line 20](published-directory.md#L20) |
| I | weekend-db::weekend_db | src/engine.rs:886:37–886:38 | 31403..31404 | try_propagation | assign | [draft-application-outcomes.md line 39](draft-application-outcomes.md#L39) |
| E | weekend-db::weekend_db | src/engine/pages.rs:12:9–12:14 | 310..315 | match | revision | [engine-page-read-and-revision.md line 21](engine-page-read-and-revision.md#L21) |
| E | weekend-db::weekend_db | src/engine/pages.rs:18:9–18:14 | 541..546 | match | find | [engine-page-read-and-revision.md line 25](engine-page-read-and-revision.md#L25) |
| E | weekend-db::weekend_db | src/engine/pages.rs:81:9–81:14 | 2205..2210 | match | revision | [engine-page-read-and-revision.md line 18](engine-page-read-and-revision.md#L18) |
| E | weekend-db::weekend_db | src/engine/pages.rs:88:9–88:14 | 2445..2450 | match | load | [engine-page-read-and-revision.md line 19](engine-page-read-and-revision.md#L19) |
| E | weekend-db::weekend_db | src/engine/pages.rs:103:9–103:12 | 2968..2971 | let_else | row | [engine-page-read-and-revision.md line 20](engine-page-read-and-revision.md#L20) |
| E | weekend-db::weekend_db | src/engine/pages.rs:129:9–129:11 | 3909..3911 | if | edit | [engine-page-read-and-revision.md line 22](engine-page-read-and-revision.md#L22) |
| C | weekend-db::weekend_db | src/engine/pages.rs:129:12–129:15 | 3912..3915 | pattern_test | edit | [engine-page-read-and-revision.md line 23](engine-page-read-and-revision.md#L23) |
| E | weekend-db::weekend_db | src/engine/pages.rs:148:13–148:15 | 4680..4682 | if | edit | [engine-page-read-and-revision.md line 24](engine-page-read-and-revision.md#L24) |
| E | weekend-db::weekend_db | src/engine/pages.rs:222:17–222:19 | 7474..7476 | if | visit_values | [engine-page-read-and-revision.md line 26](engine-page-read-and-revision.md#L26) |
| C | weekend-db::weekend_db | src/engine/pages.rs:222:20–223:38 | 7477..7541 | short_circuit_and | visit_values | [engine-page-read-and-revision.md line 27](engine-page-read-and-revision.md#L27) |
| D | weekend-db::weekend_db | src/engine/pages.rs:292:68–292:69 | 9810..9811 | try_propagation | put_blob | [storage-length-width.md line 34](storage-length-width.md#L34) |
| I | weekend-db::weekend_db | src/engine/pages.rs:318:40–318:41 | 10923..10924 | try_propagation | put_blob | [engine-page-read-and-revision.md line 15](engine-page-read-and-revision.md#L15) |
| E | weekend-db::weekend_db | src/engine/pages.rs:352:9–352:11 | 11953..11955 | if | copy_blob | [engine-page-read-and-revision.md line 16](engine-page-read-and-revision.md#L16) |
| C | weekend-db::weekend_db | src/engine/pages.rs:352:12–353:56 | 11956..12033 | short_circuit_and | copy_blob | [engine-page-read-and-revision.md line 17](engine-page-read-and-revision.md#L17) |
| E | weekend-db::weekend_db | src/ffi.rs:262:70–262:71 | 8598..8599 | try_propagation | path | [windows-ffi-path.md line 21](windows-ffi-path.md#L21) |
| E | weekend-db::weekend_db | src/memory.rs:154:9–154:14 | 5493..5498 | match | as_allocator | [provider-ownership-current.md line 64](provider-ownership-current.md#L64) |
| C | weekend-db::weekend_db | src/memory.rs:164:12–164:15 | 5793..5796 | pattern_test | clone | [provider-ownership-current.md line 65](provider-ownership-current.md#L65) |
| E | weekend-db::weekend_db | src/memory.rs:173:9–173:11 | 5982..5984 | if | drop | [provider-ownership-current.md line 66](provider-ownership-current.md#L66) |
| C | weekend-db::weekend_db | src/memory.rs:173:12–173:15 | 5985..5988 | pattern_test | drop | [provider-ownership-current.md line 67](provider-ownership-current.md#L67) |
| C | weekend-db::weekend_db | src/memory.rs:173:12–174:60 | 5985..6069 | short_circuit_and | drop | [provider-ownership-current.md line 68](provider-ownership-current.md#L68) |
| I | weekend-db::weekend_db | src/memory.rs:672:9–672:11 | 22219..22221 | if | copy_external | [value-input-invariants.md line 30](value-input-invariants.md#L30) |
| I | weekend-db::weekend_db | src/storage/codec.rs:424:9–424:14 | 14218..14223 | match | make_mut | [v2-scratch-current.md line 32](v2-scratch-current.md#L32) |
| I | weekend-db::weekend_db | src/storage/codec.rs:688:33–688:34 | 22889..22890 | try_propagation | object_with_crc | [v2-scratch-current.md line 35](v2-scratch-current.md#L35) |
| I | weekend-db::weekend_db | src/storage/codec.rs:741:67–741:68 | 24869..24870 | try_propagation | value | [v2-scratch-current.md line 36](v2-scratch-current.md#L36) |
| I | weekend-db::weekend_db | src/storage/codec.rs:742:56–742:57 | 24930..24931 | try_propagation | value | [v2-scratch-current.md line 37](v2-scratch-current.md#L37) |
| I | weekend-db::weekend_db | src/storage/codec.rs:743:57–743:58 | 24998..24999 | try_propagation | value | [v2-scratch-current.md line 38](v2-scratch-current.md#L38) |
| I | weekend-db::weekend_db | src/storage/codec.rs:744:54–744:55 | 25056..25057 | try_propagation | value | [v2-scratch-current.md line 39](v2-scratch-current.md#L39) |
| I | weekend-db::weekend_db | src/storage/codec.rs:745:56–745:57 | 25126..25127 | try_propagation | value | [v2-scratch-current.md line 40](v2-scratch-current.md#L40) |
| I | weekend-db::weekend_db | src/storage/codec.rs:756:40–756:41 | 25570..25571 | try_propagation | value | [v2-scratch-current.md line 41](v2-scratch-current.md#L41) |
| I | weekend-db::weekend_db | src/storage/codec.rs:757:40–757:41 | 25621..25622 | try_propagation | value | [v2-scratch-current.md line 42](v2-scratch-current.md#L42) |
| I | weekend-db::weekend_db | src/storage/codec.rs:758:63–758:64 | 25687..25688 | try_propagation | value | [v2-scratch-current.md line 43](v2-scratch-current.md#L43) |
| I | weekend-db::weekend_db | src/storage/codec.rs:847:15–847:16 | 29204..29205 | try_propagation | data | [v2-scratch-current.md line 44](v2-scratch-current.md#L44) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1048:73–1048:74 | 35501..35502 | try_propagation | count | [v2-scratch-current.md line 45](v2-scratch-current.md#L45) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1177:91–1177:92 | 39499..39500 | try_propagation | object | [v2-scratch-current.md line 46](v2-scratch-current.md#L46) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:9–1199:11 | 40401..40403 | if | object | [v2-scratch-current.md line 47](v2-scratch-current.md#L47) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:12–1199:66 | 40404..40458 | short_circuit_and | object | [v2-scratch-current.md line 48](v2-scratch-current.md#L48) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1199:12–1206:47 | 40404..40722 | short_circuit_or | object | [v2-scratch-current.md line 49](v2-scratch-current.md#L49) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1200:17–1206:46 | 40475..40721 | short_circuit_and | object | [v2-scratch-current.md line 50](v2-scratch-current.md#L50) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1204:43–1204:44 | 40646..40647 | try_propagation | object | [v2-scratch-current.md line 51](v2-scratch-current.md#L51) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1226:9–1226:11 | 41611..41613 | if | object | [v2-scratch-current.md line 52](v2-scratch-current.md#L52) |
| C | weekend-db::weekend_db | src/storage/codec.rs:1226:12–1226:90 | 41614..41692 | short_circuit_and | object | [v2-scratch-current.md line 53](v2-scratch-current.md#L53) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1290:39–1290:40 | 44491..44492 | try_propagation | object | [v2-scratch-current.md line 54](v2-scratch-current.md#L54) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1320:13–1320:15 | 45629..45631 | if | value_inner | [v2-scratch-current.md line 55](v2-scratch-current.md#L55) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1351:24–1351:26 | 46931..46933 | if | verify_shape | [v2-scratch-current.md line 56](v2-scratch-current.md#L56) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1376:73–1376:74 | 47905..47906 | try_propagation | verify_shape | [v2-scratch-current.md line 57](v2-scratch-current.md#L57) |
| I | weekend-db::weekend_db | src/storage/codec.rs:1733:25–1733:26 | 60930..60931 | try_propagation | recover_after_header | [v2-scratch-current.md line 58](v2-scratch-current.md#L58) |
| D | weekend-db::weekend_db | src/storage/codec.rs:1734:69–1734:70 | 61001..61002 | try_propagation | recover_after_header | [v2-scratch-current.md line 59](v2-scratch-current.md#L59) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:33:54–33:55 | 1018..1019 | try_propagation | encode_value | [encoder-value-invariants.md line 47](encoder-value-invariants.md#L47) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:34:42–34:43 | 1065..1066 | try_propagation | encode_value | [encoder-value-invariants.md line 48](encoder-value-invariants.md#L48) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:35:43–35:44 | 1118..1119 | try_propagation | encode_value | [encoder-value-invariants.md line 49](encoder-value-invariants.md#L49) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:36:40–36:41 | 1161..1162 | try_propagation | encode_value | [encoder-value-invariants.md line 50](encoder-value-invariants.md#L50) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:37:50–37:51 | 1224..1225 | try_propagation | encode_value | [encoder-value-invariants.md line 51](encoder-value-invariants.md#L51) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:48:28–48:29 | 1560..1561 | try_propagation | encode_value | [encoder-value-invariants.md line 52](encoder-value-invariants.md#L52) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:49:32–49:33 | 1596..1597 | try_propagation | encode_value | [encoder-value-invariants.md line 53](encoder-value-invariants.md#L53) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:50:47–50:48 | 1646..1647 | try_propagation | encode_value | [encoder-value-invariants.md line 54](encoder-value-invariants.md#L54) |
| E | weekend-db::weekend_db | src/storage/codec/packed.rs:351:13–351:15 | 10583..10585 | if | packed_leaf | [packed-descriptor-recovery.md line 15](packed-descriptor-recovery.md#L15) |
| C | weekend-db::weekend_db | src/storage/codec/packed.rs:351:16–351:19 | 10586..10589 | pattern_test | packed_leaf | [packed-descriptor-recovery.md line 16](packed-descriptor-recovery.md#L16) |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:447:17–447:19 | 13941..13943 | if | packed_collection | [packed-descriptor-recovery.md line 17](packed-descriptor-recovery.md#L17) |
| E | weekend-db::weekend_db | src/storage/codec/packed.rs:465:40–465:42 | 14821..14823 | if | packed_collection | [packed-descriptor-recovery.md line 18](packed-descriptor-recovery.md#L18) |
| C | weekend-db::weekend_db | src/storage/codec/packed.rs:465:43–465:46 | 14824..14827 | pattern_test | packed_collection | [packed-descriptor-recovery.md line 19](packed-descriptor-recovery.md#L19) |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:43:70–43:71 | 1414..1415 | try_propagation | read | [storage-length-width.md line 38](storage-length-width.md#L38) |
| I | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:48:39–48:40 | 1612..1613 | try_propagation | read | [storage-length-width.md line 39](storage-length-width.md#L39) |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:51:35–51:36 | 1690..1691 | try_propagation | read | [storage-length-width.md line 40](storage-length-width.md#L40) |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:75:70–75:71 | 2667..2668 | try_propagation | verify_blob | [storage-length-width.md line 41](storage-length-width.md#L41) |
| D | weekend-db::weekend_db | src/storage/codec/packed/blob.rs:202:73–202:74 | 6987..6988 | try_propagation | visit | [storage-length-width.md line 42](storage-length-width.md#L42) |
| E | weekend-db::weekend_db | src/storage/file.rs:36:9–36:14 | 1178..1183 | match | retry | [v2-scratch-current.md line 62](v2-scratch-current.md#L62) |
| E | weekend-db::weekend_db | src/storage/file.rs:122:9–122:11 | 3985..3987 | if | drop | [v2-scratch-current.md line 70](v2-scratch-current.md#L70) |
| C | weekend-db::weekend_db | src/storage/file.rs:148:12–148:15 | 4687..4690 | pattern_test | lock | [v2-scratch-current.md line 71](v2-scratch-current.md#L71) |
| I | weekend-db::weekend_db | src/storage/file.rs:216:77–216:78 | 6921..6922 | try_propagation | new_in | [v2-scratch-current.md line 72](v2-scratch-current.md#L72) |
| E | weekend-db::weekend_db | src/storage/file.rs:230:17–230:19 | 7592..7594 | if | new_in | [v2-scratch-current.md line 73](v2-scratch-current.md#L73) |
| E | weekend-db::weekend_db | src/storage/file.rs:282:37–282:38 | 9446..9447 | try_propagation | acquire_open_lease | [v2-scratch-current.md line 74](v2-scratch-current.md#L74) |
| E | weekend-db::weekend_db | src/storage/file.rs:290:22–290:27 | 9865..9870 | match | check_lease | [v2-scratch-current.md line 75](v2-scratch-current.md#L75) |
| E | weekend-db::weekend_db | src/storage/file.rs:318:17–318:19 | 10830..10832 | if | open_flags | [v2-scratch-current.md line 60](v2-scratch-current.md#L60) |
| E | weekend-db::weekend_db | src/storage/file.rs:348:9–348:12 | 11775..11778 | for_iteration | scratch | [v2-scratch-current.md line 61](v2-scratch-current.md#L61) |
| E | weekend-db::weekend_db | src/storage/file.rs:349:13–349:16 | 11818..11821 | for_iteration | scratch | [v2-scratch-current.md line 63](v2-scratch-current.md#L63) |
| E | weekend-db::weekend_db | src/storage/file.rs:414:9–414:11 | 13733..13735 | if | event | [v2-scratch-current.md line 64](v2-scratch-current.md#L64) |
| C | weekend-db::weekend_db | src/storage/file.rs:414:12–414:15 | 13736..13739 | pattern_test | event | [v2-scratch-current.md line 65](v2-scratch-current.md#L65) |
| E | weekend-db::weekend_db | src/storage/file.rs:541:46–541:47 | 17878..17879 | try_propagation | migrate_file_with_hook | [v2-scratch-current.md line 66](v2-scratch-current.md#L66) |
| E | weekend-db::weekend_db | src/storage/file.rs:544:71–544:72 | 18032..18033 | try_propagation | migrate_file_with_hook | [v2-scratch-current.md line 67](v2-scratch-current.md#L67) |
| E | weekend-db::weekend_db | src/storage/file.rs:556:29–556:30 | 18406..18407 | try_propagation | migrate_file | [v2-scratch-current.md line 68](v2-scratch-current.md#L68) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:91:69–91:70 | 2515..2516 | try_propagation | new | [native-logical-publication.md line 22](native-logical-publication.md#L22) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:126:65–126:66 | 3794..3795 | try_propagation | publish | [native-logical-publication.md line 36](native-logical-publication.md#L36) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:130:31–130:32 | 3906..3907 | try_propagation | publish | [native-logical-publication.md line 37](native-logical-publication.md#L37) |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:131:60–131:61 | 3967..3968 | try_propagation | publish | [windows-native-import-paths.md line 44](windows-native-import-paths.md#L44) |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:134:9–134:11 | 4094..4096 | if | publish | [windows-native-import-paths.md line 45](windows-native-import-paths.md#L45) |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:140:28–140:29 | 4231..4232 | try_propagation | publish | [windows-native-import-paths.md line 46](windows-native-import-paths.md#L46) |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:141:33–141:34 | 4266..4267 | try_propagation | publish | [windows-native-import-paths.md line 47](windows-native-import-paths.md#L47) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:143:5–143:7 | 4343..4345 | if | publish | [windows-native-import-paths.md line 48](windows-native-import-paths.md#L48) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:187:91–187:92 | 5726..5727 | try_propagation | import_logical_stream | [windows-logical-path-refusals.md line 13](windows-logical-path-refusals.md#L13) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:189:58–189:59 | 5839..5840 | try_propagation | import_logical_stream | [windows-logical-path-refusals.md line 14](windows-logical-path-refusals.md#L14) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:190:10–190:11 | 5865..5866 | try_propagation | import_logical_stream | [windows-logical-path-refusals.md line 15](windows-logical-path-refusals.md#L15) |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:247:10–247:11 | 7614..7615 | try_propagation | import_logical_stream | [native-logical-publication.md line 21](native-logical-publication.md#L21) |
| E | weekend-db::weekend_db | src/storage/macos.rs:33:5–33:10 | 1227..1232 | match | os_error | [macos-primitives-current.md line 41](macos-primitives-current.md#L41) |
| E | weekend-db::weekend_db | src/storage/macos.rs:57:5–57:8 | 1930..1933 | for_iteration | identity_with | [macos-primitives-current.md line 43](macos-primitives-current.md#L43) |
