# R1 service decisions and model expansion

The 56 remaining runtime records at `d2d70928` covered Study (29),
the snapshot CLI (15), the coordinator (4) and Model expansion (8).
The [scope manifest](current-scope.json) binds 28 named controls and
their input tables. One short-circuit record overlaps its guard. The
other 27 records below document the individual execution witnesses,
overlaps, invariants and delegated errors. E records execution, C
identifies another representation of a reviewed decision, I documents
an invariant and D limits the claim to delegated propagation. None of
these categories implies compiler-measured MC/DC.

The 33 cases under `r1-service-review-` include a field-iteration check.
The inventory has no loop-control category for that case, so its row
retains the execution-only disposition. The final 21 revalidated rows
carry forward the same decision under a changed file hash. For those
rows we compared the target, configuration, kind, owner, alternatives,
Boolean structure, decision bytes and individual condition text against
the preceding review. The Study command dispatcher now has its own
application-target mutations. The standalone target keeps its own pins.

## Study peer

The worker test holds unfinished threads on distinct channels and
observes the other handles finish before sampling. The stop request,
receiver and sender each change the result relative to the first row.
Inputs to the right of a true operand are masked by short-circuiting.

| Stop requested | Receiver finished | Sender finished | Sync stopped |
| --- | --- | --- | --- |
| false | false | false | false |
| true | false | false | true |
| false | true | false | true |
| false | false | true | true |

An enrolled file starts at revision 2. Practice commits revision 3 and
seven minutes both online and offline. The output test reopens that
file even after an injected broken pipe. A refused status reply leaves
revision 2. A refused local commit reply preserves revision 3.

| Stopped | Local commit reply | Append stopped label |
| --- | --- | --- |
| true | true | yes |
| false | true | no |
| true | false | no |

Peer, incoming and push commands report the offline state when stopped.
Reads and edits still run. The command tests cover nonnumeric input at
each position, both missing-row reads, invalid practice duration,
out-of-range lesson and exhausted register updates. Separate replicas
exhaust the goal and limit independently. Failed edits must preserve
both the stored state and revision.

## Snapshot follower

The command parser rejects an invalid limits profile before dispatch.
A single trailing report flag preserves the preceding options. An
unknown or repeated flag fails parsing. The operator-limits process
test exercises the same path with a real transfer and reopen.

| Sample or exchange | Observable effect |
| --- | --- |
| Status unavailable | Report unavailable and preserve the prior revision and timestamp |
| No new error | Keep the last exchange error |
| New error | Replace the previous error even if status cannot be sampled |
| First receipt or greater revision | Record the advance |
| Equal revision | Preserve the prior advance time |
| Recovery required without a receipt | Display no durable revision |
| Notices disabled or enabled | Zero samples or one startup sample plus one per exchange |
| Exchange refused, progress readable | Continue to the next channel |
| Progress lost | Return the original recovery error before another exchange |

The controlled channel sequence runs with notices off and on. It
processes a refusal, a successful retry and loss of progress. The
fourth exchange must never run. The authoritative progress check
remains inside the replication diagnostic boundary. An operator
sample cannot acknowledge a primary commit or replace a durable
follower receipt.

## Coordinator and derive macros

At capacity an identified write returns the limit error, a retry of the
first request still returns the original receipt, and neither advances
the revision. Connection errors include a drop count starting at one.
The native Windows coordinator oracle keeps its existing 32 scenarios.
Its source pin now includes the extracted formatting helper. Native
Windows execution remains a separate check.

The Model test uses two fields. The last field supplies an implicit
default, an explicit integer or a missing expression after the equals
sign. The first two must each emit the expected value twice, once in
the schema and once in the decoder. The last must fail expansion.

| Source | SHA-256 |
| --- | --- |
| `apps/study-peer/src/native.rs` | `89e3100c4d654285f2859e3960653620f506454e6bad91c473160efd3c247d75` |
| `apps/study-peer/src/native/protocol.rs` | `78dbf484dab58555b5a066b5c1cfef3df5b8f3970d651d656c8a4579a4fc11e9` |
| `apps/weekend-replicate/src/native.rs` | `0d2ee121cf7f10526789ec5ac1d21c5ae59928c0bac4a5ebeb4a86b9efa3447a` |
| `apps/weekend-replicate/src/native/admission.rs` | `777534742805fad1940ab3a5b964a448c98a311270cf753be44d1a8320445c98` |
| `apps/write-coordinator/src/native/protocol.rs` | `3eae2be3c756df906a9d947efdb5d1a1a5214accaa6f5e6d9136b0d31c2ec105` |
| `apps/write-coordinator/src/native/service.rs` | `bb18e7d1163ff13a533ca632d2fbcd881c7b42d1126c1abd06ed0d16ef6d198a` |
| `crates/weekend-db-macros/src/model.rs` | `eda445d9f33ed95e5fa60ff06d2a4029242a927119bedda2c337aaa02f2b1447` |

## Individual dispositions

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| D | study-peer::study-peer | apps/study-peer/src/native.rs:293:7–293:8 | 9786..9787 | try_propagation | run_with_listener_ops | [study-listener-current.md line 42](study-listener-current.md#L42) |
| D | study-peer::study-peer | apps/study-peer/src/native.rs:339:87–339:88 | 11698..11699 | try_propagation | run_with_listener_ops | [study-listener-current.md line 32](study-listener-current.md#L32) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:343:17–343:20 | 11828..11831 | for_iteration | run_with_listener_ops | [study-listener-current.md line 33](study-listener-current.md#L33) |
| C | study-peer::study-peer | apps/study-peer/src/native.rs:347:24–347:27 | 12073..12076 | pattern_test | run_with_listener_ops | Same optional status as the decision to write an offline reply. |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:351:21–351:26 | 12261..12266 | match | run_with_listener_ops | [study-listener-current.md line 34](study-listener-current.md#L34) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:363:33–363:38 | 12882..12887 | match | run_with_listener_ops | [study-listener-current.md line 35](study-listener-current.md#L35) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:398:30–398:35 | 14856..14861 | match | run_with_listener_ops | Interactive tests exercise labelled commits, plain replies and both structured and plain errors. |
| C | study-peer::study-peer | apps/study-peer/src/native.rs:423:5–423:50 | 15931..15976 | short_circuit_or | sync_stopped | First two operands of the three-input stop table. Rows one through three isolate both inputs. |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:427:5–427:10 | 16085..16090 | match | offline_status | The failed-worker test covers the three offline command families and local fallthrough. |
| E | study-peer::study-peer | apps/study-peer/src/native/protocol.rs:53:20–53:25 | 1579..1584 | match | command | The enrollment and rollback tests exercise components, show, practice, edit and unknown input. |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:198:44–198:49 | 7943..7948 | match | main | The profile and status test uses absent, trailing, unknown and repeated flags. |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:207:51–207:52 | 8465..8466 | try_propagation | main | [logical-format-and-replication-admission.md line 29](logical-format-and-replication-admission.md#L29) |
| I | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native.rs:288:87–288:88 | 11310..11311 | try_propagation | main | [logical-format-and-replication-admission.md line 27](logical-format-and-replication-admission.md#L27) |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:52:12–52:15 | 1396..1399 | pattern_test | sample | Same optional error as the last-error update guard. |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:110:8–110:11 | 3672..3675 | pattern_test | process_channels | Same optional reporter as the startup guard. |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:113:5–113:8 | 3744..3747 | for_iteration | process_channels | A rejected exchange, retry and progress failure consume three channels. A fourth remains unprocessed. The operator-limits process test drains a bounded server. |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:115:12–115:15 | 3838..3841 | pattern_test | process_channels | Same optional reporter as the per-exchange guard. |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/protocol.rs:119:8–119:11 | 4045..4048 | pattern_test | submit_identified | [coordinator-legacy-boundaries-current.md line 66](coordinator-legacy-boundaries-current.md#L66) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:85:65–85:70 | 2469..2474 | match | serve_with | A rejected exchange, retry and progress failure consume three channels. A fourth remains unprocessed. The operator-limits process test drains a bounded server. |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:27:5–27:8 | 887..890 | for_iteration | expand | [model-derive-current.md line 55](model-derive-current.md#L55) |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:43:21–43:24 | 1696..1699 | for_iteration | expand | [model-derive-current.md line 56](model-derive-current.md#L56) |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:71:18–71:23 | 2848..2853 | match | expand | [model-derive-current.md line 57](model-derive-current.md#L57) |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:72:28–72:33 | 2894..2899 | match | expand | [model-derive-current.md line 58](model-derive-current.md#L58) |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:98:5–98:8 | 3581..3584 | for_iteration | expand | Empty and multi-field expansions reach loop completion. The model-fields mutation omits the second default. |
| I | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:102:82–102:83 | 3752..3753 | try_propagation | expand | [model-derive-current.md line 60](model-derive-current.md#L60) |
| E | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:109:9–109:12 | 4012..4015 | for_iteration | expand | [model-derive-current.md line 61](model-derive-current.md#L61) |
| I | weekend-db-macros::weekend_db_macros | crates/weekend-db-macros/src/model.rs:127:41–127:42 | 4955..4956 | try_propagation | expand | The preceding equals-token peek succeeds on the same parse stream with no intervening consumption. A missing expression fails the following parse. |

## Revalidated dispositions

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:61:9–61:12 | 1984..1987 | for_iteration | parse | [architecture-revalidation.md line 59](architecture-revalidation.md#L59) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:75:5–75:10 | 2419..2424 | match | expected_receipt | [architecture-revalidation.md line 60](architecture-revalidation.md#L60) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:87:5–87:10 | 2745..2750 | match | main | [architecture-revalidation.md line 61](architecture-revalidation.md#L61) |
| D | study-peer::study-peer | apps/study-peer/src/native.rs:180:75–180:76 | 6531..6532 | try_propagation | initialize | [architecture-revalidation.md line 62](architecture-revalidation.md#L62) |
| E | study-peer::study-peer | apps/study-peer/src/native.rs:477:5–477:10 | 17871..17876 | match | launch_workers | [architecture-revalidation.md line 63](architecture-revalidation.md#L63) |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:28:11–28:14 | 751..754 | pattern_test | reap | [architecture-revalidation.md line 82](architecture-revalidation.md#L82) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:188:17–188:22 | 6074..6079 | match | admit_with | [architecture-revalidation.md line 83](architecture-revalidation.md#L83) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:197:35–197:40 | 6493..6498 | match | admit_with | [architecture-revalidation.md line 84](architecture-revalidation.md#L84) |
| C | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:218:28–218:31 | 7399..7402 | pattern_test | admit_with | [architecture-revalidation.md line 85](architecture-revalidation.md#L85) |
| E | weekend-replicate::weekend-replicate | apps/weekend-replicate/src/native/admission.rs:264:5–264:8 | 8847..8850 | for_iteration | join_handshakes | [architecture-revalidation.md line 86](architecture-revalidation.md#L86) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:37:5–37:8 | 941..944 | for_iteration | dispatch_requests | [architecture-revalidation.md line 134](architecture-revalidation.md#L134) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:54:11–54:14 | 1497..1500 | pattern_test | reap_connections | [architecture-revalidation.md line 135](architecture-revalidation.md#L135) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:169:5–169:10 | 5766..5771 | while | serve_connections | [architecture-revalidation.md line 136](architecture-revalidation.md#L136) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:169:11–169:14 | 5772..5775 | pattern_test | serve_connections | [architecture-revalidation.md line 137](architecture-revalidation.md#L137) |
| C | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:197:8–197:11 | 6665..6668 | pattern_test | report_connection | [architecture-revalidation.md line 138](architecture-revalidation.md#L138) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:231:19–231:24 | 7567..7572 | match | serve_connection_with | [architecture-revalidation.md line 139](architecture-revalidation.md#L139) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:244:5–244:10 | 7948..7953 | match | serve_connection_with | [architecture-revalidation.md line 140](architecture-revalidation.md#L140) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:251:26–251:31 | 8281..8286 | match | serve_connection_with | [architecture-revalidation.md line 141](architecture-revalidation.md#L141) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:268:9–268:14 | 8921..8926 | match | next_connection | [architecture-revalidation.md line 142](architecture-revalidation.md#L142) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:277:9–277:14 | 9208..9213 | match | next_connection | [architecture-revalidation.md line 143](architecture-revalidation.md#L143) |
| E | write-coordinator::write-coordinator | apps/write-coordinator/src/native/service.rs:294:5–294:8 | 9688..9691 | for_iteration | join_workers | [architecture-revalidation.md line 144](architecture-revalidation.md#L144) |
