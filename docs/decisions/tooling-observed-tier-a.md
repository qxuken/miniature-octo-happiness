# Tier A assertion replay

[Reproduction and scope](../tooling-review.md#tier-a-assertion-replay) · macOS arm64 · Rust 1.100.0

E records bounded execution evidence. The [source comparison](../../tools/decision-inventory/tests/trace/check.rs)
required each observation rule independently in debug and release. The
[assertion replay](../../tools/decision-inventory/tests/trace/tier_a.rs)
then ran each exact test unchanged and with one selected change. Both
profiles had to fail an assertion in the same named test for every slot.
A site with two operands has two controls even if both use the same test.
Other historical G rows preserve the earlier observation record.

## Review scope

| Fixtures | Expected behavior exercised |
| --- | --- |
| Deterministic input replay | Check modeled state, errors, history, schedules and durability outcomes against the fixtures. Only the checked-in examples are in scope. |
| Inventory and review | Preserve configuration uncertainty, source scope, unresolved inputs and exact target membership. Changing selection must change the reported set or reject the fixture. |
| Build, package and qualification plans | Check selected artifacts, dependency paths, fresh builds, worker selection, aggregate outcomes and incomplete evidence against the requested plan. |
| Reports and workloads | Compare decoded values, ordering, counters, bounds, failure outcomes and cleanup with independently expected results. |
| Replica progress | Keep local capture, verified follower progress and observation failures distinct. No external peer is involved. |

The operator number is zero-based. `invert` negates one evaluated Boolean,
`omit` drops the first item, `reject` changes a successful operand into a
residual and `accept` ignores a failed unit check. Single-use changes test
the fixture's sensitivity at that point. They cannot establish every error
variant, later iteration, platform, cleanup path or compiler MC/DC.

The extended replay requires the historical gap to stay open without a named control, notice inputs to stay within their package, and the replica helper to distinguish excess output from a timeout. The progress fixture checks that an unavailable sample cannot fabricate a durable revision.

## Source pins

| Source | SHA-256 |
| --- | --- |
| `fuzz/src/coordinator.rs` | `1427f64e32c15a5f255c50b4cb429320757d36e0fd9aa3d14be4b74fd1ff2e10` |
| `fuzz/src/crash.rs` | `566728dab74379be3583338901a6af39cd90b566fbef7645ddb900f6316bdd51` |
| `fuzz/src/history.rs` | `e0dd4f80613e9d92a5245d0349055ac64f76aae50af0e8f846ae530365459732` |
| `fuzz/src/namespace.rs` | `4b6255be88ad490dcdbf0d37bcac5f7220d7027348419b863add6675b9ca1568` |
| `fuzz/src/operations.rs` | `699520bfb6c1d8e9d34548176618b8aeefef3d5957e7eac187a793876265cc71` |
| `fuzz/src/peer.rs` | `8313a8b86ae207c8aa404266bef1ec115c06655b9f620a701788a9d6b2c13259` |
| `fuzz/src/registers.rs` | `88f2ce21409b69c670287872731b89a52cbc6eb1141eeae0498f14c839571fc7` |
| `fuzz/src/schedule.rs` | `6a1bed4fe291ce9ad20bcaf61352a5897d657e0cbae7b85dd6a47e63960f62d2` |
| `fuzz/src/snapshot.rs` | `5494ffef0ccb1a202a2b7f0874d38844742d06e2f38a6a95d6819892498b6969` |
| `fuzz/src/typed.rs` | `24b7fe87c47222a7a7db431cda2bcf7d9df6c8884c8e22b78385caa1cc1dbbb0` |
| `tools/decision-inventory/src/main.rs` | `7982a75a38267925a6e393346aa1518056abd1844f05abbd3a61eb5fc5542d0c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `xtask/src/assurance.rs` | `53602a8371bc7e44e6a3d294bd03c1cd4c87c7215efbb97243ad0d9eaac147cf` |
| `xtask/src/benchmark.rs` | `3653c9156ce1af8f1b27d0e362419dd69706fac80f6dba29459455f105faddcf` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/compatibility.rs` | `036b3da70dc40dcbce45d4d0fe61894591c0674c180824fef40c7e89abfc37f4` |
| `xtask/src/coverage.rs` | `3d07d03d270d14d16c4c9d960635c958dddb4e96a7ea17438da69a21e71fa5b6` |
| `xtask/src/coverage_verify/children.rs` | `c3074f0b8bc18e754afe5ea8ce6c1e26a1a4856af332897b803c11f919825ed7` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/fuzz.rs` | `c49a25a0031ab3cbeaa6b4d303e0c396e2f7c2df8bf2825646403dcd41988680` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/probe.rs` | `5793e44937c675d43785de54db30ae555a4148038e8affc47377e2866e0c542b` |
| `xtask/src/proof_set.rs` | `1c699f7f270eda5e1d46313c84de2d05a3acf37d3c68614f6afdc7ed307695d4` |
| `xtask/src/r1_plan.rs` | `dc0e440a1089e4648441f38fa6888090b1e25f07358c737f9e572d5a67fd661b` |
| `xtask/src/r1_plan/qualify/bundle.rs` | `84293b3abe6373f0423264440d848c38a7059c0bab09166ef956bc5e58ae4249` |
| `xtask/src/r1_plan/qualify/comparison.rs` | `c811104872c2502013343a80e481e0335c447f87ae974a0341014048c3b5fefd` |
| `xtask/src/r1_plan/qualify/dispatch.rs` | `a82765777a30f97159c2507d35c68137c4ae792541c93e9dfb59eb99b2526a4e` |
| `xtask/src/r1_plan/qualify/worker.rs` | `b8b71f4cd12c9b9090140ce927196fc8fcd116e86d759c6bd6cd89e608f9d122` |
| `xtask/src/replica_progress.rs` | `184723772990029a7a74f958a5306be17974654390127df6587be2b688422df8` |
| `xtask/src/replica_progress/monitor.rs` | `53081b155fe4a54391d4cee507f711013dcbac79cfb2c181963f05b26066061c` |
| `xtask/src/resource_probe.rs` | `4b65da88f64119524ce2fe0257917214b1993625c022e07b131287eea1d2594d` |
| `xtask/src/soak.rs` | `16cfd322e40357f821510107c35500f24548edd4021f1396f3219a678bd3ad94` |
| `xtask/src/sqlite_baseline.rs` | `ae7333775bfd88b326acd7a2dcf713ba3f756efb11d8cbced8c57a3413a2dc5f` |
| `xtask/src/toolchain.rs` | `a0e44e9f90a3d893fa9402a64e4c860e44f0e3029020ce9f8395978fa92fa7b5` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:70:25–70:27 | 2914..2916 | if | coordinator_protocol | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:75:28–75:30 | 3155..3157 | if | coordinator_protocol | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:125:28–125:30 | 5310..5312 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:126:28–126:30 | 5386..5388 | if | sequenced_requests | invert/0=coordinator::replay_coordinator, invert/1=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:126:31–126:56 | 5389..5414 | short_circuit_and | sequenced_requests | invert/0=coordinator::replay_coordinator, invert/1=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:128:20–128:22 | 5469..5471 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:144:22–144:33 | 6092..6103 | match_guard | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:162:16–162:18 | 6658..6660 | if | sequenced_requests | invert/0=coordinator::replay_coordinator, invert/1=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:162:19–162:65 | 6661..6707 | short_circuit_and | sequenced_requests | invert/0=coordinator::replay_coordinator, invert/1=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:169:16–169:18 | 7000..7002 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:171:16–171:18 | 7088..7090 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:172:13–172:15 | 7124..7126 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:191:23–191:25 | 7874..7876 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:200:34–200:36 | 8196..8198 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:213:24–213:26 | 8620..8622 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:214:33–214:35 | 8707..8709 | if | sequenced_requests | invert/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:299:5–299:7 | 10032..10034 | if | commit_crash | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:355:28–355:34 | 12078..12084 | match_guard | commit_crash | invert/0=tests::representative_inputs_replay_without_the_fuzz_runtime |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:356:14–356:33 | 12119..12138 | match_guard | commit_crash | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:364:5–364:7 | 12372..12374 | if | commit_crash | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:397:21–397:23 | 13877..13879 | if | commit_crash | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:421:19–421:21 | 14638..14640 | if | commit_crash | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:110:29–110:31 | 3009..3011 | if | persisted_metadata | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:237:24–237:26 | 7929..7931 | if | interrupt_recovery | invert/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:168:5–168:7 | 5555..5557 | if | image_and_ops | invert/0=tests::generated_values_and_history_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:71:13–71:15 | 2875..2877 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:91:13–91:15 | 3730..3732 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:105:21–105:23 | 4361..4363 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:107:28–107:30 | 4434..4436 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:114:21–114:23 | 4618..4620 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:116:28–116:30 | 4691..4693 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:125:13–125:15 | 4939..4941 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:129:13–129:15 | 5118..5120 | if | replacement_namespace | invert/0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:40:13–40:15 | 1318..1320 | if | logical_crc | invert/0=operations::tests::replay_operations |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:204:5–204:7 | 6798..6800 | if | bytestore_contract | invert/0=operations::tests::replay_operations, invert/1=operations::tests::replay_operations |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:204:8–204:24 | 6801..6817 | short_circuit_or | bytestore_contract | invert/0=operations::tests::replay_operations, invert/1=operations::tests::replay_operations |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:64:13–64:15 | 2550..2552 | if | peer_transport | invert/0=peer::replay_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:55:9–55:12 | 1610..1613 | for_iteration | values | omit/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:57:13–57:15 | 1704..1706 | if | values | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:89:13–89:15 | 2682..2684 | if | resolve | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:90:32–90:34 | 2736..2738 | if | resolve | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:142:9–142:11 | 4495..4497 | if | write | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:211:5–211:7 | 6442..6444 | if | deliver | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:224:5–224:7 | 6828..6830 | if | deliver | invert/0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:61:24–61:26 | 1712..1714 | if | commit | invert/0=schedule::checked_in_schedules_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:65:13–65:16 | 1830..1833 | for_iteration | commit | omit/0=schedule::checked_in_schedules_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:300:31–300:33 | 10056..10058 | if | snapshot_install_schedule | invert/0=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:301:33–301:57 | 10103..10127 | short_circuit_or | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/1=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:315:37–315:60 | 10673..10696 | short_circuit_or | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/1=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:13–325:15 | 11027..11029 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/1=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/2=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:16–325:54 | 11030..11068 | short_circuit_and | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/1=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/2=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:325:31–325:53 | 11045..11067 | short_circuit_or | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, invert/1=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:52:9–52:11 | 1196..1198 | if | write | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:62:9–62:11 | 1525..1527 | if | flush | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:92:13–92:15 | 2471..2473 | if | expected_poll | invert/0=snapshot::snapshot_cases_replay, invert/1=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:92:16–92:59 | 2474..2517 | short_circuit_or | expected_poll | invert/0=snapshot::snapshot_cases_replay, invert/1=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:153:30–153:32 | 4542..4544 | if | fixture | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:158:13–158:15 | 4691..4693 | if | fixture | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:173:23–173:25 | 5265..5267 | if | fixture | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:223:13–223:15 | 6806..6808 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:226:13–226:15 | 6929..6931 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:235:13–235:15 | 7254..7256 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:246:13–246:15 | 7690..7692 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:248:17–248:19 | 7784..7786 | if | snapshot_install_schedule | invert/0=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:255:28–255:30 | 8066..8068 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:257:20–257:22 | 8131..8133 | if | snapshot_install_schedule | invert/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:49:25–49:27 | 1749..1751 | if | schema_index_migration | invert/0=typed::replay_typed_schedules |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:55:32–55:36 | 2062..2066 | match_guard | schema_index_migration | invert/0=typed::replay_typed_schedules |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:65:17–65:19 | 2561..2563 | if | schema_index_migration | invert/0=typed::replay_typed_schedules |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:45:13–45:15 | 1258..1260 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:46:17–46:19 | 1305..1307 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:48:24–48:26 | 1395..1397 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:53:20–53:22 | 1558..1560 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:56:24–56:26 | 1693..1695 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:250:13–250:15 | 7983..7985 | if | enter | invert/0=tests::generated_code_and_unresolved_modules_are_visible |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:31:13–31:15 | 821..823 | if | cfg_value | invert/0=tests::cfg_three_valued_evaluation_does_not_guess_features |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:579:5–579:8 | 21806..21809 | for_iteration | reconcile | omit/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:702:13–702:15 | 27501..27503 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap, invert/1=review::tests::shared_files_do_not_transfer_historical_rows_or_runtime_scope_to_new_targets |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:702:16–702:93 | 27504..27581 | short_circuit_and | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap, invert/1=review::tests::shared_files_do_not_transfer_historical_rows_or_runtime_scope_to_new_targets |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:111–721:113 | 29054..29056 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:146–721:148 | 29089..29091 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:725:16–725:18 | 29415..29417 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:732:5–732:7 | 30800..30802 | if | reconcile | invert/0=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | xtask::xtask | xtask/src/assurance.rs:408:13–408:15 | 15596..15598 | if | finish | invert/0=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/assurance.rs:412:13–412:15 | 15787..15789 | if | finish | invert/0=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/benchmark.rs:172:13–172:15 | 5983..5985 | if | summarize | invert/0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/benchmark.rs:176:22–176:24 | 6127..6129 | if | summarize | invert/0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/benchmark.rs:181:26–181:28 | 6331..6333 | if | summarize | invert/0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/clean.rs:32:13–32:15 | 1016..1018 | if | plan | invert/0=clean::tests::all_paths_are_validated_before_removing_any |
| E | xtask::xtask | xtask/src/compatibility.rs:98:13–98:15 | 3145..3147 | if | overlay | invert/0=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:162:5–162:7 | 5088..5090 | if | build_plan | invert/0=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:165:5–165:7 | 5192..5194 | if | build_plan | invert/0=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/coverage.rs:204:5–204:7 | 6464..6466 | if | unsupported_instrumentation | invert/0=coverage::tests::unsupported_requires_the_requested_flag_diagnostic_and_a_clean_compiler_exit |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:63:9–63:58 | 2067..2116 | short_circuit_and | bind | invert/0=coverage_verify::children::tests::xtask_harnesses_require_their_own_launch_count_and_non_test_binary, invert/1=coverage_verify::children::tests::xtask_harnesses_require_their_own_launch_count_and_non_test_binary |
| E | xtask::xtask | xtask/src/faults.rs:730:9–730:11 | 25009..25011 | if | observes_library | invert/0=faults::tests::loader_log_requires_the_exact_delivered_path |
| E | xtask::xtask | xtask/src/faults.rs:268:8–272:10 | 8353..8533 | short_circuit_and | cleanup_with | invert/0=faults::tests::cleanup_attempts_both_retirements_and_both_absence_probes, invert/1=faults::tests::cleanup_attempts_both_retirements_and_both_absence_probes |
| E | xtask::xtask | xtask/src/fuzz.rs:537:86–537:87 | 22494..22495 | try_propagation | verify | reject/0=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup, accept/1=fuzz::tests::delivery_fuzz_rejects_symlinked_artifacts_and_logs |
| E | xtask::xtask | xtask/src/mutations.rs:345:9–345:11 | 11682..11684 | if | copy_source | invert/0=mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape |
| E | xtask::xtask | xtask/src/mutations/preview.rs:302:9–302:11 | 10392..10394 | if | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count |
| E | xtask::xtask | xtask/src/mutations/preview.rs:303:20–303:64 | 10450..10494 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/2=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:303:20–303:90 | 10450..10520 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/2=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/3=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count |
| E | xtask::xtask | xtask/src/mutations/preview.rs:303:32–303:63 | 10462..10493 | short_circuit_or | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:321:24–326:14 | 11167..11482 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count |
| E | xtask::xtask | xtask/src/mutations/preview.rs:325:26–325:84 | 11409..11467 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count |
| E | xtask::xtask | xtask/src/mutations/preview.rs:327:9–327:11 | 11492..11494 | if | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:327:12–327:29 | 11495..11512 | short_circuit_or | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:333:57–333:82 | 11827..11852 | match_guard | fresh_build | invert/0=mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count |
| E | xtask::xtask | xtask/src/mutations/preview.rs:73:13–73:15 | 2357..2359 | if | expand | invert/0=mutations::preview::tests::test_override_keeps_integration_binary_and_updates_lib_filter |
| E | xtask::xtask | xtask/src/notices.rs:265:9–265:12 | 10137..10140 | for_iteration | collect | omit/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:98:9–98:12 | 3262..3265 | for_iteration | candidates::walk | omit/0=notices::tests::declared_paths_and_symlinks_cannot_escape |
| E | xtask::xtask | xtask/src/notices.rs:110:62–110:88 | 3849..3875 | short_circuit_or | candidates::walk | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:128:22–128:39 | 4502..4519 | match_guard | candidates | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:129:22–129:33 | 4574..4585 | match_guard | candidates | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:130:17–130:19 | 4607..4609 | if | candidates | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/package.rs:48:5–48:8 | 1513..1516 | for_iteration | library_feature_mask | omit/0=package::tests::core_cargo_features_map_to_the_delivered_abi_bits |
| E | xtask::xtask | xtask/src/probe.rs:53:5–53:7 | 1580..1582 | if | labels | invert/0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:56:13–56:15 | 1693..1695 | if | labels | invert/0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:69:5–69:7 | 1947..1949 | if | duplicate_result | invert/0=probe::tests::duplicate_symbols_are_only_expected_for_rust_static_with_wgpu |
| E | xtask::xtask | xtask/src/proof_set.rs:43:5–43:8 | 1303..1306 | for_iteration | entries | omit/0=proof_set::tests::interrupted_or_corrupt_copy_never_counts_as_complete |
| E | xtask::xtask | xtask/src/r1_plan.rs:148:5–148:8 | 4643..4646 | for_iteration | campaign_cases | omit/0=r1_plan::tests::campaign_requires_both_membership_and_selection |
| E | xtask::xtask | xtask/src/r1_plan.rs:245:9–245:12 | 7501..7504 | for_iteration | render | omit/0=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:251:13–251:15 | 7806..7808 | if | render | invert/0=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:66:13–66:15 | 1853..1855 | if | check | invert/0=r1_plan::qualify::bundle::tests::missing_half_never_runs_or_completes_a_pair |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:76:17–76:19 | 2136..2138 | if | check | invert/0=r1_plan::qualify::bundle::tests::missing_rejected_or_degraded_evidence_independently_prevents_completion |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:100:8–100:10 | 3240..3242 | if | status | invert/0=r1_plan::qualify::comparison::tests::parent_counts_and_empty_test_receipts_are_distinct |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:159:5–159:7 | 5437..5439 | if | check | invert/0=r1_plan::qualify::dispatch::tests::publication_selection_and_job_outcomes_remain_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:57:9–57:11 | 1583..1585 | if | jobs | invert/0=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:66:9–66:11 | 1894..1896 | if | jobs | invert/0=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/replica_progress.rs:326:9–326:11 | 10066..10068 | if | reconcile | invert/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:594:9–594:11 | 18679..18681 | if | digest_file | invert/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:836:9–836:11 | 27346..27348 | if | check | invert/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:856:18–856:20 | 28053..28055 | if | observe_with_prior | invert/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:877:47–877:49 | 28795..28797 | if | observe_with_prior | invert/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:235:9–235:11 | 6564..6566 | if | relation | invert/0=replica_progress::tests::sampled_progress_keeps_durable_age_and_catch_up_separate_from_failed_probes |
| E | xtask::xtask | xtask/src/replica_progress.rs:242:22–242:65 | 6876..6919 | match_guard | relation | invert/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:322:9–322:11 | 9902..9904 | if | reconcile | invert/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:55:27–55:29 | 1872..1874 | if | sample | invert/0=replica_progress::tests::sampled_progress_keeps_durable_age_and_catch_up_separate_from_failed_probes |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:28:9–28:11 | 681..683 | if | sample | invert/0=replica_progress::tests::sampled_progress_keeps_durable_age_and_catch_up_separate_from_failed_probes |
| E | xtask::xtask | xtask/src/resource_probe.rs:94:5–94:7 | 3297..3299 | if | growth_text | invert/0=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/soak.rs:94:36–94:38 | 3068..3070 | if | workload | invert/0=soak::tests::wide_nested_requires_exactly_one_refusal_at_first_eviction |
| E | xtask::xtask | xtask/src/soak.rs:253:73–253:74 | 9000..9001 | try_propagation | observe | reject/0=soak::tests::real_children_need_complete_rounds_and_successful_exit, accept/1=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:75:20–75:21 | 2023..2024 | try_propagation | admit | reject/0=sqlite_baseline::tests::existing_outputs_and_symlinks_reject_before_external_work, accept/1=sqlite_baseline::tests::invalid_workload_rejects_before_output_and_replay |
| E | xtask::xtask | xtask/src/toolchain.rs:422:22–422:24 | 14299..14301 | if | plan | invert/0=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:438:9–438:11 | 14837..14839 | if | plan | invert/0=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:135:5–135:33 | 4430..4458 | short_circuit_and | candidate_eligible | invert/0=toolchain::tests::runtime_success_and_candidate_eligibility_are_separate, invert/1=toolchain::tests::runtime_success_and_candidate_eligibility_are_separate |
| E | xtask::xtask | xtask/src/trace_model.rs:55:23–55:25 | 1824..1826 | if | encode | invert/0=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/trace_model.rs:70:23–70:25 | 2281..2283 | if | decode | invert/0=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/trace_model.rs:130:21–130:23 | 4560..4562 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:132:28–132:30 | 4638..4640 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:143:29–143:32 | 5166..5169 | for_iteration | expected | omit/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:155:28–155:30 | 5778..5780 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:172:25–172:27 | 6545..6547 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:175:25–175:27 | 6667..6669 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:178:25–178:27 | 6786..6788 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:239:21–239:23 | 9182..9184 | if | expected | invert/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:678:9–678:11 | 26156..26158 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:713:17–713:19 | 28320..28322 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:715:17–715:170 | 28476..28629 | short_circuit_and | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap, invert/1=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:27–721:29 | 28970..28972 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:57–721:59 | 29000..29002 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:722:22–722:24 | 29213..29215 | if | reconcile | invert/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | xtask::xtask | xtask/src/notices.rs:125:22–125:47 | 4348..4373 | match_guard | candidates | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/replica_progress.rs:674:9–674:11 | 21257..21259 | if | run_cli | invert/0=replica_progress::tests::excessive_output_is_rejected_before_the_child_deadline |
| E | xtask::xtask | xtask/src/replica_progress.rs:680:9–680:11 | 21492..21494 | if | run_cli | invert/0=replica_progress::tests::excessive_output_is_rejected_before_the_child_deadline |
| E | xtask::xtask | xtask/src/replica_progress.rs:169:16–169:18 | 4566..4568 | if | valid | invert/0=replica_progress::tests::relations_and_prior_never_fabricate_durable_progress |
