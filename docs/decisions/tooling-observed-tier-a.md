# Tier A assertion replay

[Reproduction and scope](../tooling-review.md#tier-a-assertion-replay) · macOS arm64 · Rust 1.100.0

E records bounded execution evidence. The [source comparison](../../tools/decision-inventory/tests/trace/check.rs)
required each observation rule independently in debug and release. The
[assertion replay](../../tools/decision-inventory/tests/trace/tier_a.rs)
then ran each exact test unchanged and with one selected change. Both
profiles had to fail an assertion in the same named test for every slot.
A site with two operands has two controls even if both use the same test.
For a match, each arm must independently detect redirection to the next
arm body, wrapping the last to the first. Every test must witness the
selected arm in both builds before replay.
Other historical G rows preserve the earlier observation record.

## Review scope

| Fixtures | Expected behavior exercised |
| --- | --- |
| Deterministic input replay | Check modeled state, errors, history, schedules and durability outcomes against the fixtures. Only the checked-in examples are in scope. |
| Inventory and review | Preserve configuration uncertainty, source scope, unresolved inputs and exact target membership. Changing selection must change the reported set or reject the fixture. |
| Build, package and qualification plans | Check selected artifacts, dependency paths, fresh builds, worker selection, aggregate outcomes and incomplete evidence against the requested plan. |
| Reports and workloads | Compare decoded values, ordering, counters, bounds, failure outcomes and cleanup with independently expected results. |
| Replica progress | Keep local capture, verified follower progress and observation failures distinct. No external peer is involved. |

The operator number is zero-based. `invert` negates the first Boolean
evaluation and `transition` negates the first value that differs from
the initial one. `omit` drops the first item. `gate` suppresses one
successful pattern binding at the selected site, including a single
binding in an `if let`. `reject` changes a successful operand into a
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
| `crates/weekend-db-macros/src/model.rs` | `eda445d9f33ed95e5fa60ff06d2a4029242a927119bedda2c337aaa02f2b1447` |
| `crates/weekend-db-macros/src/record.rs` | `328a45d7cfe315b3f1ff23e0627a8216ade91dcd265f62fae95a0c1b918e5ee8` |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/coordinator_recovery.rs` | `44348037701dc920aef2c1347811959dd59825118fdc84e85110b18d616d750d` |
| `xtask/src/coordinator_recovery/verify.rs` | `8dbf3a3f51369d9618e0fac4328bfe8d6d2e92013608bc686eea3946fa793f87` |
| `xtask/src/coverage_executables.rs` | `b66a6ffd7f2dee9b2fa0f4ce4986eddf4c6f8451dc9389c0cafd50f4da9c8634` |
| `xtask/src/delivery.rs` | `6fd257af131db1925e24b1ed44752d824be5e615f5f59e8361b184fb372f0d63` |
| `xtask/src/maintenance_space.rs` | `402ec5e967227f12fc6e901e393fdedb253bef1bb235b510a94f8948753b43a0` |
| `xtask/src/r1_plan/qualify/dispatch/retry.rs` | `effaa47a37a8758cf2976a9cf2e1c8be079673142113275f84e22143dca85e63` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/rust_source.rs` | `5b2e70c6ca96494204ea94d1adf8be2205135815724c321aa9739a2100434e17` |
| `xtask/src/snapshot_upgrade.rs` | `acf857f2c4cc8a40b9a1f64651cdb39fcda163aa42e792b6d9e4479edf60b73f` |
| `xtask/src/source_archive.rs` | `a698488f56c2ed5af93e334eb38c1d31b8bb5d236282835b75daf4d226929b23` |
| `fuzz/src/crdt.rs` | `d1e4d28b8725696dea685c90c8bc19961e07b8cc23b03c62acdb1b2902b57ad0` |
| `xtask/src/coverage_verify/macros.rs` | `422aea797412ad07a56da62216dcc5a3b7b3ad9148d2b604d702042c031ece2e` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |
| `xtask/src/serialization_scale.rs` | `396f0888a76395d2878c189d3a5a922206b0d055fa3b673cdaa84b88e36a78be` |
| `xtask/src/study_soak.rs` | `430b55111e7145ab89fe9ce1ec5cfe94280dbb18b11087c4164a78e818cf650b` |
| `xtask/src/delivery_matrix.rs` | `4f9dd091d8c13b533556b4a01b0fbe263f92cd37f64e904baabe54171751d0cf` |
| `xtask/src/msrv.rs` | `d876ce05f0186880ecaccad0127023f48c865fccdd936665f47f4995be3e7910` |
| `xtask/src/r1_plan/qualify/windows.rs` | `ede74d2edf20620cd990594b567bb2243eed16531501b748b61f33bde9c2f027` |
| `xtask/src/resource_campaign.rs` | `e4d14e6d1c316de2b553231802838ac9be62635ee70053e815b27af8adf2bf54` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |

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
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:150:9–150:11 | 5928..5930 | if | expand | invert/0=derive::model::decision_tests::metadata_and_field_options_have_rejected_and_valid_controls, invert/1=derive::model::decision_tests::metadata_and_field_options_have_rejected_and_valid_controls |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:150:12–150:69 | 5931..5988 | short_circuit_or | expand | invert/0=derive::model::decision_tests::metadata_and_field_options_have_rejected_and_valid_controls, invert/1=derive::model::decision_tests::metadata_and_field_options_have_rejected_and_valid_controls |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:163:9–163:11 | 6444..6446 | if | expand | invert/0=derive::model::decision_tests::metadata_and_field_options_have_rejected_and_valid_controls |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:32:43–32:45 | 1284..1286 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:34:20–34:22 | 1359..1361 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:41:13–41:15 | 1648..1650 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:68:12–68:15 | 2712..2715 | pattern_test | expand | gate/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:16:13–16:15 | 560..562 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:17:17–17:19 | 610..612 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:25:13–25:15 | 958..960 | if | expand | invert/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:63:12–63:15 | 2490..2493 | pattern_test | coordinator_protocol | gate/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:160:23–160:26 | 6588..6591 | pattern_test | sequenced_requests | gate/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:39:12–39:15 | 1170..1173 | pattern_test | stage | gate/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:290:12–290:15 | 9764..9767 | pattern_test | commit_crash | gate/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:449:12–449:15 | 15271..15274 | pattern_test | visit_item_mod | gate/0=tests::compound_conditions_cfg_exclusions_and_source_identity_are_explicit |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:472:23–472:26 | 16081..16084 | pattern_test | visit_item_mod | gate/0=tests::module_resolution_carries_cfg_and_external_paths |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:352:5–352:7 | 13077..13079 | if | reconcile | invert/0=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:516:9–516:11 | 19586..19588 | if | reconcile | invert/0=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:632:36–632:39 | 24224..24227 | pattern_test | reconcile | gate/0=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | xtask::xtask | xtask/src/artifact_trace.rs:42:9–57:19 | 1189..1891 | short_circuit_or | clean_env | invert/0=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/1=artifact_trace::tests::environment_preserves_selection_and_removes_overrides |
| E | xtask::xtask | xtask/src/artifact_trace.rs:123:16–123:18 | 4348..4350 | if | dep_files | invert/0=artifact_trace::tests_artifacts::frozen_consumers_require_all_three_unchanged_inputs |
| E | xtask::xtask | xtask/src/assurance.rs:365:23–365:26 | 13679..13682 | pattern_test | record | gate/0=assurance::tests::exact_expected_exit_rejects_success_and_another_failure |
| E | xtask::xtask | xtask/src/assurance.rs:407:12–407:15 | 15560..15563 | pattern_test | finish | gate/0=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:127:9–127:11 | 4337..4339 | if | validate | invert/0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:97:18–97:20 | 3564..3566 | if | replay | invert/0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:170:9–170:11 | 6320..6322 | if | replay | invert/0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coverage.rs:186:5–186:7 | 6019..6021 | if | validate_calibration | invert/0=coverage::tests::partial_mcdc_rejects_missing_or_arbitrary_counts |
| E | xtask::xtask | xtask/src/coverage_executables.rs:342:8–342:11 | 12567..12570 | pattern_test | execute | gate/0=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/delivery.rs:133:13–133:15 | 5058..5060 | if | inventory::visit | invert/0=delivery::tests::empty_directory_depth_is_bounded_before_recursion_exhaustion |
| E | xtask::xtask | xtask/src/fuzz.rs:480:23–480:26 | 19766..19769 | pattern_test | verify | gate/0=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/maintenance_space.rs:60:5–60:7 | 1547..1549 | if | verify_phase | invert/0=maintenance_space::tests_workloads::retry_retirement_and_fresh_reopen_bind_the_right_image_and_process |
| E | xtask::xtask | xtask/src/mutations/preview.rs:336:24–336:51 | 11990..12017 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:336:24–336:80 | 11990..12046 | match_guard | fresh_build | invert/0=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/2=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/mutations/preview.rs:336:24–336:80 | 11990..12046 | short_circuit_and | fresh_build | invert/0=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/1=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness, invert/2=mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness |
| E | xtask::xtask | xtask/src/notices.rs:78:8–78:11 | 2498..2501 | pattern_test | candidates | gate/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/r1_plan.rs:198:8–198:11 | 6035..6038 | pattern_test | selection | gate/0=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:52:17–52:19 | 2466..2468 | if | apply | invert/0=r1_plan::qualify::dispatch::retry::tests::every_retry_page_and_job_updates_only_its_own_dispatch |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:169:12–169:15 | 5718..5721 | pattern_test | stage | gate/0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/replica_progress.rs:329:12–329:15 | 10185..10188 | pattern_test | reconcile | gate/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:801:12–801:15 | 25912..25915 | pattern_test | check | gate/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:815:32–815:35 | 26461..26464 | pattern_test | check | gate/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:876:9–876:11 | 28704..28706 | if | observe_with_prior | invert/0=replica_progress::tests::later_recovery_cannot_mask_a_regressing_operation_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:916:8–916:11 | 30111..30114 | pattern_test | admit | gate/0=replica_progress::tests::existing_or_dangling_observation_rejects_before_replication |
| E | xtask::xtask | xtask/src/resource_probe.rs:125:5–125:7 | 4339..4341 | if | cache_text | invert/0=resource_probe::tests_workloads::instrumentation_updates_only_the_requested_independent_copies |
| E | xtask::xtask | xtask/src/resource_probe.rs:144:20–144:22 | 4978..4980 | if | cache_text | invert/0=resource_probe::tests_workloads::instrumentation_updates_only_the_requested_independent_copies |
| E | xtask::xtask | xtask/src/resource_probe.rs:196:5–196:7 | 6661..6663 | if | instrument | invert/0=resource_probe::tests_workloads::instrumentation_updates_only_the_requested_independent_copies |
| E | xtask::xtask | xtask/src/rust_source.rs:26:16–26:18 | 891..893 | if | files | invert/0=rust_source::tests_planning::depfile_enumeration_matches_exact_extension_and_visits_nested_outputs |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:68:12–69:48 | 1915..2010 | short_circuit_and | unchanged | invert/0=snapshot_upgrade::tests_workloads::independent_endpoint_drift_and_distinct_local_and_durable_revisions, invert/1=snapshot_upgrade::tests_workloads::independent_endpoint_drift_and_distinct_local_and_durable_revisions |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:68:12–70:56 | 1915..2066 | short_circuit_and | unchanged | invert/0=snapshot_upgrade::tests_workloads::independent_endpoint_drift_and_distinct_local_and_durable_revisions, invert/1=snapshot_upgrade::tests_workloads::independent_endpoint_drift_and_distinct_local_and_durable_revisions, invert/2=snapshot_upgrade::tests_workloads::independent_endpoint_drift_and_distinct_local_and_durable_revisions |
| E | xtask::xtask | xtask/src/soak.rs:308:8–308:11 | 10336..10339 | pattern_test | driver_command | gate/0=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:141:9–141:11 | 4812..4814 | if | summary | invert/0=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:270:5–270:7 | 9408..9410 | if | verify_duration | invert/0=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/source_archive.rs:84:28–84:31 | 2205..2208 | pattern_test | revision | gate/0=source_archive::tests_planning::archive_commands_pin_the_revision_inputs_and_unfiltered_lock_bytes |
| E | xtask::xtask | xtask/src/toolchain.rs:344:17–344:19 | 11059..11061 | if | consumers | invert/0=toolchain::tests::windows_commands_put_import_library_only_after_link |
| E | xtask::xtask | xtask/src/toolchain.rs:82:9–82:11 | 2633..2635 | if | configuration | invert/0=toolchain::tests::configuration_hashes_override_and_config_without_credentials |
| E | xtask::xtask | xtask/src/trace_model.rs:72:16–72:18 | 2339..2341 | if | decode | invert/0=trace_model::tests::invalid_v2_validation_and_unknown_version_reject |
| E | xtask::xtask | xtask/src/trace_model.rs:118:35–118:37 | 4053..4055 | if | expected | invert/0=trace_model::tests::hand_checked_whole_database_empty_publication_and_terminal_states |
| E | xtask::xtask | xtask/src/trace_model.rs:145:36–145:39 | 5290..5293 | pattern_test | expected | gate/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:159:32–159:35 | 5978..5981 | pattern_test | expected | gate/0=trace_model::tests::v2_validation_matrix_and_v1_prefix_are_frozen |
| E | xtask::xtask | xtask/src/trace_model.rs:184:32–184:35 | 7077..7080 | pattern_test | expected | gate/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:68:9–68:11 | 2709..2711 | if | expand | gate/0=derive::record::decision_tests::record_options_and_struct_shape_reject_ambiguity |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:83:9–83:11 | 3097..3099 | if | expand | invert/0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:96:5–96:7 | 3534..3536 | if | expand | invert/0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:12:9–12:11 | 439..441 | if | expand | invert/0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:63:9–63:11 | 2487..2489 | if | coordinator_protocol | gate/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:160:20–160:22 | 6585..6587 | if | sequenced_requests | gate/0=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:39:9–39:11 | 1167..1169 | if | stage | gate/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:290:9–290:11 | 9761..9763 | if | commit_crash | gate/0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:39:9–39:11 | 997..999 | if | write | transition/0=crdt::deterministic_crdt_inputs_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:21–57:88 | 2239..2306 | short_circuit_or | peer_transport | invert/0=peer::replay_peer, invert/1=peer::replay_peer, transition/2=peer::replay_peer, invert/3=peer::replay_peer, invert/4=peer::replay_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:34–57:88 | 2252..2306 | short_circuit_and | peer_transport | invert/0=peer::replay_peer, transition/1=peer::replay_peer, invert/2=peer::replay_peer, invert/3=peer::replay_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:35–57:72 | 2253..2290 | short_circuit_or | peer_transport | invert/0=peer::replay_peer, transition/1=peer::replay_peer, invert/2=peer::replay_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:57:48–57:72 | 2266..2290 | short_circuit_and | peer_transport | transition/0=peer::replay_peer, invert/1=peer::replay_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:94:20–94:22 | 2580..2582 | if | expected_poll | invert/0=snapshot::snapshot_cases_replay, transition/1=snapshot::snapshot_cases_replay, invert/2=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:94:23–95:68 | 2583..2680 | short_circuit_or | expected_poll | invert/0=snapshot::snapshot_cases_replay, transition/1=snapshot::snapshot_cases_replay, invert/2=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:95:21–95:67 | 2633..2679 | short_circuit_and | expected_poll | transition/0=snapshot::snapshot_cases_replay, invert/1=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:259:20–259:22 | 8196..8198 | if | snapshot_install_schedule | transition/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:62:18–62:45 | 2340..2367 | match_guard | schema_index_migration | transition/0=typed::replay_typed_schedules |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:72:18–72:65 | 2817..2864 | match_guard | schema_index_migration | transition/0=typed::replay_typed_schedules |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:449:9–449:11 | 15268..15270 | if | visit_item_mod | gate/0=tests::compound_conditions_cfg_exclusions_and_source_identity_are_explicit |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:472:20–472:22 | 16078..16080 | if | visit_item_mod | gate/0=tests::module_resolution_carries_cfg_and_external_paths |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:259:13–259:15 | 8352..8354 | if | enter | invert/0=tests::compound_conditions_cfg_exclusions_and_source_identity_are_explicit, transition/1=tests::generated_code_and_unresolved_modules_are_visible |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:259:16–259:55 | 8355..8394 | short_circuit_or | enter | invert/0=tests::compound_conditions_cfg_exclusions_and_source_identity_are_explicit, transition/1=tests::generated_code_and_unresolved_modules_are_visible |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:262:13–262:15 | 8495..8497 | if | enter | transition/0=tests::generated_code_and_unresolved_modules_are_visible |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:632:33–632:35 | 24221..24223 | if | reconcile | gate/0=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:711:23–711:25 | 28116..28118 | if | reconcile | transition/0=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | xtask::xtask | xtask/src/artifact_trace.rs:43:18–44:51 | 1265..1339 | short_circuit_or | clean_env | transition/0=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/1=artifact_trace::tests::environment_preserves_selection_and_removes_overrides |
| E | xtask::xtask | xtask/src/artifact_trace.rs:43:18–45:52 | 1265..1391 | short_circuit_or | clean_env | transition/0=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/1=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, transition/2=artifact_trace::tests_artifacts::trace_environment_retains_only_expected_toolchain_inputs |
| E | xtask::xtask | xtask/src/artifact_trace.rs:43:18–46:53 | 1265..1444 | short_circuit_or | clean_env | transition/0=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/1=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, transition/2=artifact_trace::tests_artifacts::trace_environment_retains_only_expected_toolchain_inputs, transition/3=artifact_trace::tests::environment_preserves_selection_and_removes_overrides |
| E | xtask::xtask | xtask/src/artifact_trace.rs:43:18–57:18 | 1265..1890 | short_circuit_or | clean_env | transition/0=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/1=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, transition/2=artifact_trace::tests_artifacts::trace_environment_retains_only_expected_toolchain_inputs, transition/3=artifact_trace::tests::environment_preserves_selection_and_removes_overrides, invert/4=artifact_trace::tests::environment_preserves_selection_and_removes_overrides |
| E | xtask::xtask | xtask/src/assurance.rs:365:20–365:22 | 13676..13678 | if | record | gate/0=assurance::tests::exact_expected_exit_rejects_success_and_another_failure |
| E | xtask::xtask | xtask/src/assurance.rs:407:9–407:11 | 15557..15559 | if | finish | gate/0=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/benchmark.rs:105:17–105:19 | 3663..3665 | if | workload | transition/0=benchmark::tests::workload_requires_each_case_and_the_final_history_size_in_both_modes |
| E | xtask::xtask | xtask/src/clean.rs:35:13–35:15 | 1089..1091 | if | plan | invert/0=clean::tests::all_paths_are_validated_before_removing_any, transition/1=clean::tests::all_paths_are_validated_before_removing_any |
| E | xtask::xtask | xtask/src/clean.rs:35:16–38:41 | 1092..1243 | short_circuit_or | plan | invert/0=clean::tests::all_paths_are_validated_before_removing_any, transition/1=clean::tests::all_paths_are_validated_before_removing_any |
| E | xtask::xtask | xtask/src/compatibility.rs:123:26–123:28 | 3979..3981 | if | overlay | transition/0=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:174:5–174:7 | 5507..5509 | if | expected_identity | transition/0=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/coverage.rs:414:9–414:11 | 14442..14444 | if | run | invert/0=coverage::tests_artifacts::independent_effects_are_calibrated_before_workspace_reporting |
| E | xtask::xtask | xtask/src/coverage.rs:467:9–467:11 | 16773..16775 | if | run | invert/0=coverage::tests_artifacts::independent_effects_are_calibrated_before_workspace_reporting |
| E | xtask::xtask | xtask/src/coverage.rs:470:9–470:11 | 16880..16882 | if | run | invert/0=coverage::tests_artifacts::independent_effects_are_calibrated_before_workspace_reporting |
| E | xtask::xtask | xtask/src/coverage.rs:224:5–224:7 | 7138..7140 | if | check_instrumentation | gate/0=coverage::tests::unrelated_probe_failure_is_recorded_as_rejected |
| E | xtask::xtask | xtask/src/coverage.rs:224:8–224:11 | 7141..7144 | pattern_test | check_instrumentation | gate/0=coverage::tests::unrelated_probe_failure_is_recorded_as_rejected |
| E | xtask::xtask | xtask/src/coverage.rs:21:5–21:7 | 772..774 | if | exclusions | gate/0=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage.rs:21:8–21:11 | 775..778 | pattern_test | exclusions | gate/0=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage.rs:262:5–262:7 | 8783..8785 | if | checked_llvm | transition/0=coverage::tests::llvm_zero_exit_with_mapping_warning_is_degraded, invert/1=coverage::tests::llvm_zero_exit_with_mapping_warning_is_degraded |
| E | xtask::xtask | xtask/src/coverage.rs:262:8–262:34 | 8786..8812 | short_circuit_or | checked_llvm | transition/0=coverage::tests::llvm_zero_exit_with_mapping_warning_is_degraded, invert/1=coverage::tests::llvm_zero_exit_with_mapping_warning_is_degraded |
| E | xtask::xtask | xtask/src/coverage_executables.rs:342:5–342:7 | 12564..12566 | if | execute | gate/0=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_executables.rs:476:42–476:44 | 17350..17352 | if | run | invert/0=coverage_executables::tests_artifacts::only_selected_test_binaries_contribute_a_parent_profile |
| E | xtask::xtask | xtask/src/coverage_executables.rs:229:9–229:11 | 8117..8119 | if | execute | invert/0=coverage_executables::tests_artifacts::empty_profiles_remain_unqualified_and_child_launches_stay_separate |
| E | xtask::xtask | xtask/src/coverage_executables.rs:234:9–234:11 | 8278..8280 | if | execute | invert/0=coverage_executables::tests_artifacts::empty_profiles_remain_unqualified_and_child_launches_stay_separate |
| E | xtask::xtask | xtask/src/coverage_executables.rs:248:9–248:11 | 8681..8683 | if | execute | invert/0=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:211:9–211:11 | 6619..6621 | if | measure | invert/0=coverage_verify::macros::tests_artifacts::replay_rejects_changed_merged_profile_after_exact_diagnostic |
| E | xtask::xtask | xtask/src/faults.rs:82:5–82:7 | 2482..2484 | if | inventory | invert/0=faults::tests_workloads::relocation_rejects_nonregular_fixture_before_running_any_external_step |
| E | xtask::xtask | xtask/src/fuzz.rs:480:20–480:22 | 19763..19765 | if | verify | gate/0=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/mutations.rs:359:9–359:11 | 12178..12180 | if | copy_source | invert/0=mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape |
| E | xtask::xtask | xtask/src/mutations.rs:428:5–428:7 | 14260..14262 | if | finish_output | invert/0=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs, transition/1=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs, invert/2=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs |
| E | xtask::xtask | xtask/src/mutations.rs:428:8–429:67 | 14263..14366 | short_circuit_or | finish_output | invert/0=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs, transition/1=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs, invert/2=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs |
| E | xtask::xtask | xtask/src/mutations.rs:429:13–429:66 | 14312..14365 | short_circuit_and | finish_output | transition/0=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs, invert/1=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:94:5–94:7 | 2897..2899 | if | run | gate/0=mutations::preview::tests_planning::list_only_preview_rechecks_draft_line_and_registry_source |
| E | xtask::xtask | xtask/src/mutations/preview.rs:94:8–94:11 | 2900..2903 | pattern_test | run | gate/0=mutations::preview::tests_planning::list_only_preview_rechecks_draft_line_and_registry_source |
| E | xtask::xtask | xtask/src/notices.rs:78:5–78:7 | 2495..2497 | if | candidates | gate/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:103:20–103:54 | 3485..3519 | short_circuit_or | candidates::walk | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:246:9–246:11 | 9332..9334 | if | collect | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:246:12–247:74 | 9335..9462 | short_circuit_and | collect | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:251:9–251:11 | 9575..9577 | if | collect | invert/0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:254:9–254:11 | 9719..9721 | if | collect | invert/0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:254:12–259:15 | 9722..9971 | short_circuit_and | collect | invert/0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices, invert/1=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/r1_plan.rs:198:5–198:7 | 6032..6034 | if | selection | gate/0=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:207:12–207:14 | 7228..7230 | if | plan_for | invert/0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:233:9–233:11 | 8503..8505 | if | save | invert/0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:274:13–274:15 | 9801..9803 | if | extract | transition/0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:71:9–71:11 | 1975..1977 | if | check | invert/0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:169:9–169:11 | 5715..5717 | if | stage | gate/0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:163:9–163:11 | 4702..4704 | if | job | invert/0=r1_plan::qualify::worker::tests::incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected |
| E | xtask::xtask | xtask/src/replica_progress.rs:329:9–329:11 | 10182..10184 | if | reconcile | gate/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:801:9–801:11 | 25909..25911 | if | check | gate/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:815:29–815:31 | 26458..26460 | if | check | gate/0=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:916:5–916:7 | 30108..30110 | if | admit | gate/0=replica_progress::tests::existing_or_dangling_observation_rejects_before_replication |
| E | xtask::xtask | xtask/src/serialization_scale.rs:53:9–53:11 | 1358..1360 | if | shape | invert/0=serialization_scale::tests_workloads::axes_have_distinct_case_labels_and_only_breadth_can_exhaust |
| E | xtask::xtask | xtask/src/serialization_scale.rs:71:26–71:28 | 1888..1890 | if | cases | invert/0=serialization_scale::tests_workloads::axes_have_distinct_case_labels_and_only_breadth_can_exhaust |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:363:23–363:25 | 11337..11339 | if | ship_export | transition/0=snapshot_upgrade::tests_workloads::shipment_receipts_must_match_the_selected_reopened_image |
| E | xtask::xtask | xtask/src/soak.rs:308:5–308:7 | 10333..10335 | if | driver_command | gate/0=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:310:9–310:11 | 10415..10417 | if | driver_command | transition/0=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/source_archive.rs:84:25–84:27 | 2202..2204 | if | revision | gate/0=source_archive::tests_planning::archive_commands_pin_the_revision_inputs_and_unfiltered_lock_bytes |
| E | xtask::xtask | xtask/src/study_soak.rs:172:17–173:56 | 5205..5284 | short_circuit_and | accepts | invert/0=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/1=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup |
| E | xtask::xtask | xtask/src/study_soak.rs:172:17–174:41 | 5205..5325 | short_circuit_and | accepts | invert/0=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/1=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/2=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup |
| E | xtask::xtask | xtask/src/study_soak.rs:172:17–175:41 | 5205..5366 | short_circuit_and | accepts | invert/0=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/1=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/2=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/3=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup |
| E | xtask::xtask | xtask/src/study_soak.rs:172:17–176:54 | 5205..5420 | short_circuit_and | accepts | invert/0=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/1=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/2=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/3=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/4=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup |
| E | xtask::xtask | xtask/src/study_soak.rs:172:17–177:81 | 5205..5501 | short_circuit_and | accepts | invert/0=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/1=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/2=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/3=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/4=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup, invert/5=study_soak::tests_workloads::container_exit_requires_exact_status_and_verified_cleanup |
| E | xtask::xtask | xtask/src/toolchain.rs:412:5–412:7 | 13899..13901 | if | plan | invert/0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:417:38–417:40 | 14154..14156 | if | plan | invert/0=toolchain::tests_planning::package_plans_bind_compilers_and_dependencies_without_executing_them |
| E | xtask::xtask | xtask/src/toolchain.rs:461:5–461:7 | 15718..15720 | if | plan | invert/0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:77:20–77:22 | 2514..2516 | if | configuration | invert/0=toolchain::tests::configuration_hashes_override_and_config_without_credentials |
| E | xtask::xtask | xtask/src/toolchain.rs:101:13–101:15 | 3402..3404 | if | cargo_home | invert/0=toolchain::tests_artifacts::overrides_require_utf8_and_distinct_config_precedence |
| E | xtask::xtask | xtask/src/toolchain.rs:103:20–103:22 | 3467..3469 | if | cargo_home | gate/0=toolchain::tests_artifacts::overrides_require_utf8_and_distinct_config_precedence |
| E | xtask::xtask | xtask/src/toolchain.rs:103:23–103:26 | 3470..3473 | pattern_test | cargo_home | gate/0=toolchain::tests_artifacts::overrides_require_utf8_and_distinct_config_precedence |
| E | xtask::xtask | xtask/src/toolchain.rs:113:8–113:10 | 3747..3749 | if | cargo_home | transition/0=toolchain::tests_artifacts::overrides_require_utf8_and_distinct_config_precedence |
| E | xtask::xtask | xtask/src/toolchain.rs:252:5–252:7 | 8162..8164 | if | compiler_environment_inner | invert/0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/trace_model.rs:134:29–134:66 | 4720..4757 | short_circuit_and | expected | transition/0=trace_model::tests::hand_checked_retained_publication_validation_and_reopen, invert/1=trace_model::tests::hand_checked_retained_publication_validation_and_reopen |
| E | xtask::xtask | xtask/src/trace_model.rs:145:33–145:35 | 5287..5289 | if | expected | gate/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:159:29–159:31 | 5975..5977 | if | expected | gate/0=trace_model::tests::v2_validation_matrix_and_v1_prefix_are_frozen |
| E | xtask::xtask | xtask/src/trace_model.rs:184:29–184:31 | 7074..7076 | if | expected | gate/0=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:65:24–65:29 | 2635..2640 | match | coordinator_protocol | redirect/0=coordinator::replay_coordinator, redirect/1=coordinator::replay_coordinator, redirect/2=coordinator::replay_coordinator |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:62:25–62:30 | 2470..2475 | match | replacement_namespace | redirect/0=namespace::replay_namespace, redirect/1=namespace::replay_namespace, redirect/2=namespace::replay_namespace, redirect/3=namespace::replay_namespace, redirect/4=namespace::replay_namespace, redirect/5=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:272:41–272:46 | 8945..8950 | match | register_causality | redirect/0=registers::replay_register_causality, redirect/1=registers::replay_register_causality, redirect/2=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:236:17–236:22 | 7285..7290 | match | snapshot_install_schedule | redirect/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, redirect/1=snapshot::snapshot_cases_replay, redirect/2=snapshot::snapshot_cases_replay, redirect/3=snapshot::snapshot_cases_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:262:17–262:22 | 8271..8276 | match | snapshot_install_schedule | redirect/0=snapshot::interrupted_upload_duplicate_then_upgrade_reopens, redirect/1=snapshot::snapshot_cases_replay, redirect/2=snapshot::snapshot_cases_replay, redirect/3=snapshot::interrupted_upload_duplicate_then_upgrade_reopens |
| E | xtask::xtask | xtask/src/compatibility.rs:45:9–45:14 | 1485..1490 | match | name | redirect/0=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/1=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/2=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision |
| E | xtask::xtask | xtask/src/compatibility.rs:52:9–52:14 | 1682..1687 | match | historical | redirect/0=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/1=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/2=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision |
| E | xtask::xtask | xtask/src/compatibility.rs:59:9–59:14 | 1883..1888 | match | fixtures | redirect/0=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/1=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision, redirect/2=compatibility::tests_local::each_profile_has_a_distinct_pair_of_drivers_and_revision |
| E | xtask::xtask | xtask/src/coverage.rs:61:9–61:14 | 1975..1980 | match | name | redirect/0=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract, redirect/1=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract, redirect/2=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract, redirect/3=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract |
| E | xtask::xtask | xtask/src/coverage.rs:76:9–76:14 | 2465..2470 | match | metric | redirect/0=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract, redirect/1=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract, redirect/2=coverage::tests_local::each_mode_and_calibration_case_has_its_own_contract |
| E | xtask::xtask | xtask/src/coverage.rs:208:5–208:7 | 6589..6591 | if | unsupported_instrumentation | invert/0=coverage::tests::unsupported_requires_the_requested_flag_diagnostic_and_a_clean_compiler_exit |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:723:33–723:95 | 25451..25513 | short_circuit_or | from_tree | invert/0=delivery_matrix::tests_artifacts::offline_archive_binds_candidate_tree_and_rejects_incomplete_matrix, invert/1=delivery_matrix::tests_artifacts::offline_archive_binds_candidate_tree_and_rejects_incomplete_matrix |
| E | xtask::xtask | xtask/src/msrv.rs:45:8–45:10 | 1470..1472 | if | minimum | invert/0=msrv::tests_artifacts::offline_minimum_and_lock_set_require_clean_matching_inputs |
| E | xtask::xtask | xtask/src/msrv.rs:111:17–111:19 | 3718..3720 | if | run_checks | invert/0=msrv::tests_artifacts::offline_checks_split_the_locked_compile_and_execution_deadlines |
| E | xtask::xtask | xtask/src/mutations.rs:453:5–453:7 | 15233..15235 | if | campaign | invert/0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/mutations.rs:524:9–524:11 | 17766..17768 | if | campaign | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:529:9–529:11 | 18003..18005 | if | campaign | gate/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:529:12–529:15 | 18006..18009 | pattern_test | campaign | gate/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:535:9–535:11 | 18266..18268 | if | campaign | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:548:13–548:15 | 18926..18928 | if | campaign | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:666:13–666:15 | 24142..24144 | if | campaign | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:700:5–700:7 | 25173..25175 | if | campaign | gate/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations.rs:700:8–700:11 | 25176..25179 | pattern_test | campaign | gate/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations/preview.rs:120:5–120:7 | 4046..4048 | if | run | invert/0=mutations::preview::tests_planning::list_only_preview_rechecks_draft_line_and_registry_source |
| E | xtask::xtask | xtask/src/mutations/preview.rs:219:9–219:11 | 7231..7233 | if | prepare | gate/0=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:219:12–219:15 | 7234..7237 | pattern_test | prepare | gate/0=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:238:9–238:11 | 8040..8042 | if | release | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations/preview.rs:242:9–242:11 | 8164..8166 | if | release | invert/0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/package.rs:281:5–281:7 | 9739..9741 | if | qualify | invert/0=package::tests_planning::failed_private_build_records_input_identity_and_refuses_overwrite |
| E | xtask::xtask | xtask/src/probe.rs:199:19–199:21 | 5882..5884 | if | odin | invert/0=probe::tests_planning::odin_staging_selects_requested_input_and_rejects_an_external_library_before_execution |
| E | xtask::xtask | xtask/src/r1_plan/qualify/windows.rs:48:39–48:41 | 1856..1858 | if | run | gate/0=r1_plan::qualify::tests_planning::platform_receipts_reject_wrong_windows_contract_and_host_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify/windows.rs:48:42–48:45 | 1859..1862 | pattern_test | run | gate/0=r1_plan::qualify::tests_planning::platform_receipts_reject_wrong_windows_contract_and_host_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:79:5–79:7 | 2255..2257 | if | attempts | invert/0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:177:9–177:11 | 5318..5320 | if | job | invert/0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/replica_progress.rs:341:30–341:75 | 10818..10863 | match_guard | reconcile | invert/0=replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision |
| E | xtask::xtask | xtask/src/replica_progress.rs:406:43–406:96 | 12463..12516 | short_circuit_or | valid_timestamp | invert/0=replica_progress::tests::saved_schema_validates_nullable_fields_identifiers_timestamps_and_relation, invert/1=replica_progress::tests::saved_schema_validates_nullable_fields_identifiers_timestamps_and_relation |
| E | xtask::xtask | xtask/src/replica_progress.rs:765:21–765:23 | 24678..24680 | if | check | gate/0=replica_progress::tests_workloads::saved_observation_replays_the_durable_receipt_and_preserves_failures |
| E | xtask::xtask | xtask/src/replica_progress.rs:765:24–765:27 | 24681..24684 | pattern_test | check | gate/0=replica_progress::tests_workloads::saved_observation_replays_the_durable_receipt_and_preserves_failures |
| E | xtask::xtask | xtask/src/replica_progress.rs:217:38–217:40 | 6040..6042 | if | new | invert/0=replica_progress::tests_workloads::transport_failure_does_not_reuse_a_prior_as_a_current_observation |
| E | xtask::xtask | xtask/src/resource_campaign.rs:74:9–74:14 | 2338..2343 | match | binary | redirect/0=resource_campaign::tests_workloads::driver_overlay_tracks_each_current_input_while_pin_comes_from_the_archive, redirect/1=resource_campaign::tests_workloads::driver_overlay_tracks_each_current_input_while_pin_comes_from_the_archive |
| E | xtask::xtask | xtask/src/serialization_scale.rs:192:30–192:35 | 5553..5558 | match | instrument | redirect/0=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites, redirect/1=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites, redirect/2=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites |
| E | xtask::xtask | xtask/src/serialization_scale.rs:26:9–26:14 | 729..734 | match | name | redirect/0=serialization_scale::tests_local::axes_are_not_interchangeable, redirect/1=serialization_scale::tests_local::axes_are_not_interchangeable |
| E | xtask::xtask | xtask/src/support.rs:433:9–446:19 | 14336..14943 | short_circuit_or | cargo_build_env | invert/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, invert/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:434:18–435:51 | 14410..14482 | short_circuit_or | cargo_build_env | transition/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:434:18–436:50 | 14410..14532 | short_circuit_or | cargo_build_env | transition/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/2=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:434:18–437:49 | 14410..14581 | short_circuit_or | cargo_build_env | transition/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/2=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, invert/3=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:434:18–446:18 | 14410..14942 | short_circuit_or | cargo_build_env | transition/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, transition/2=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, invert/3=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, invert/4=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:60:9–60:14 | 1478..1483 | match | library | redirect/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, redirect/1=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, redirect/2=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults, redirect/3=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:94:9–94:11 | 2409..2411 | if | target | transition/0=support::tests_local::platform_names_and_build_paths_are_independent_of_host_defaults |
| E | xtask::xtask | xtask/src/support.rs:122:9–122:11 | 3253..3255 | if | log | gate/0=support::tests_local::private_output_stays_out_of_the_public_command_log |
| E | xtask::xtask | xtask/src/support.rs:122:12–122:15 | 3256..3259 | pattern_test | log | gate/0=support::tests_local::private_output_stays_out_of_the_public_command_log |
| E | xtask::xtask | xtask/src/support.rs:141:9–141:11 | 3918..3920 | if | run_status | gate/0=support::tests_local::private_output_stays_out_of_the_public_command_log |
| E | xtask::xtask | xtask/src/support.rs:141:12–141:15 | 3921..3924 | pattern_test | run_status | gate/0=support::tests_local::private_output_stays_out_of_the_public_command_log |
| E | xtask::xtask | xtask/src/toolchain.rs:138:8–138:13 | 4536..4541 | match | artifacts | redirect/0=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags, redirect/1=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags, redirect/2=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags, redirect/3=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags |
| E | xtask::xtask | xtask/src/toolchain.rs:293:5–293:10 | 9495..9500 | match | library_flags | redirect/0=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags, redirect/1=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags, redirect/2=toolchain::tests_local::each_target_uses_the_required_file_names_and_link_flags |
| E | xtask::xtask | xtask/src/toolchain.rs:307:8–307:13 | 9887..9892 | match | dependency | redirect/0=toolchain::tests_planning::package_plans_bind_compilers_and_dependencies_without_executing_them, redirect/1=toolchain::tests_planning::package_plans_bind_compilers_and_dependencies_without_executing_them, redirect/2=toolchain::tests_planning::package_plans_bind_compilers_and_dependencies_without_executing_them |
