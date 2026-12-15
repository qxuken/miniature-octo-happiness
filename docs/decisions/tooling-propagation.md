# Tier A propagation at the containing function

[Method and replay](../tooling-review.md#propagation-at-a-function-boundary) · macOS arm64 · Rust 1.100.0

Each E row binds one `?` to the exact unit fixture that supplied a
successful operand. The same fixture passed without a fault in both
profiles. A test-only assertion at the return boundary checks whether
the original function continued and what error it returned.

| Trial | Required outcome |
| --- | --- |
| Natural success | The selected operand continued through `?`, the function returned success and the fixture passed. |
| Injected residual | The function returned the sentinel error without executing the continuation. |
| Swallowed residual | Resuming with the original value made the function succeed. The return assertion rejected it. |
| Substituted residual | A different error escaped without continuing. The same assertion rejected its diagnostic. |

The negative trials use a constructed error after the operand succeeds.
They exercise the local conversion and early return. They cannot prove a
real operation will fail this way, that earlier side effects roll back, or
that the caller reports failure. In particular, injected error messages
are compared by exact display text. A matching message cannot establish
concrete type identity. The older G entries retain the natural observation
history. The new checks do not supply missing natural outcomes or compiler
MC/DC.

## Scope of the reviewed pairs

The decision under review is the local choice to continue or return
an error. The positive branch runs the full named fixture. The injected
negative branch ends at the containing function, even when the enclosing
test normally expects success.

| Fixture family | Local contract | Separate evidence still needed for end-to-end claims |
| --- | --- | --- |
| Inventory, relocation, review, source and policy readers | A failed input step returns its diagnostic before yielding a successful mapping or plan. | Completeness of the scanner and the validity of the policy. |
| Receipt, coverage, benchmark, trace and scheduling checks | A failed step cannot yield a successful verdict from that invocation. | Whether the caller rejects the whole run, including sibling receipts and retries. |
| Copy, staging, proof creation, lease and cleanup helpers | A failed step returns an error to the caller. | State of the filesystem, resource release, later cleanup attempts and publication. |
| SQLite comparator, workload and progress fixtures | A failed step prevents this function from returning a successful comparison or sample. | Database durability, recovery and external acknowledgments. |

Platform names in fixtures describe the data being checked. The replay
does not run native Windows maintenance or simulate a physical failure.

## Source pins

| Source | SHA-256 |
| --- | --- |
| `tools/decision-inventory/src/relocate.rs` | `a85fce9b4f217ae160b8431489cc6dd72edce9d0b6ad9327e1b373828709779c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `tools/sqlite-baseline/src/sqlite.rs` | `895ce1949577b7f732eefae4ee771ac916cd32f353520710dee4dfbee629d236` |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/assurance.rs` | `53602a8371bc7e44e6a3d294bd03c1cd4c87c7215efbb97243ad0d9eaac147cf` |
| `xtask/src/benchmark.rs` | `3653c9156ce1af8f1b27d0e362419dd69706fac80f6dba29459455f105faddcf` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/compatibility.rs` | `036b3da70dc40dcbce45d4d0fe61894591c0674c180824fef40c7e89abfc37f4` |
| `xtask/src/coordinator_recovery.rs` | `44348037701dc920aef2c1347811959dd59825118fdc84e85110b18d616d750d` |
| `xtask/src/coverage.rs` | `3d07d03d270d14d16c4c9d960635c958dddb4e96a7ea17438da69a21e71fa5b6` |
| `xtask/src/coverage_executables.rs` | `b66a6ffd7f2dee9b2fa0f4ce4986eddf4c6f8451dc9389c0cafd50f4da9c8634` |
| `xtask/src/coverage_verify.rs` | `fc387e1831c3817da904fcb651ee65cb353bd42b0f73a11c8401d1c86587c5a1` |
| `xtask/src/coverage_verify/children.rs` | `c3074f0b8bc18e754afe5ea8ce6c1e26a1a4856af332897b803c11f919825ed7` |
| `xtask/src/coverage_verify/macros.rs` | `422aea797412ad07a56da62216dcc5a3b7b3ad9148d2b604d702042c031ece2e` |
| `xtask/src/coverage_verify/tooling.rs` | `c58981ed21beb92033a2ebf1e46a21af218d8b66f52dca10de657f891752bfc5` |
| `xtask/src/delivery_matrix.rs` | `4f9dd091d8c13b533556b4a01b0fbe263f92cd37f64e904baabe54171751d0cf` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/fuzz.rs` | `c49a25a0031ab3cbeaa6b4d303e0c396e2f7c2df8bf2825646403dcd41988680` |
| `xtask/src/helper_controls.rs` | `49040ad27c589978b71c5a956206dea29c0f5c2425d429e2389ada5604fecb37` |
| `xtask/src/incident_recovery/verify.rs` | `158273827d1d93d524cecc3a0584ed1b32d4d62b23abb3eab6eb3f0ecfe97bb3` |
| `xtask/src/macos_volume.rs` | `560c40edb20337480643a256bbcf0f863bc4ad3e9f7e2309f4d23314a1212673` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |
| `xtask/src/mutations/receipt.rs` | `90d205e2a5b63fa25d149f7f2f1a4f65d5e0309d886f59bdf4e79f5ba65276ee` |
| `xtask/src/mutations/windows_receipt.rs` | `63446c8e6801230d98b1502df2ae43b4f65223c42bb76e3036adaca215a07b9b` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/proof_set.rs` | `1c699f7f270eda5e1d46313c84de2d05a3acf37d3c68614f6afdc7ed307695d4` |
| `xtask/src/r1_plan.rs` | `dc0e440a1089e4648441f38fa6888090b1e25f07358c737f9e572d5a67fd661b` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |
| `xtask/src/r1_plan/qualify/bundle/candidate.rs` | `d609688bb080b05c9688bdb2fd0d32eb1a7b2625cc971a019074e0de72f1f90c` |
| `xtask/src/r1_plan/qualify/comparison.rs` | `c811104872c2502013343a80e481e0335c447f87ae974a0341014048c3b5fefd` |
| `xtask/src/r1_plan/qualify/dispatch.rs` | `a82765777a30f97159c2507d35c68137c4ae792541c93e9dfb59eb99b2526a4e` |
| `xtask/src/r1_plan/qualify/dispatch/retry.rs` | `effaa47a37a8758cf2976a9cf2e1c8be079673142113275f84e22143dca85e63` |
| `xtask/src/r1_plan/qualify/dispatch/unix.rs` | `52fb4930781ba67ea34c2e9aca307607391f52b30d8cc2ab9264513eb4ba04d2` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/r1_plan/qualify/worker.rs` | `b8b71f4cd12c9b9090140ce927196fc8fcd116e86d759c6bd6cd89e608f9d122` |
| `xtask/src/r1_plan/qualify/worker/hosts.rs` | `82d87aaa74ba5880da85da85ab5efa2ef1089ee5ed08309bfb023bdd5146b620` |
| `xtask/src/replica_progress.rs` | `184723772990029a7a74f958a5306be17974654390127df6587be2b688422df8` |
| `xtask/src/replica_progress/monitor.rs` | `53081b155fe4a54391d4cee507f711013dcbac79cfb2c181963f05b26066061c` |
| `xtask/src/resource_campaign.rs` | `e4d14e6d1c316de2b553231802838ac9be62635ee70053e815b27af8adf2bf54` |
| `xtask/src/resource_probe.rs` | `4b65da88f64119524ce2fe0257917214b1993625c022e07b131287eea1d2594d` |
| `xtask/src/rust_source.rs` | `5b2e70c6ca96494204ea94d1adf8be2205135815724c321aa9739a2100434e17` |
| `xtask/src/serialization_scale.rs` | `396f0888a76395d2878c189d3a5a922206b0d055fa3b673cdaa84b88e36a78be` |
| `xtask/src/snapshot_proof.rs` | `3a6f37f065f74bab278f2f6136cad970b979512f8daac485dabf77bc09811d0c` |
| `xtask/src/snapshot_upgrade.rs` | `acf857f2c4cc8a40b9a1f64651cdb39fcda163aa42e792b6d9e4479edf60b73f` |
| `xtask/src/soak.rs` | `16cfd322e40357f821510107c35500f24548edd4021f1396f3219a678bd3ad94` |
| `xtask/src/source_inventory.rs` | `e62886bfb78ec71d344f598e85b065028c32ce1d77fe8896739cffdc52bda02d` |
| `xtask/src/sqlite_baseline.rs` | `ae7333775bfd88b326acd7a2dcf713ba3f756efb11d8cbced8c57a3413a2dc5f` |
| `xtask/src/study_soak.rs` | `430b55111e7145ab89fe9ce1ec5cfe94280dbb18b11087c4164a78e818cf650b` |
| `xtask/src/study_upgrade.rs` | `7624ba2e3597701b188598d0619a48560c4c512c12c0ff84838cedaeb7734782` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |
| `xtask/src/toolchain.rs` | `a0e44e9f90a3d893fa9402a64e4c860e44f0e3029020ce9f8395978fa92fa7b5` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |
| `xtask/src/windows_trace.rs` | `4f34977a84b584686fd4182f4bac0e59a1aadcd9fba7419d991cf9214e7770d2` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:47:28–47:29 | 1933..1934 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:48:31–48:32 | 1966..1967 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:51:78–51:79 | 2113..2114 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:52:75–52:76 | 2191..2192 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:62:71–62:72 | 2484..2485 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:72:69–72:70 | 2864..2865 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:95:48–95:49 | 3785..3786 | try_propagation | propose | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:10:74–10:75 | 485..486 | try_propagation | group | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:13:42–13:43 | 597..598 | try_propagation | group | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:16:57–16:58 | 753..754 | try_propagation | group | propagate=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:36:50–36:51 | 1048..1049 | try_propagation | read | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:37:68–37:69 | 1118..1119 | try_propagation | read | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:38:22–38:23 | 1142..1143 | try_propagation | read | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:328:14–328:15 | 12205..12206 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:337:6–337:7 | 12461..12462 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:338:56–338:57 | 12519..12520 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:340:39–340:40 | 12572..12573 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:342:6–342:7 | 12653..12654 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:344:89–344:90 | 12756..12757 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:346:6–346:7 | 12804..12805 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:347:62–347:63 | 12868..12869 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:356:10–356:11 | 13284..13285 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:42:74–42:75 | 1329..1330 | try_propagation | pins | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:358:54–358:55 | 13404..13405 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:364:72–364:73 | 13629..13630 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:365:14–365:15 | 13645..13646 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:43:44–43:45 | 1376..1377 | try_propagation | pins | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:369:14–369:15 | 13807..13808 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:373:46–373:47 | 13929..13930 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:377:10–377:11 | 14100..14101 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:380:56–380:57 | 14230..14231 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:384:10–384:11 | 14349..14350 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:388:51–388:52 | 14498..14499 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:393:14–393:15 | 14697..14698 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:399:14–399:15 | 14910..14911 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:47:10–47:11 | 1500..1501 | try_propagation | pins | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:403:48–403:49 | 15057..15058 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:407:14–407:15 | 15207..15208 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:410:63–410:64 | 15338..15339 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:414:14–414:15 | 15522..15523 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:428:45–428:46 | 15956..15957 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:431:41–431:42 | 16055..16056 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:434:67–434:68 | 16183..16184 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:438:10–438:11 | 16307..16308 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:442:10–442:11 | 16454..16455 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:446:10–446:11 | 16597..16598 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:447:45–447:46 | 16644..16645 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:448:41–448:42 | 16687..16688 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:449:56–449:57 | 16745..16746 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:454:14–454:15 | 16975..16976 | try_propagation | reconcile | propagate=review::tests::position_only_rows_need_an_explicit_single_source_ledger |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:455:45–455:46 | 17022..17023 | try_propagation | reconcile | propagate=review::tests::position_only_rows_need_an_explicit_single_source_ledger |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:459:18–459:19 | 17191..17192 | try_propagation | reconcile | propagate=review::tests::position_only_rows_need_an_explicit_single_source_ledger |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:462:59–462:60 | 17276..17277 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:467:14–467:15 | 17441..17442 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:481:10–481:11 | 17884..17885 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:484:51–484:52 | 18011..18012 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:500:92–500:93 | 18956..18957 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:500:94–500:95 | 18958..18959 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:504:6–504:7 | 19084..19085 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:505:69–505:70 | 19155..19156 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:506:79–506:80 | 19236..19237 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:511:45–511:46 | 19424..19425 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:513:77–513:78 | 19544..19545 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:522:14–522:15 | 19817..19818 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:525:65–525:66 | 19917..19918 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:527:48–527:49 | 20006..20007 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:528:81–528:82 | 20089..20090 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:529:47–529:48 | 20139..20140 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:534:10–534:11 | 20287..20288 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:539:6–539:7 | 20437..20438 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:543:49–543:50 | 20603..20604 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:551:18–551:19 | 20894..20895 | try_propagation | reconcile | propagate=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:553:57–553:58 | 20967..20968 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:559:42–559:43 | 21131..21132 | try_propagation | reconcile | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:617:58–617:59 | 23434..23435 | try_propagation | reconcile | propagate=review::tests::multiway_match_keeps_the_gap_until_every_arm_has_a_control |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:751:42–751:43 | 31518..31519 | try_propagation | coordinator_source_pins | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:763:58–763:59 | 31896..31897 | try_propagation | coordinator_source_pins | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:770:6–770:7 | 32125..32126 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:771:79–771:80 | 32206..32207 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:771:81–771:82 | 32208..32209 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:774:59–774:60 | 32329..32330 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:778:92–778:93 | 32502..32503 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:782:10–782:11 | 32678..32679 | try_propagation | coordinator_source_pins | propagate=review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:22:40–22:41 | 596..597 | try_propagation | strings | propagate=review::tests::arm_controls_require_exact_order_and_distinct_one_to_one_names |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:35:6–35:7 | 996..997 | try_propagation | read | propagate=review::tests::a_historical_gap_row_remains_an_individual_gap |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:341:32–341:33 | 11782..11783 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:347:34–347:35 | 11970..11971 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:349:44–349:45 | 12050..12051 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:351:42–351:43 | 12148..12149 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:352:14–352:15 | 12164..12165 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:353:36–353:37 | 12202..12203 | try_propagation | sqlite_run | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:357:39–357:40 | 12313..12314 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:368:36–368:37 | 12760..12761 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:370:18–370:19 | 12841..12842 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:375:66–375:67 | 13020..13021 | try_propagation | sqlite_run | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:376:71–376:72 | 13093..13094 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:378:39–378:40 | 13168..13169 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:379:55–379:56 | 13225..13226 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:381:20–381:21 | 13280..13281 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:382:14–382:15 | 13296..13297 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:383:39–383:40 | 13337..13338 | try_propagation | sqlite_run | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:384:23–384:24 | 13362..13363 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:161:34–161:35 | 5156..5157 | try_propagation | verify_path | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:166:32–166:33 | 5331..5332 | try_propagation | verify_path | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:171:32–171:33 | 5426..5427 | try_propagation | sync_output | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:172:20–172:21 | 5448..5449 | try_propagation | sync_output | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:183:61–183:62 | 5898..5899 | try_propagation | sync_output | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:183:63–183:64 | 5900..5901 | try_propagation | sync_output | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:183:75–183:76 | 5912..5913 | try_propagation | sync_output | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:194:40–194:41 | 6278..6279 | try_propagation | verified_copy | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:199:26–199:27 | 6398..6399 | try_propagation | verified_copy | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:201:37–201:38 | 6444..6445 | try_propagation | verified_copy | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:212:15–212:16 | 6834..6835 | try_propagation | verified_copy | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:213:15–213:16 | 6851..6852 | try_propagation | verified_copy | propagate=tests::invalid_catalog_columns_and_last_retained_view_are_reported |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:214:40–214:41 | 6893..6894 | try_propagation | verified_copy | propagate=tests::reclamation_rolls_back_partial_delete_count_and_commit_failures |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:215:24–215:25 | 6919..6920 | try_propagation | verified_copy | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:264:30–264:31 | 8794..8795 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:266:34–266:35 | 8876..8877 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:283:86–283:87 | 9472..9473 | try_propagation | sqlite_run | propagate=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | xtask::xtask | xtask/src/artifact_trace.rs:394:38–394:39 | 13904..13905 | try_propagation | cleanup_commands | propagate=artifact_trace::tests::cleanup_requires_matching_owned_uuid_pair |
| E | xtask::xtask | xtask/src/assurance.rs:32:62–32:63 | 1001..1002 | try_propagation | fresh | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:32:64–32:65 | 1003..1004 | try_propagation | fresh | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:33:96–33:97 | 1101..1102 | try_propagation | fresh | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:34:33–34:34 | 1136..1137 | try_propagation | fresh | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:310:41–310:42 | 11528..11529 | try_propagation | request | propagate=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/assurance.rs:320:36–320:37 | 11850..11851 | try_propagation | request | propagate=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/assurance.rs:376:20–376:21 | 14354..14355 | try_propagation | record | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/assurance.rs:92:46–92:47 | 3339..3340 | try_propagation | create | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:96:41–96:42 | 3537..3538 | try_propagation | from_directory | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:104:57–104:58 | 3812..3813 | try_propagation | from_directory | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:108:24–108:25 | 3978..3979 | try_propagation | from_directory | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:111:89–111:90 | 4111..4112 | try_propagation | from_directory | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/assurance.rs:114:92–114:93 | 4293..4294 | try_propagation | from_directory | propagate=assurance::tests::campaign_source_drift_and_timeout_never_qualify |
| E | xtask::xtask | xtask/src/assurance.rs:122:24–122:25 | 4680..4681 | try_propagation | from_directory | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/assurance.rs:177:72–177:73 | 6392..6393 | try_propagation | command_exit | propagate=assurance::tests::exact_expected_exit_rejects_success_and_another_failure |
| E | xtask::xtask | xtask/src/benchmark.rs:292:57–292:58 | 10636..10637 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:296:51–296:52 | 10798..10799 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:299:52–299:53 | 10923..10924 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:303:47–303:48 | 11100..11101 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:311:53–311:54 | 11389..11390 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:314:46–314:47 | 11495..11496 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:336:51–336:52 | 12067..12068 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:342:42–342:43 | 12344..12345 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:348:63–348:64 | 12642..12643 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:351:51–351:52 | 12754..12755 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:362:76–362:77 | 13317..13318 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:363:77–363:78 | 13396..13397 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:368:31–368:32 | 13580..13581 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:374:10–374:11 | 13722..13723 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:377:69–377:70 | 13827..13828 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:119:48–119:49 | 4210..4211 | try_propagation | workload | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:130:43–130:44 | 4579..4580 | try_propagation | workload | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:135:63–135:64 | 4755..4756 | try_propagation | workload | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:154:66–154:67 | 5374..5375 | try_propagation | summarize | propagate=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/benchmark.rs:204:47–204:48 | 7095..7096 | try_propagation | retained_text | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:210:26–210:27 | 7315..7316 | try_propagation | retained_text | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:212:39–212:40 | 7380..7381 | try_propagation | retained_text | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:224:89–224:90 | 7872..7873 | try_propagation | successful_command | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:231:57–231:58 | 8183..8184 | try_propagation | successful_command | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:267:46–267:47 | 9630..9631 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/benchmark.rs:272:78–272:79 | 9825..9826 | try_propagation | verify | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/clean.rs:54:42–54:43 | 1753..1754 | try_propagation | plan | propagate=clean::tests::cleanup_keeps_proofs_and_runner_until_explicitly_requested |
| E | xtask::xtask | xtask/src/compatibility.rs:306:14–306:15 | 10092..10093 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:315:42–315:43 | 10442..10443 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:326:14–326:15 | 10812..10813 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:337:17–337:18 | 11280..11281 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:344:27–344:28 | 11488..11489 | try_propagation | require_receipts | propagate=compatibility::tests::snapshot_receipts_reject_wrong_revisions_digest_or_peer |
| E | xtask::xtask | xtask/src/compatibility.rs:84:78–84:79 | 2666..2667 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:108:37–108:38 | 3412..3413 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:109:29–109:30 | 3442..3443 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:113:79–113:80 | 3658..3659 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:122:77–122:78 | 3951..3952 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:131:6–131:7 | 4237..4238 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:133:65–133:66 | 4342..4343 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:135:70–135:71 | 4420..4421 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:139:6–139:7 | 4559..4560 | try_propagation | overlay | propagate=compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes |
| E | xtask::xtask | xtask/src/compatibility.rs:290:35–290:36 | 9460..9461 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:297:10–297:11 | 9691..9692 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:298:40–298:41 | 9733..9734 | try_propagation | storage_cases | propagate=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:50:42–50:43 | 1523..1524 | try_propagation | regular | propagate=coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:51:46–51:47 | 1571..1572 | try_propagation | regular | propagate=coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:66:50–66:51 | 2108..2109 | try_propagation | artifacts | propagate=coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:80:46–80:47 | 2594..2595 | try_propagation | artifacts | propagate=coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:96:83–96:84 | 3359..3360 | try_propagation | artifacts | propagate=coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:174:27–174:28 | 5988..5989 | try_propagation | retain | propagate=coordinator_recovery::tests::retained_executable_matches_and_build_path_is_unavailable |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:175:27–175:28 | 6017..6018 | try_propagation | retain | propagate=coordinator_recovery::tests::retained_executable_matches_and_build_path_is_unavailable |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:179:26–179:27 | 6269..6270 | try_propagation | retain | propagate=coordinator_recovery::tests::retained_executable_matches_and_build_path_is_unavailable |
| E | xtask::xtask | xtask/src/coverage.rs:35:72–35:73 | 1345..1346 | try_propagation | append_exclusion | propagate=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage.rs:48:38–48:39 | 1697..1698 | try_propagation | with_sysroot | propagate=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage.rs:49:74–49:75 | 1773..1774 | try_propagation | with_sysroot | propagate=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage.rs:102:71–102:72 | 3188..3189 | try_propagation | metric_counts | propagate=coverage::tests::branch_and_condition_do_not_claim_mcdc |
| E | xtask::xtask | xtask/src/coverage.rs:106:41–106:42 | 3308..3309 | try_propagation | metric_counts | propagate=coverage::tests::branch_and_condition_do_not_claim_mcdc |
| E | xtask::xtask | xtask/src/coverage.rs:110:42–110:43 | 3433..3434 | try_propagation | metric_counts | propagate=coverage::tests::branch_and_condition_do_not_claim_mcdc |
| E | xtask::xtask | xtask/src/coverage.rs:121:42–121:43 | 3749..3750 | try_propagation | export_data | propagate=coverage::tests::export_cannot_silently_ignore_other_data_sets |
| E | xtask::xtask | xtask/src/coverage.rs:136:38–136:39 | 4155..4156 | try_propagation | coverage_files | propagate=coverage::tests::remapped_sysroot_and_wrong_target_are_outside_measured_scope |
| E | xtask::xtask | xtask/src/coverage.rs:139:43–139:44 | 4256..4257 | try_propagation | coverage_files | propagate=coverage::tests::remapped_sysroot_and_wrong_target_are_outside_measured_scope |
| E | xtask::xtask | xtask/src/coverage.rs:23:50–23:51 | 965..966 | try_propagation | exclusions | propagate=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage_executables.rs:355:43–355:44 | 13031..13032 | try_propagation | execute | propagate=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_executables.rs:356:6–356:7 | 13039..13040 | try_propagation | execute | propagate=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_executables.rs:208:26–208:27 | 7361..7362 | try_propagation | execute | propagate=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_executables.rs:210:25–210:26 | 7425..7426 | try_propagation | execute | propagate=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_executables.rs:214:53–214:54 | 7614..7615 | try_propagation | execute | propagate=coverage_executables::tests::actual_failed_process_never_reaches_llvm |
| E | xtask::xtask | xtask/src/coverage_verify.rs:332:23–332:24 | 11551..11552 | try_propagation | inventory | propagate=coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection |
| E | xtask::xtask | xtask/src/coverage_verify.rs:338:46–338:47 | 11759..11760 | try_propagation | inventory | propagate=coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection |
| E | xtask::xtask | xtask/src/coverage_verify.rs:340:52–340:53 | 11849..11850 | try_propagation | inventory | propagate=coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection |
| E | xtask::xtask | xtask/src/coverage_verify.rs:364:19–364:20 | 12566..12567 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:366:35–366:36 | 12639..12640 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:367:22–367:23 | 12664..12665 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:373:25–373:26 | 12833..12834 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:374:35–374:36 | 12871..12872 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:376:23–376:24 | 12931..12932 | try_propagation | profiles | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:419:39–419:40 | 14438..14439 | try_propagation | source_key | propagate=coverage_verify::tests::shared_sources_resolve_only_inside_the_production_tree |
| E | xtask::xtask | xtask/src/coverage_verify.rs:54:15–54:16 | 1699..1700 | try_propagation | read | propagate=coverage_verify::tests::llvm_execution_requires_a_matching_diagnostic_except_for_version |
| E | xtask::xtask | xtask/src/coverage_verify.rs:55:40–55:41 | 1741..1742 | try_propagation | read | propagate=coverage_verify::tests::llvm_execution_requires_a_matching_diagnostic_except_for_version |
| E | xtask::xtask | xtask/src/coverage_verify.rs:840:44–840:45 | 30176..30177 | try_propagation | profile_name | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:843:33–843:34 | 30266..30267 | try_propagation | profile_name | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:844:68–844:69 | 30336..30337 | try_propagation | profile_name | propagate=coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids |
| E | xtask::xtask | xtask/src/coverage_verify.rs:858:27–858:28 | 30697..30698 | try_propagation | receipt_hash | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify.rs:111:19–111:20 | 3404..3405 | try_propagation | log | propagate=coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection |
| E | xtask::xtask | xtask/src/coverage_verify.rs:112:32–112:33 | 3438..3439 | try_propagation | log | propagate=coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection |
| E | xtask::xtask | xtask/src/coverage_verify.rs:200:52–200:53 | 6704..6705 | try_propagation | harness | propagate=coverage_verify::tests::harness_reconstruction_respects_matching_manifest_sections |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:60:54–60:55 | 1917..1918 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:60:91–60:92 | 1954..1955 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:65:71–65:72 | 2226..2227 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:70:43–70:44 | 2413..2414 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:71:67–71:68 | 2482..2483 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:72:61–72:62 | 2545..2546 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:79:61–79:62 | 2823..2824 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:88:56–88:57 | 3164..3165 | try_propagation | bind | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:95:51–95:52 | 3476..3477 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:108:44–108:45 | 3993..3994 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:109:47–109:48 | 4042..4043 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:112:45–112:46 | 4151..4152 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:115:43–115:44 | 4243..4244 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:117:10–117:11 | 4292..4293 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:121:35–121:36 | 4439..4440 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:122:84–122:85 | 4525..4526 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:135:68–135:69 | 5147..5148 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:140:71–140:72 | 5431..5432 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:153:42–153:43 | 6042..6043 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:156:47–156:48 | 6141..6142 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:158:75–158:76 | 6271..6272 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:177:41–177:42 | 7218..7219 | try_propagation | receipt | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:70:37–70:38 | 1918..1919 | try_propagation | diagnostic | propagate=coverage_verify::macros::tests::diagnostic_requires_exact_primary_error_and_no_extra_messages |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:29:53–29:54 | 1170..1171 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:29:64–29:65 | 1181..1182 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:30:53–30:54 | 1237..1238 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:36:43–36:44 | 1490..1491 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:37:66–37:67 | 1558..1559 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:38:71–38:72 | 1631..1632 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:39:65–39:66 | 1698..1699 | try_propagation | summarize | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:78:53–78:54 | 3126..3127 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:78:81–78:82 | 3154..3155 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:79:47–79:48 | 3204..3205 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:79:74–79:75 | 3231..3232 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:85:73–85:74 | 3508..3509 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:95:30–95:31 | 3764..3765 | try_propagation | aggregate | propagate=coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:116:44–116:45 | 4623..4624 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:126:74–126:75 | 5067..5068 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:127:47–127:48 | 5116..5117 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:130:47–130:48 | 5227..5228 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:135:68–135:69 | 5431..5432 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:136:80–136:81 | 5513..5514 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:144:40–144:41 | 5875..5876 | try_propagation | receipt | propagate=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:18:71–18:72 | 768..769 | try_propagation | counts | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:19:72–19:73 | 842..843 | try_propagation | counts | propagate=coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:394:51–394:52 | 13302..13303 | try_propagation | verify_windows_trace | propagate=delivery_matrix::tests::delivery_windows_trace_requires_each_outcome_and_the_delivered_dll |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:407:71–407:72 | 13878..13879 | try_propagation | verify_windows_trace | propagate=delivery_matrix::tests::delivery_windows_trace_requires_each_outcome_and_the_delivered_dll |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:106:78–106:79 | 2842..2843 | try_propagation | compare_inventory | propagate=delivery_matrix::tests::delivery_inventories_match_bytes_and_normalize_only_windows_manifests |
| E | xtask::xtask | xtask/src/faults.rs:81:37–81:38 | 2475..2476 | try_propagation | inventory | propagate=faults::operations_stage_only_tracked_files_and_record_failed_commands |
| E | xtask::xtask | xtask/src/faults.rs:268:19–268:20 | 8364..8365 | try_propagation | cleanup_with | propagate=faults::tests::cleanup_attempts_both_retirements_and_both_absence_probes |
| E | xtask::xtask | xtask/src/faults.rs:270:45–270:46 | 8474..8475 | try_propagation | cleanup_with | propagate=faults::tests::cleanup_attempts_both_retirements_and_both_absence_probes |
| E | xtask::xtask | xtask/src/fuzz.rs:289:43–289:44 | 11676..11677 | try_propagation | retained_log | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:295:25–295:26 | 11905..11906 | try_propagation | retained_log | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:297:33–297:34 | 11964..11965 | try_propagation | retained_log | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:303:47–303:48 | 12211..12212 | try_propagation | directory | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:315:65–315:66 | 12691..12692 | try_propagation | successful_command | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:333:84–333:85 | 13500..13501 | try_propagation | successful_command | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:340:50–340:51 | 13747..13748 | try_propagation | successful_command | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:362:20–362:21 | 14690..14691 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:363:78–363:79 | 14770..14771 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:373:50–373:51 | 15160..15161 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:382:78–382:79 | 15625..15626 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:382:80–382:81 | 15627..15628 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:385:48–385:49 | 15730..15731 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:388:42–388:43 | 15832..15833 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:398:50–398:51 | 16228..16229 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:399:79–399:80 | 16309..16310 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:400:88–400:89 | 16399..16400 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:418:70–418:71 | 17107..17108 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:419:60–419:61 | 17169..17170 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:420:68–420:69 | 17239..17240 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:421:73–421:74 | 17314..17315 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:424:49–424:50 | 17419..17420 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:438:51–438:52 | 18103..18104 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:449:68–449:69 | 18510..18511 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:53:51–53:52 | 1893..1894 | try_propagation | ext4_mount | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:464:68–464:69 | 19098..19099 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:476:65–476:66 | 19633..19634 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:479:47–479:48 | 19741..19742 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:56:55–56:56 | 2007..2008 | try_propagation | ext4_mount | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:521:74–521:75 | 21625..21626 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:524:54–524:55 | 21756..21757 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:61:49–61:50 | 2200..2201 | try_propagation | ext4_mount | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:532:37–532:38 | 22179..22180 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:534:83–534:84 | 22316..22317 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:542:73–542:74 | 22700..22701 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:543:70–543:71 | 22772..22773 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:550:61–550:62 | 23079..23080 | try_propagation | verify | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:83:38–83:39 | 3055..3056 | try_propagation | targets | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/fuzz.rs:99:37–99:38 | 3575..3576 | try_propagation | targets | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/helper_controls.rs:313:25–313:26 | 10740..10741 | try_propagation | bounded_text | propagate=helper_controls::tests::deadline_and_report_bounds_reject_before_acceptance |
| E | xtask::xtask | xtask/src/helper_controls.rs:315:35–315:36 | 10801..10802 | try_propagation | bounded_text | propagate=helper_controls::tests::deadline_and_report_bounds_reject_before_acceptance |
| E | xtask::xtask | xtask/src/helper_controls.rs:109:41–109:42 | 3316..3317 | try_propagation | integration_registry | propagate=helper_controls::tests::registry_requires_every_integration_target_and_regular_bound_source |
| E | xtask::xtask | xtask/src/helper_controls.rs:110:26–110:27 | 3345..3346 | try_propagation | integration_registry | propagate=helper_controls::tests::registry_requires_every_integration_target_and_regular_bound_source |
| E | xtask::xtask | xtask/src/helper_controls.rs:111:37–111:38 | 3384..3385 | try_propagation | integration_registry | propagate=helper_controls::tests::registry_requires_every_integration_target_and_regular_bound_source |
| E | xtask::xtask | xtask/src/helper_controls.rs:117:66–117:67 | 3702..3703 | try_propagation | integration_registry | propagate=helper_controls::tests::registry_requires_every_integration_target_and_regular_bound_source |
| E | xtask::xtask | xtask/src/helper_controls.rs:204:54–204:55 | 6497..6498 | try_propagation | test_list | propagate=helper_controls::tests::real_libtest_accounts_for_assertions_and_rejects_empty_or_skipped_execution |
| E | xtask::xtask | xtask/src/helper_controls.rs:232:75–232:76 | 7467..7468 | try_propagation | validate_with_filtered | propagate=helper_controls::tests::progress_notice_requires_one_known_pending_test_and_a_terminal_result |
| E | xtask::xtask | xtask/src/helper_controls.rs:254:89–254:90 | 8594..8595 | try_propagation | validate_with_filtered | propagate=helper_controls::tests::progress_notice_requires_one_known_pending_test_and_a_terminal_result |
| E | xtask::xtask | xtask/src/helper_controls.rs:292:64–292:65 | 9956..9957 | try_propagation | validate_with_filtered | propagate=helper_controls::tests::progress_notice_requires_one_known_pending_test_and_a_terminal_result |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:167:71–167:72 | 5857..5858 | try_propagation | journals | propagate=incident_recovery::verify::tests::journals_share_identity_and_bind_distinct_slots_and_revisions |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:169:58–169:59 | 5972..5973 | try_propagation | journals | propagate=incident_recovery::verify::tests::journals_share_identity_and_bind_distinct_slots_and_revisions |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:173:37–173:38 | 6105..6106 | try_propagation | journals | propagate=incident_recovery::verify::tests::journals_share_identity_and_bind_distinct_slots_and_revisions |
| E | xtask::xtask | xtask/src/macos_volume.rs:133:75–133:76 | 4074..4075 | try_propagation | owned_disk | propagate=macos_volume::tests::cleanup_admits_only_exact_image_and_whole_gpt_device |
| E | xtask::xtask | xtask/src/macos_volume.rs:166:40–166:41 | 5292..5293 | try_propagation | disk | propagate=macos_volume::tests::cleanup_admits_only_exact_image_and_whole_gpt_device |
| E | xtask::xtask | xtask/src/macos_volume.rs:169:62–169:63 | 5444..5445 | try_propagation | disk | propagate=macos_volume::tests::cleanup_admits_only_exact_image_and_whole_gpt_device |
| E | xtask::xtask | xtask/src/macos_volume.rs:171:37–171:38 | 5513..5514 | try_propagation | disk | propagate=macos_volume::tests::cleanup_admits_only_exact_image_and_whole_gpt_device |
| E | xtask::xtask | xtask/src/mutations.rs:334:30–334:31 | 11307..11308 | try_propagation | copy_source | propagate=mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape |
| E | xtask::xtask | xtask/src/mutations.rs:367:51–367:52 | 12450..12451 | try_propagation | copy_source | propagate=mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape |
| E | xtask::xtask | xtask/src/mutations.rs:368:31–368:32 | 12483..12484 | try_propagation | copy_source | propagate=mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape |
| E | xtask::xtask | xtask/src/mutations/preview.rs:163:43–163:44 | 5450..5451 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:167:32–167:33 | 5551..5552 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:167:61–167:62 | 5580..5581 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:193:44–193:45 | 6575..6576 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:193:56–193:57 | 6587..6588 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:193:76–193:77 | 6607..6608 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:195:38–195:39 | 6663..6664 | try_propagation | acquire | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:198:38–198:39 | 6736..6737 | try_propagation | acquire | propagate=mutations::preview::tests::unowned_aliased_or_future_cache_is_never_reused |
| E | xtask::xtask | xtask/src/mutations/preview.rs:218:42–218:43 | 7220..7221 | try_propagation | prepare | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:224:69–224:70 | 7615..7616 | try_propagation | prepare | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:225:68–225:69 | 7693..7694 | try_propagation | prepare | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:226:39–226:40 | 7734..7735 | try_propagation | prepare | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:239:39–239:40 | 8099..8100 | try_propagation | release | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:243:35–243:36 | 8217..8218 | try_propagation | release | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:246:34–246:35 | 8298..8299 | try_propagation | release | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:248:48–248:49 | 8358..8359 | try_propagation | release | propagate=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:58:64–58:65 | 2293..2294 | try_propagation | check | propagate=mutations::receipt::tests::recheck_requires_matching_command_streams_and_exact_exit_reason |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:60:93–60:94 | 2416..2417 | try_propagation | check | propagate=mutations::receipt::tests::recheck_requires_matching_command_streams_and_exact_exit_reason |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:60:95–60:96 | 2418..2419 | try_propagation | check | propagate=mutations::receipt::tests::recheck_requires_matching_command_streams_and_exact_exit_reason |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:70:55–70:56 | 2815..2816 | try_propagation | check | propagate=mutations::receipt::tests::recheck_requires_matching_command_streams_and_exact_exit_reason |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:57:74–57:75 | 1814..1815 | try_propagation | command | propagate=mutations::windows_receipt::tests::archived_command_rechecks_both_streams |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:58:74–58:75 | 1890..1891 | try_propagation | command | propagate=mutations::windows_receipt::tests::archived_command_rechecks_both_streams |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:69:29–69:30 | 2365..2366 | try_propagation | command | propagate=mutations::windows_receipt::tests::archived_command_rechecks_both_streams |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:69:48–69:49 | 2384..2385 | try_propagation | command | propagate=mutations::windows_receipt::tests::archived_command_rechecks_both_streams |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:100:47–100:48 | 3385..3386 | try_propagation | binary_path | propagate=mutations::windows_receipt::tests::archived_msvc_profile_and_artifact_are_exact |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:135:78–135:79 | 4510..4511 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:140:56–140:57 | 4696..4697 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:146:60–146:61 | 4940..4941 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:146:80–146:81 | 4960..4961 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:150:52–150:53 | 5112..5113 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:151:64–151:65 | 5178..5179 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:153:42–153:43 | 5257..5258 | try_propagation | check | propagate=mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion |
| E | xtask::xtask | xtask/src/notices.rs:274:54–274:55 | 10531..10532 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:274:84–274:85 | 10561..10562 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:278:90–278:91 | 10759..10760 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:286:49–286:50 | 11180..11181 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:287:6–287:7 | 11195..11196 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:71:61–71:62 | 2250..2251 | try_propagation | candidates | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:72:68–72:69 | 2321..2322 | try_propagation | candidates | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:72:70–72:71 | 2323..2324 | try_propagation | candidates | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:96:56–96:57 | 3170..3171 | try_propagation | candidates::walk | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:96:89–96:90 | 3203..3204 | try_propagation | candidates::walk | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:100:41–100:42 | 3359..3360 | try_propagation | candidates::walk | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:103:69–103:70 | 3534..3535 | try_propagation | candidates::walk | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:109:66–109:67 | 3785..3786 | try_propagation | candidates::walk | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:117:69–117:70 | 4080..4081 | try_propagation | candidates | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:146:56–146:57 | 5180..5181 | try_propagation | inventory_path | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:156:40–156:41 | 5431..5432 | try_propagation | copy | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:163:53–163:54 | 5757..5758 | try_propagation | copy | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:164:34–164:35 | 5793..5794 | try_propagation | copy | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:179:55–179:56 | 6188..6189 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:180:6–180:7 | 6196..6197 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:181:32–181:33 | 6230..6231 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:182:72–182:73 | 6304..6305 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:182:75–182:76 | 6307..6308 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:183:43–183:44 | 6352..6353 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:18:44–18:45 | 638..639 | try_propagation | resolve | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:186:35–186:36 | 6465..6466 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:189:32–189:33 | 6557..6558 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:194:73–194:74 | 6804..6805 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:197:45–197:46 | 6906..6907 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:225:82–225:83 | 8536..8537 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:227:54–227:55 | 8628..8629 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:230:10–230:11 | 8693..8694 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:236:71–236:72 | 8965..8966 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/notices.rs:237:14–237:15 | 8982..8983 | try_propagation | collect | propagate=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/package.rs:48:75–48:76 | 1583..1584 | try_propagation | library_feature_mask | propagate=package::tests::core_cargo_features_map_to_the_delivered_abi_bits |
| E | xtask::xtask | xtask/src/package.rs:50:36–50:37 | 1701..1702 | try_propagation | library_feature_mask | propagate=package::tests::core_cargo_features_map_to_the_delivered_abi_bits |
| E | xtask::xtask | xtask/src/proof_set.rs:77:61–77:62 | 2490..2491 | try_propagation | regular | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:103:20–103:21 | 3061..3062 | try_propagation | create | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:109:35–109:36 | 3244..3245 | try_propagation | verify_files | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:110:25–110:26 | 3272..3273 | try_propagation | verify_files | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:123:63–123:64 | 3720..3721 | try_propagation | verify_files | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:130:50–130:51 | 3969..3970 | try_propagation | verify_files | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:143:53–143:54 | 4299..4300 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:146:49–146:50 | 4436..4437 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:154:38–154:39 | 4805..4806 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:155:42–155:43 | 4849..4850 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:158:33–158:34 | 4922..4923 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:160:45–160:46 | 4986..4987 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:162:77–162:78 | 5082..5083 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/proof_set.rs:162:79–162:80 | 5084..5085 | try_propagation | transfer | propagate=proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output |
| E | xtask::xtask | xtask/src/r1_plan.rs:95:39–95:40 | 2666..2667 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:96:58–96:59 | 2726..2727 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:100:24–100:25 | 2876..2877 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:101:70–101:71 | 2948..2949 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:108:56–108:57 | 3188..3189 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:109:72–109:73 | 3275..3276 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:110:71–110:72 | 3349..3350 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:117:54–117:55 | 3578..3579 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:119:73–119:74 | 3666..3667 | try_propagation | affected | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:151:50–151:51 | 4795..4796 | try_propagation | campaign_cases | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:153:76–153:77 | 4882..4883 | try_propagation | campaign_cases | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:158:27–158:28 | 4997..4998 | try_propagation | campaign_cases | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:203:66–203:67 | 6269..6270 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:216:10–216:11 | 6638..6639 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:220:49–220:50 | 6765..6766 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:220:51–220:52 | 6767..6768 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:221:47–221:48 | 6816..6817 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:221:49–221:50 | 6818..6819 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:223:10–223:11 | 6882..6883 | try_propagation | selection | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan.rs:241:57–241:58 | 7355..7356 | try_propagation | render | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:272:53–272:54 | 8537..8538 | try_propagation | render | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan.rs:32:18–32:19 | 896..897 | try_propagation | git | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:112:41–112:42 | 3795..3796 | try_propagation | validate | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:123:45–123:46 | 4162..4163 | try_propagation | validate | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:129:75–129:76 | 4376..4377 | try_propagation | validate | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:147:22–147:23 | 4883..4884 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:150:27–150:28 | 4985..4986 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:153:39–153:40 | 5120..5121 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:154:35–154:36 | 5157..5158 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:155:66–155:67 | 5225..5226 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:156:60–156:61 | 5287..5288 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:157:33–157:34 | 5322..5323 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:158:73–158:74 | 5397..5398 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:159:53–159:54 | 5452..5453 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:160:69–160:70 | 5523..5524 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:161:72–161:73 | 5597..5598 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:167:45–167:46 | 5799..5800 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:192:10–192:11 | 6647..6648 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:195:64–195:65 | 6740..6741 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:195:66–195:67 | 6742..6743 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:196:48–196:49 | 6792..6793 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:225:71–225:72 | 8283..8284 | try_propagation | plan_for | propagate=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:230:27–230:28 | 8384..8385 | try_propagation | save | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:234:48–234:49 | 8572..8573 | try_propagation | save | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:237:55–237:56 | 8645..8646 | try_propagation | save | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:252:35–252:36 | 9055..9056 | try_propagation | verify_files | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:253:26–253:27 | 9084..9085 | try_propagation | verify_files | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:255:61–255:62 | 9185..9186 | try_propagation | verify_files | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:256:72–256:73 | 9259..9260 | try_propagation | verify_files | propagate=r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle/candidate.rs:41:27–41:28 | 1282..1283 | try_propagation | check | propagate=r1_plan::qualify::bundle::candidate::tests::every_candidate_receipt_is_required_even_after_schedule_success |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle/candidate.rs:43:64–43:65 | 1390..1391 | try_propagation | check | propagate=r1_plan::qualify::bundle::candidate::tests::every_candidate_receipt_is_required_even_after_schedule_success |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:54:31–54:32 | 1559..1560 | try_propagation | profiles | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:55:73–55:74 | 1634..1635 | try_propagation | profiles | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:59:38–59:39 | 1810..1811 | try_propagation | profiles | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:69:40–69:41 | 2108..2109 | try_propagation | status | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:70:44–70:45 | 2154..2155 | try_propagation | status | propagate=r1_plan::qualify::comparison::tests::incomplete_or_inconsistent_inputs_fail_before_comparison |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:86:41–86:42 | 2714..2715 | try_propagation | status | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:94:67–94:68 | 3040..3041 | try_propagation | status | propagate=r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:95:66–95:67 | 3108..3109 | try_propagation | status | propagate=r1_plan::qualify::comparison::tests::incomplete_or_inconsistent_inputs_fail_before_comparison |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:59:36–59:37 | 1661..1662 | try_propagation | artifact | propagate=r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:60:77–60:78 | 1740..1741 | try_propagation | artifact | propagate=r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:65:55–65:56 | 1924..1925 | try_propagation | worker | propagate=r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:66:65–66:66 | 1991..1992 | try_propagation | worker | propagate=r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:71:41–71:42 | 2174..2175 | try_propagation | worker | propagate=r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:146:70–146:71 | 4765..4766 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:152:70–152:71 | 5114..5115 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:154:60–154:61 | 5198..5199 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:155:73–155:74 | 5273..5274 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:167:34–167:35 | 5808..5809 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:170:37–170:38 | 5921..5922 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:181:67–181:68 | 6374..6375 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:182:66–182:67 | 6443..6444 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:192:72–192:73 | 6973..6974 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:205:72–205:73 | 7543..7544 | try_propagation | check | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:52:47–52:48 | 2496..2497 | try_propagation | apply | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:82:44–82:45 | 3445..3446 | try_propagation | carried_execution | propagate=r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:311:70–311:71 | 10610..10611 | try_propagation | host_schedule | propagate=r1_plan::qualify::dispatch::unix::stage::tests::selection_requires_successful_jobs_and_exact_host_schedule |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:314:27–314:28 | 10681..10682 | try_propagation | host_schedule | propagate=r1_plan::qualify::dispatch::unix::stage::tests::selection_requires_successful_jobs_and_exact_host_schedule |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:82:46–82:47 | 2457..2458 | try_propagation | inputs | propagate=r1_plan::qualify::dispatch::unix::tests::input_index_rejects_unpinned_directories_duplicate_keys_and_changed_pins |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:83:36–83:37 | 2502..2503 | try_propagation | inputs | propagate=r1_plan::qualify::dispatch::unix::tests::input_index_rejects_unpinned_directories_duplicate_keys_and_changed_pins |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:261:49–261:50 | 8872..8873 | try_propagation | pin_downloads | propagate=r1_plan::qualify::dispatch::unix::tests::capture_requires_all_and_only_downloads_and_never_replaces_pins |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:263:54–263:55 | 8992..8993 | try_propagation | pin_downloads | propagate=r1_plan::qualify::dispatch::unix::tests::capture_requires_all_and_only_downloads_and_never_replaces_pins |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:73:27–73:28 | 2377..2378 | try_propagation | reserve | propagate=r1_plan::qualify::dispatch::unix::stage::tests::output_is_exclusive_and_cannot_recurse_into_downloads |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:84:45–84:46 | 2684..2685 | try_propagation | select | propagate=r1_plan::qualify::dispatch::unix::stage::tests::selection_requires_successful_jobs_and_exact_host_schedule |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:92:67–92:68 | 3100..3101 | try_propagation | select | propagate=r1_plan::qualify::dispatch::unix::stage::tests::selection_requires_successful_jobs_and_exact_host_schedule |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:24:25–24:26 | 782..783 | try_propagation | copy_pinned | propagate=r1_plan::qualify::dispatch::unix::stage::tests::changed_dispatch_inputs_are_never_re_pinned |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:54:70–54:71 | 1472..1473 | try_propagation | jobs | propagate=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:56:62–56:63 | 1571..1572 | try_propagation | jobs | propagate=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:60:55–60:56 | 1690..1691 | try_propagation | jobs | propagate=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:61:65–61:66 | 1757..1758 | try_propagation | jobs | propagate=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:79:28–79:29 | 2278..2279 | try_propagation | attempts | propagate=r1_plan::qualify::worker::tests::incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker/hosts.rs:41:63–41:64 | 1279..1280 | try_propagation | compiler | propagate=r1_plan::qualify::worker::hosts::tests::compiler_must_match_the_scheduled_platform_and_version |
| E | xtask::xtask | xtask/src/replica_progress.rs:541:35–541:36 | 16973..16974 | try_propagation | file_signature | propagate=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:571:38–571:39 | 18089..18090 | try_propagation | file_signature | propagate=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:861:58–861:59 | 28200..28201 | try_propagation | observe_with_prior | propagate=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress.rs:884:37–884:38 | 28978..28979 | try_propagation | observe_with_prior | propagate=replica_progress::tests::invalid_identity_and_oversized_revision_reject_before_poll |
| E | xtask::xtask | xtask/src/replica_progress.rs:206:37–206:38 | 5705..5706 | try_propagation | new | propagate=replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:83:88–83:89 | 2980..2981 | try_propagation | run | propagate=replica_progress::tests::sampled_poll_rejects_regression_after_an_unavailable_sample_and_continues |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:87:52–87:53 | 3187..3188 | try_propagation | run | propagate=replica_progress::tests::sampled_poll_rejects_regression_after_an_unavailable_sample_and_continues |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:88:32–88:33 | 3221..3222 | try_propagation | run | propagate=replica_progress::tests::sampled_poll_rejects_regression_after_an_unavailable_sample_and_continues |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:89:23–89:24 | 3246..3247 | try_propagation | run | propagate=replica_progress::tests::sampled_poll_rejects_regression_after_an_unavailable_sample_and_continues |
| E | xtask::xtask | xtask/src/resource_campaign.rs:929:50–929:51 | 34910..34911 | try_propagation | check_proof | propagate=resource_campaign::tests::copied_proof_requires_the_report_and_original_sample_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:930:10–930:11 | 34922..34923 | try_propagation | check_proof | propagate=resource_campaign::tests::copied_proof_requires_the_report_and_original_sample_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:1043:68–1043:69 | 38957..38958 | try_propagation | check_compound_runs | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:124:53–124:54 | 4055..4056 | try_propagation | write_json | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:1089:74–1089:75 | 40943..40944 | try_propagation | check_compound_runs | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:126:29–126:30 | 4109..4110 | try_propagation | write_json | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:1103:69–1103:70 | 41458..41459 | try_propagation | check_compound_runs | propagate=resource_campaign::tests::namespace_copyback_requires_the_report_and_exact_compacted_control |
| E | xtask::xtask | xtask/src/resource_campaign.rs:131:25–131:26 | 4226..4227 | try_propagation | rows | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:133:33–133:34 | 4286..4287 | try_propagation | rows | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_campaign.rs:141:46–141:47 | 4640..4641 | try_propagation | process_evidence | propagate=resource_campaign::tests::compound_copyback_checks_each_child_and_replays_consistent_but_wrong_rows |
| E | xtask::xtask | xtask/src/resource_probe.rs:301:57–301:58 | 10143..10144 | try_propagation | validate_reference | propagate=resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile |
| E | xtask::xtask | xtask/src/resource_probe.rs:304:10–304:11 | 10198..10199 | try_propagation | validate_reference | propagate=resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile |
| E | xtask::xtask | xtask/src/resource_probe.rs:309:72–309:73 | 10360..10361 | try_propagation | compare_runs | propagate=resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile |
| E | xtask::xtask | xtask/src/resource_probe.rs:310:75–310:76 | 10437..10438 | try_propagation | compare_runs | propagate=resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile |
| E | xtask::xtask | xtask/src/resource_probe.rs:92:6–92:7 | 3253..3254 | try_propagation | growth_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:100:10–100:11 | 3524..3525 | try_propagation | growth_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:126:79–126:80 | 4444..4445 | try_propagation | cache_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:132:10–132:11 | 4626..4627 | try_propagation | cache_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:139:10–139:11 | 4813..4814 | try_propagation | cache_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:150:10–150:11 | 5201..5202 | try_propagation | cache_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:170:55–170:56 | 5812..5813 | try_propagation | cache_text | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:225:51–225:52 | 7757..7758 | try_propagation | measurements | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:235:56–235:57 | 8155..8156 | try_propagation | measurements | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/resource_probe.rs:259:6–259:7 | 8934..8935 | try_propagation | growth | propagate=resource_probe::tests::growth_requires_unique_patch_and_monotonic_released_domains |
| E | xtask::xtask | xtask/src/resource_probe.rs:270:71–270:72 | 9243..9244 | try_propagation | cache | propagate=resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters |
| E | xtask::xtask | xtask/src/rust_source.rs:37:41–37:42 | 1177..1178 | try_propagation | copy_sources | propagate=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/rust_source.rs:64:84–64:85 | 2280..2281 | try_propagation | copy_sources | propagate=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/rust_source.rs:73:53–73:54 | 2660..2661 | try_propagation | copy_sources | propagate=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/rust_source.rs:74:34–74:35 | 2696..2697 | try_propagation | copy_sources | propagate=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/rust_source.rs:75:63–75:64 | 2761..2762 | try_propagation | copy_sources | propagate=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/rust_source.rs:80:49–80:50 | 2922..2923 | try_propagation | validate_metadata | propagate=rust_source::tests::metadata_rejects_escapes_publishable_packages_and_git |
| E | xtask::xtask | xtask/src/rust_source.rs:84:45–84:46 | 3057..3058 | try_propagation | validate_metadata | propagate=rust_source::tests::metadata_rejects_escapes_publishable_packages_and_git |
| E | xtask::xtask | xtask/src/rust_source.rs:86:65–86:66 | 3129..3130 | try_propagation | validate_metadata | propagate=rust_source::tests::metadata_rejects_escapes_publishable_packages_and_git |
| E | xtask::xtask | xtask/src/rust_source.rs:87:50–87:51 | 3182..3183 | try_propagation | validate_metadata | propagate=rust_source::tests::metadata_rejects_escapes_publishable_packages_and_git |
| E | xtask::xtask | xtask/src/rust_source.rs:141:32–141:33 | 4921..4922 | try_propagation | references_original | propagate=rust_source::tests::dependency_path_tokens_exclude_registry_and_delivered_siblings |
| E | xtask::xtask | xtask/src/rust_source.rs:148:49–148:50 | 5185..5186 | try_propagation | references_original | propagate=rust_source::tests::dependency_path_tokens_exclude_registry_and_delivered_siblings |
| E | xtask::xtask | xtask/src/serialization_scale.rs:385:52–385:53 | 13545..13546 | try_propagation | cleanup_commands | propagate=serialization_scale::tests::cleanup_targets_only_matching_owned_resources |
| E | xtask::xtask | xtask/src/serialization_scale.rs:180:46–180:47 | 5131..5132 | try_propagation | instrument | propagate=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites |
| E | xtask::xtask | xtask/src/serialization_scale.rs:181:46–181:47 | 5179..5180 | try_propagation | instrument | propagate=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites |
| E | xtask::xtask | xtask/src/serialization_scale.rs:206:27–206:28 | 6837..6838 | try_propagation | instrument | propagate=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites |
| E | xtask::xtask | xtask/src/serialization_scale.rs:207:27–207:28 | 6866..6867 | try_propagation | instrument | propagate=serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites |
| E | xtask::xtask | xtask/src/snapshot_proof.rs:27:43–27:44 | 1041..1042 | try_propagation | receipt | propagate=follower_backup::tests::receipt_parser_separates_local_capture_and_durable_acknowledgment |
| E | xtask::xtask | xtask/src/snapshot_proof.rs:30:43–30:44 | 1150..1151 | try_propagation | receipt | propagate=follower_backup::tests::receipt_parser_separates_local_capture_and_durable_acknowledgment |
| E | xtask::xtask | xtask/src/snapshot_proof.rs:23:65–23:66 | 864..865 | try_propagation | receipt | propagate=follower_backup::tests::receipt_parser_separates_local_capture_and_durable_acknowledgment |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:84:73–84:74 | 2462..2463 | try_propagation | from_build | propagate=snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:88:57–88:58 | 2620..2621 | try_propagation | from_build | propagate=snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:91:53–91:54 | 2753..2754 | try_propagation | from_build | propagate=snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:93:52–93:53 | 2820..2821 | try_propagation | from_build | propagate=snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:94:77–94:78 | 2900..2901 | try_propagation | from_build | propagate=snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts |
| E | xtask::xtask | xtask/src/soak.rs:320:40–320:41 | 10682..10683 | try_propagation | verify_invocation | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:323:60–323:61 | 10806..10807 | try_propagation | verify_invocation | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:326:81–326:82 | 11025..11026 | try_propagation | verify_invocation | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:327:60–327:61 | 11088..11089 | try_propagation | verify_invocation | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:356:26–356:27 | 12089..12090 | try_propagation | verify_evidence | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:361:52–361:53 | 12281..12282 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:366:40–366:41 | 12461..12462 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:374:42–374:43 | 12715..12716 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:381:48–381:49 | 12964..12965 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:382:50–382:51 | 13016..13017 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:383:34–383:35 | 13052..13053 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:384:49–384:50 | 13103..13104 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:385:81–385:82 | 13186..13187 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:386:89–386:90 | 13277..13278 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:405:57–405:58 | 14179..14180 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:426:45–426:46 | 14959..14960 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:447:61–447:62 | 15756..15757 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:449:28–449:29 | 15802..15803 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:450:6–450:7 | 15810..15811 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:451:67–451:68 | 15879..15880 | try_propagation | replay | propagate=soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary |
| E | xtask::xtask | xtask/src/soak.rs:222:13–222:14 | 7906..7907 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:223:34–223:35 | 7942..7943 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:224:62–224:63 | 8006..8007 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:228:13–228:14 | 8234..8235 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:249:51–249:52 | 8863..8864 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:251:30–251:31 | 8917..8918 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:252:6–252:7 | 8925..8926 | try_propagation | observe | propagate=soak::tests::real_children_need_complete_rounds_and_successful_exit |
| E | xtask::xtask | xtask/src/soak.rs:265:46–265:47 | 9268..9269 | try_propagation | verify_duration | propagate=soak::tests::both_stop_conditions_require_elapsed_time_inside_the_process_clock |
| E | xtask::xtask | xtask/src/soak.rs:270:31–270:32 | 9434..9435 | try_propagation | verify_duration | propagate=soak::tests::both_stop_conditions_require_elapsed_time_inside_the_process_clock |
| E | xtask::xtask | xtask/src/source_inventory.rs:29:47–29:48 | 1040..1041 | try_propagation | snapshot | propagate=benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation |
| E | xtask::xtask | xtask/src/source_inventory.rs:51:54–51:55 | 1579..1580 | try_propagation | snapshot | propagate=artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance |
| E | xtask::xtask | xtask/src/source_inventory.rs:64:41–64:42 | 1821..1822 | try_propagation | walk | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/source_inventory.rs:65:25–65:26 | 1849..1850 | try_propagation | walk | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/source_inventory.rs:75:47–75:48 | 2164..2165 | try_propagation | walk | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/source_inventory.rs:78:40–78:41 | 2320..2321 | try_propagation | walk | propagate=assurance::tests::source_changes_are_visible_and_corpora_excluded |
| E | xtask::xtask | xtask/src/source_inventory.rs:94:50–94:51 | 2953..2954 | try_propagation | walk | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/source_inventory.rs:96:27–96:28 | 3022..3023 | try_propagation | walk | propagate=assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker |
| E | xtask::xtask | xtask/src/source_inventory.rs:104:57–104:58 | 3224..3225 | try_propagation | seeds | propagate=fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:85:57–85:58 | 2384..2385 | try_propagation | admit | propagate=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:93:45–93:46 | 2618..2619 | try_propagation | verify_packed_images | propagate=sqlite_baseline::tests::packed_format_is_required_after_each_maintenance_operation |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:93:70–93:71 | 2643..2644 | try_propagation | verify_packed_images | propagate=sqlite_baseline::tests::packed_format_is_required_after_each_maintenance_operation |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:164:50–164:51 | 5156..5157 | try_propagation | arrival_timings | propagate=sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:173:40–173:41 | 5450..5451 | try_propagation | arrival_timings | propagate=sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:177:93–177:94 | 5659..5660 | try_propagation | arrival_timings | propagate=sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:187:51–187:52 | 6117..6118 | try_propagation | arrival_timings | propagate=sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:191:47–191:48 | 6306..6307 | try_propagation | arrival_timings | propagate=sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:225:57–225:58 | 7482..7483 | try_propagation | summarize | propagate=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:227:86–227:87 | 7587..7588 | try_propagation | summarize | propagate=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:230:55–230:56 | 7677..7678 | try_propagation | summarize | propagate=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/study_soak.rs:59:50–59:51 | 1739..1740 | try_propagation | parse | propagate=study_soak::tests::exact_covering_replies_are_required_across_stable_revisions |
| E | xtask::xtask | xtask/src/study_soak.rs:63:52–63:53 | 1892..1893 | try_propagation | parse | propagate=study_soak::tests::exact_covering_replies_are_required_across_stable_revisions |
| E | xtask::xtask | xtask/src/study_soak.rs:64:53–64:54 | 1947..1948 | try_propagation | parse | propagate=study_soak::tests::exact_covering_replies_are_required_across_stable_revisions |
| E | xtask::xtask | xtask/src/study_soak.rs:65:54–65:55 | 2003..2004 | try_propagation | parse | propagate=study_soak::tests::exact_covering_replies_are_required_across_stable_revisions |
| E | xtask::xtask | xtask/src/study_upgrade.rs:378:43–378:44 | 13734..13735 | try_propagation | verify_copy | propagate=study_upgrade::tests::copied_study_evidence_rejects_mutated_artifact_source_or_fixture |
| E | xtask::xtask | xtask/src/study_upgrade.rs:390:10–390:11 | 14176..14177 | try_propagation | verify_copy | propagate=study_upgrade::tests::copied_study_evidence_rejects_mutated_artifact_source_or_fixture |
| E | xtask::xtask | xtask/src/study_upgrade.rs:390:12–390:13 | 14178..14179 | try_propagation | verify_copy | propagate=study_upgrade::tests::copied_study_evidence_rejects_mutated_artifact_source_or_fixture |
| E | xtask::xtask | xtask/src/support.rs:399:72–399:73 | 13271..13272 | try_propagation | qualification_inventory::walk | propagate=artifact_trace::tests::evidence_prunes_nested_build_caches_before_visiting_them |
| E | xtask::xtask | xtask/src/support.rs:418:56–418:57 | 13964..13965 | try_propagation | qualification_inventory | propagate=artifact_trace::tests::evidence_prunes_nested_build_caches_before_visiting_them |
| E | xtask::xtask | xtask/src/toolchain.rs:337:58–337:59 | 10857..10858 | try_propagation | consumers | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:389:36–389:37 | 13010..13011 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:391:77–391:78 | 13130..13131 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:416:14–416:15 | 14112..14113 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:416:16–416:17 | 14114..14115 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:460:92–460:93 | 15709..15710 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:460:94–460:95 | 15711..15712 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:462:65–462:66 | 15817..15818 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:465:76–465:77 | 15985..15986 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:465:79–465:80 | 15988..15989 | try_propagation | plan | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:59:30–59:31 | 1880..1881 | try_propagation | configuration | propagate=toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules |
| E | xtask::xtask | xtask/src/toolchain.rs:71:41–71:42 | 2260..2261 | try_propagation | configuration | propagate=toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules |
| E | xtask::xtask | xtask/src/toolchain.rs:84:43–84:44 | 2723..2724 | try_propagation | configuration | propagate=toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules |
| E | xtask::xtask | xtask/src/toolchain.rs:85:27–85:28 | 2783..2784 | try_propagation | configuration | propagate=toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules |
| E | xtask::xtask | xtask/src/toolchain.rs:97:47–97:48 | 3277..3278 | try_propagation | cargo_home | propagate=toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules |
| E | xtask::xtask | xtask/src/toolchain.rs:100:31–100:32 | 3387..3388 | try_propagation | cargo_home | propagate=toolchain::tests::configuration_hashes_override_and_config_without_credentials |
| E | xtask::xtask | xtask/src/toolchain.rs:189:6–189:7 | 6301..6302 | try_propagation | windows_tool | propagate=toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required |
| E | xtask::xtask | xtask/src/toolchain.rs:200:42–200:43 | 6649..6650 | try_propagation | windows_identity | propagate=toolchain::tests::compiler_environment_is_utf16_case_insensitive_and_redacted |
| E | xtask::xtask | xtask/src/trace_model.rs:32:17–32:18 | 1145..1146 | try_propagation | fixed | propagate=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/trace_model.rs:54:24–54:25 | 1799..1800 | try_propagation | encode | propagate=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/trace_model.rs:93:21–93:22 | 3037..3038 | try_propagation | decode | propagate=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/trace_model.rs:97:24–97:25 | 3130..3131 | try_propagation | expected | propagate=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:129:83–129:84 | 4537..4538 | try_propagation | expected | propagate=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:206:90–206:91 | 7960..7961 | try_propagation | expected | propagate=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | xtask::xtask | xtask/src/trace_model.rs:24:88–24:89 | 875..876 | try_propagation | fixed | propagate=trace_model::tests::binary_bounds_and_round_trip |
| E | xtask::xtask | xtask/src/windows_trace.rs:53:45–53:46 | 1654..1655 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:67:67–67:68 | 2092..2093 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:78:39–78:40 | 2454..2455 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:91:79–91:80 | 2916..2917 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:92:39–92:40 | 2958..2959 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:99:43–99:44 | 3242..3243 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:102:50–102:51 | 3374..3375 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:105:28–105:29 | 3475..3476 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:121:40–121:41 | 3988..3989 | try_propagation | verified | propagate=windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject |
| E | xtask::xtask | xtask/src/windows_trace.rs:178:67–178:68 | 5933..5934 | try_propagation | attestation | propagate=windows_trace::tests::actual_loaded_path_hash_identity_features_pid_and_types_are_required |
| E | xtask::xtask | xtask/src/windows_trace.rs:204:31–204:32 | 6721..6722 | try_propagation | case | propagate=windows_trace::tests::qualified_oracle_bytes_and_hand_computed_cases_are_preserved |
| E | xtask::xtask | xtask/src/windows_trace.rs:205:39–205:40 | 6762..6763 | try_propagation | case | propagate=windows_trace::tests::qualified_oracle_bytes_and_hand_computed_cases_are_preserved |
| E | xtask::xtask | xtask/src/windows_trace.rs:205:51–205:52 | 6774..6775 | try_propagation | case | propagate=windows_trace::tests::qualified_oracle_bytes_and_hand_computed_cases_are_preserved |
| E | xtask::xtask | xtask/src/windows_trace.rs:241:14–241:15 | 7551..7552 | try_propagation | cases | propagate=windows_trace::tests::qualified_oracle_bytes_and_hand_computed_cases_are_preserved |
