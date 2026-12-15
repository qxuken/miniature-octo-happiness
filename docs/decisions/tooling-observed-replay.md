# Deterministic replay fixtures

[Method and replay instructions](../tooling-review.md#compare-executed-rows) · macOS arm64 · Rust 1.100.0 · debug and release

G keeps each obligation open. Both profiles independently observed the
required source outcomes. These tests exercise the code, but observation
alone cannot establish the specific effect of a mutation or the cleanup
obligation. The profile comparison requires these outcomes on replay.

The witness numbers identify the first reporting threads across both
runs. Scheduling can change the names. A worker thread need not be the
test that started it. The replay checks outcomes independently of names.

| ID | Reporting thread |
| --- | --- |
| T1 | `adversarial::replay_tree_boundaries` |
| T2 | `coordinator::replay_coordinator` |
| T3 | `tests::publication_and_interrupted_witness_repair_replay` |
| T4 | `tests::representative_inputs_replay_without_the_fuzz_runtime` |
| T5 | `tests::recovery_budget_and_io_faults_replay_in_order` |
| T6 | `crdt::deterministic_crdt_inputs_replay` |
| T7 | `derive::replay` |
| T8 | `tests::generated_values_and_history_replay` |
| T9 | `namespace::replay_namespace` |
| T10 | `operations::tests::replay_operations` |
| T11 | `peer::replay_peer` |
| T12 | `registers::replay_register_causality` |
| T13 | `schedule::checked_in_schedules_replay` |
| T14 | `snapshot::snapshot_cases_replay` |
| T15 | `snapshot::interrupted_upload_duplicate_then_upgrade_reopens` |
| T16 | `typed::replay_typed_schedules` |

| Source | SHA-256 |
| --- | --- |
| `fuzz/src/adversarial.rs` | `6f5ba52ac952a27254b11d549e285881bfc77790a00f064cb70d7633193187ab` |
| `fuzz/src/coordinator.rs` | `1427f64e32c15a5f255c50b4cb429320757d36e0fd9aa3d14be4b74fd1ff2e10` |
| `fuzz/src/crash.rs` | `566728dab74379be3583338901a6af39cd90b566fbef7645ddb900f6316bdd51` |
| `fuzz/src/crdt.rs` | `d1e4d28b8725696dea685c90c8bc19961e07b8cc23b03c62acdb1b2902b57ad0` |
| `fuzz/src/derive.rs` | `09da8b335c76ab3ef393ce8f64a31480e0ad0f4dbe6f492b685593731532e448` |
| `fuzz/src/foreign.rs` | `f905795854b2abf39ed250b5931a879bd4b6afbdada9498188a4cd96fad648f9` |
| `fuzz/src/history.rs` | `e0dd4f80613e9d92a5245d0349055ac64f76aae50af0e8f846ae530365459732` |
| `fuzz/src/image.rs` | `63de519f564af89680e12d47201bc4696b1002f7ef8a5147f5a97146890f3884` |
| `fuzz/src/lib.rs` | `a94667d125c5f8371dd12932b9a0891514ae94be77d10086fbbb34c70632554e` |
| `fuzz/src/namespace.rs` | `4b6255be88ad490dcdbf0d37bcac5f7220d7027348419b863add6675b9ca1568` |
| `fuzz/src/operations.rs` | `699520bfb6c1d8e9d34548176618b8aeefef3d5957e7eac187a793876265cc71` |
| `fuzz/src/peer.rs` | `8313a8b86ae207c8aa404266bef1ec115c06655b9f620a701788a9d6b2c13259` |
| `fuzz/src/registers.rs` | `88f2ce21409b69c670287872731b89a52cbc6eb1141eeae0498f14c839571fc7` |
| `fuzz/src/schedule.rs` | `6a1bed4fe291ce9ad20bcaf61352a5897d657e0cbae7b85dd6a47e63960f62d2` |
| `fuzz/src/snapshot.rs` | `5494ffef0ccb1a202a2b7f0874d38844742d06e2f38a6a95d6819892498b6969` |
| `fuzz/src/typed.rs` | `24b7fe87c47222a7a7db431cda2bcf7d9df6c8884c8e22b78385caa1cc1dbbb0` |
| `fuzz/src/values.rs` | `b3330f3d996c0f2bd5932c11e169195a5e19258915bfda8f08b97352b4ce896c` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:63:9–63:11 | 2139..2141 | if | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:63:12–63:15 | 2142..2145 | pattern_test | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:75:9–75:11 | 2624..2626 | if | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:82:9–82:14 | 2857..2862 | match | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:91:18–91:45 | 3207..3234 | match_guard | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:105:9–105:11 | 3716..3718 | if | tree_adversarial_keys | T1 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:42:24–42:29 | 1768..1773 | match | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:47:23–47:28 | 1954..1959 | match | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:63:9–63:11 | 2487..2489 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:63:12–63:15 | 2490..2493 | pattern_test | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:65:24–65:29 | 2635..2640 | match | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:68:21–68:23 | 2757..2759 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:68:24–68:63 | 2760..2799 | short_circuit_and | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:70:25–70:27 | 2914..2916 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:75:28–75:30 | 3155..3157 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:80:25–80:27 | 3377..3379 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:93:9–93:11 | 3823..3825 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:114:61–114:66 | 4760..4765 | match | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:122:38–122:40 | 5148..5150 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:125:28–125:30 | 5310..5312 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:126:28–126:30 | 5386..5388 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:126:31–126:56 | 5389..5414 | short_circuit_and | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:128:20–128:22 | 5469..5471 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:142:25–142:30 | 6009..6014 | match | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:144:22–144:33 | 6092..6103 | match_guard | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:160:20–160:22 | 6585..6587 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:160:23–160:26 | 6588..6591 | pattern_test | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:162:16–162:18 | 6658..6660 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:162:19–162:65 | 6661..6707 | short_circuit_and | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:167:16–167:18 | 6909..6911 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:167:19–167:57 | 6912..6950 | short_circuit_or | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:169:16–169:18 | 7000..7002 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:171:16–171:18 | 7088..7090 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:172:13–172:15 | 7124..7126 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:181:9–181:11 | 7466..7468 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:191:23–191:25 | 7874..7876 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:200:34–200:36 | 8196..8198 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:213:24–213:26 | 8620..8622 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:214:33–214:35 | 8707..8709 | if | sequenced_requests | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:25:5–25:7 | 919..921 | if | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:25:8–25:11 | 922..925 | pattern_test | coordinator_protocol | T2 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:299:5–299:7 | 10032..10034 | if | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:39:9–39:11 | 1167..1169 | if | stage | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:39:12–39:15 | 1170..1173 | pattern_test | stage | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:354:20–354:25 | 12037..12042 | match | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:355:28–355:34 | 12078..12084 | match_guard | commit_crash | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:356:14–356:33 | 12119..12138 | match_guard | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:364:5–364:7 | 12372..12374 | if | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:377:5–377:7 | 12966..12968 | if | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:377:8–377:44 | 12969..13005 | short_circuit_or | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:378:39–378:41 | 13046..13048 | if | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:380:16–380:18 | 13110..13112 | if | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:397:21–397:23 | 13877..13879 | if | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:400:5–400:7 | 14005..14007 | if | commit_crash | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:408:5–408:7 | 14227..14229 | if | commit_crash | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:421:19–421:21 | 14638..14640 | if | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:69:5–69:10 | 1717..1722 | match | power_loss | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:81:5–81:10 | 2020..2025 | match | fault_for | T3, T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:92:25–92:38 | 2388..2401 | match_guard | fault_for | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:99:5–99:10 | 2620..2625 | match | surviving_prefix | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:101:30–101:43 | 2702..2715 | match_guard | surviving_prefix | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:108:5–108:10 | 2897..2902 | match | persisted_metadata | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:110:29–110:31 | 3009..3011 | if | persisted_metadata | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:230:30–230:32 | 7662..7664 | if | interrupt_recovery | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:237:24–237:26 | 7929..7931 | if | interrupt_recovery | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:247:9–247:11 | 8303..8305 | if | interrupt_recovery | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:247:12–247:39 | 8306..8333 | short_circuit_and | interrupt_recovery | T3, T5 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:290:9–290:11 | 9761..9763 | if | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:290:12–290:15 | 9764..9767 | pattern_test | commit_crash | T3 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:69:21–69:23 | 1907..1909 | if | crdt_frames | T6 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:82:5–82:7 | 2415..2417 | if | crdt_frames | T6 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:106:5–106:10 | 3274..3279 | match | crdt_frames | T6 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:196:9–196:14 | 6861..6866 | match | crdt_schedule | T6 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:39:9–39:11 | 997..999 | if | write | T6 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/derive.rs:20:9–20:11 | 754..756 | if | derive_tokens | T7 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/derive.rs:20:12–20:15 | 757..760 | pattern_test | derive_tokens | T7 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:86:34–86:36 | 3546..3548 | if | ffi_ops | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:93:21–93:23 | 3874..3876 | if | ffi_ops | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:115:21–115:23 | 4936..4938 | if | ffi_ops | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:150:5–150:10 | 4921..4926 | match | image_and_ops | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:168:5–168:7 | 5555..5557 | if | image_and_ops | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:201:26–201:31 | 6721..6726 | match | retention_compact_crash | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:210:25–210:38 | 7055..7068 | match_guard | retention_compact_crash | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:216:5–216:10 | 7252..7257 | match | retention_compact_crash | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:225:16–225:18 | 7571..7573 | if | retention_compact_crash | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:231:5–231:10 | 7699..7704 | match | retention_compact_crash | T8 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:82:29–82:34 | 2435..2440 | match | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:86:5–86:7 | 2576..2578 | if | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:89:9–89:12 | 2756..2759 | for_iteration | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:95:32–95:34 | 3153..3155 | if | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:110:13–110:15 | 3587..3589 | if | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:115:13–115:15 | 3740..3742 | if | open_structured_image | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:25:14–25:19 | 651..656 | match | checked_open | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/lib.rs:56:23–56:25 | 1972..1974 | if | packed_fixture | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/lib.rs:68:13–68:15 | 2479..2481 | if | packed_fixture | T4 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:53:9–53:11 | 2091..2093 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:62:25–62:30 | 2470..2475 | match | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:71:13–71:15 | 2875..2877 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:75:13–75:18 | 2989..2994 | match | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:91:13–91:15 | 3730..3732 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:103:27–103:32 | 4304..4309 | match | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:105:21–105:23 | 4361..4363 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:107:28–107:30 | 4434..4436 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:114:21–114:23 | 4618..4620 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:116:28–116:30 | 4691..4693 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:125:13–125:15 | 4939..4941 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:129:13–129:15 | 5118..5120 | if | replacement_namespace | T9 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:40:13–40:15 | 1318..1320 | if | logical_crc | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:58:21–58:23 | 1919..1921 | if | logical_import_export | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:63:5–63:7 | 2045..2047 | if | logical_import_export | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:71:5–71:7 | 2405..2407 | if | logical_import_export | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:79:5–79:7 | 2767..2769 | if | logical_import_export | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:101:9–101:14 | 3515..3520 | match | backup_restore | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:110:16–110:18 | 3841..3843 | if | backup_restore | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:124:5–124:7 | 4318..4320 | if | backup_restore | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:156:17–156:19 | 5320..5322 | if | read | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:165:17–165:19 | 5593..5595 | if | write | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:204:5–204:7 | 6798..6800 | if | bytestore_contract | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:204:8–204:24 | 6801..6817 | short_circuit_or | bytestore_contract | T10 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:21–57:88 | 2239..2306 | short_circuit_or | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:34–57:88 | 2252..2306 | short_circuit_and | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:35–57:72 | 2253..2290 | short_circuit_or | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:48–57:72 | 2266..2290 | short_circuit_and | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:59:9–59:11 | 2384..2386 | if | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:59:12–59:31 | 2387..2406 | short_circuit_or | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:62:9–62:11 | 2485..2487 | if | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:62:12–62:29 | 2488..2505 | short_circuit_and | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:64:13–64:15 | 2550..2552 | if | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:13:24–14:32 | 469..519 | short_circuit_and | peer_transport | T11 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:302:17–302:19 | 10064..10066 | if | register_causality | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:48:9–48:11 | 1378..1380 | if | visible | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:55:9–55:12 | 1610..1613 | for_iteration | values | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:57:13–57:15 | 1704..1706 | if | values | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:89:13–89:15 | 2682..2684 | if | resolve | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:90:32–90:34 | 2736..2738 | if | resolve | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:142:9–142:11 | 4495..4497 | if | write | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:211:5–211:7 | 6442..6444 | if | deliver | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:224:5–224:7 | 6828..6830 | if | deliver | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:267:9–267:14 | 8671..8676 | match | register_causality | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:272:41–272:46 | 8945..8950 | match | register_causality | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:292:17–292:19 | 9742..9744 | if | register_causality | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:297:17–297:19 | 9889..9891 | if | register_causality | T12 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:61:24–61:26 | 1712..1714 | if | commit | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:65:13–65:16 | 1830..1833 | for_iteration | commit | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:67:17–67:22 | 1927..1932 | match | commit | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:119:9–119:14 | 3314..3319 | match | check_snapshot | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:175:28–175:30 | 5143..5145 | if | txn_schedule | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:186:17–186:20 | 5571..5574 | let_else | txn_schedule | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:190:29–190:81 | 5765..5817 | short_circuit_and | txn_schedule | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:195:17–195:22 | 5984..5989 | match | txn_schedule | T13 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:300:31–300:33 | 10056..10058 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:301:33–301:57 | 10103..10127 | short_circuit_or | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:315:37–315:60 | 10673..10696 | short_circuit_or | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:13–325:15 | 11027..11029 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:16–325:54 | 11030..11068 | short_circuit_and | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:31–325:53 | 11045..11067 | short_circuit_or | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:328:16–328:18 | 11141..11143 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:52:9–52:11 | 1196..1198 | if | write | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:354:9–354:11 | 12181..12183 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:354:12–354:15 | 12184..12187 | pattern_test | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:62:9–62:11 | 1525..1527 | if | flush | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:83:5–83:10 | 2093..2098 | match | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:85:14–85:30 | 2157..2173 | match_guard | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:92:13–92:15 | 2471..2473 | if | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:92:16–92:59 | 2474..2517 | short_circuit_or | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:94:20–94:22 | 2580..2582 | if | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:94:23–95:68 | 2583..2680 | short_circuit_or | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:95:21–95:67 | 2633..2679 | short_circuit_and | expected_poll | T14 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:153:30–153:32 | 4542..4544 | if | fixture | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:158:13–158:15 | 4691..4693 | if | fixture | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:173:23–173:25 | 5265..5267 | if | fixture | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:221:9–221:11 | 6707..6709 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:221:12–221:34 | 6710..6732 | short_circuit_or | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:223:13–223:15 | 6806..6808 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:226:13–226:15 | 6929..6931 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:229:29–229:34 | 7047..7052 | match | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:235:13–235:15 | 7254..7256 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:236:17–236:22 | 7285..7290 | match | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:246:13–246:15 | 7690..7692 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:248:17–248:19 | 7784..7786 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:255:28–255:30 | 8066..8068 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:257:20–257:22 | 8131..8133 | if | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:259:20–259:22 | 8196..8198 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:262:17–262:22 | 8271..8276 | match | snapshot_install_schedule | T14, T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:277:13–277:15 | 8881..8883 | if | snapshot_install_schedule | T15 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:41:9–41:14 | 1362..1367 | match | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:49:25–49:27 | 1749..1751 | if | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:52:17–52:22 | 1858..1863 | match | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:55:32–55:36 | 2062..2066 | match_guard | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:62:18–62:45 | 2340..2367 | match_guard | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:65:17–65:19 | 2561..2563 | if | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:72:18–72:65 | 2817..2864 | match_guard | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:75:51–75:77 | 2988..3014 | short_circuit_and | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:83:17–83:19 | 3287..3289 | if | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:90:18–90:44 | 3543..3569 | match_guard | schema_index_migration | T16 |
| G | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/values.rs:65:9–65:11 | 2142..2144 | if | value_ops | T8 |
