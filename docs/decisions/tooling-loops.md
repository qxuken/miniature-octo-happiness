# Tier A bounded iteration and omitted second item

Each E row binds a target, original source span, zero-based invocation
ordinal and exact unit test. Both macOS profiles must naturally exhaust
that loop after at least two items in the selected test. An unmodified
baseline must pass. Replay selects the first such invocation by ordinal.

In three fresh processes the original iterator is limited to zero, one
and two items. A probe records pulls, body entries and the first delivered
position. It must see exhaustion and fall through the loop. An early
return or break earns no credit. Two more runs pull two items and suppress
delivery of the first or second item. Each must fail the probe assertion
with the expected counts and position. For these five bounded runs only,
the fixture unwinds on completion and checks the private observation at
the test boundary.

A final run omits the second item from the original iterator, leaves the
remaining input intact and executes the original fixture without an
early unwind. **The named test must detect the omission with its own
assertion.** An unwrap, unrelated failure, timeout, missing activation
or survived omission cannot qualify on its own.

For `prefix-N` all seven trials apply to the selected invocation N.
For `next-N` the first omission activated and survived cleanly at N.
An eighth process omits the second item at N+1 in the same test. This
must trigger the fixture assertion. N+1 cannot supply the exhaustion
evidence for N. Both profiles must reproduce every trial and binding.

These rows cover bounded loop behavior and sensitivity to a lost later
item. They do not establish natural empty or singleton inputs, the identity
of every value, rejection of malformed items, all cleanup effects, or
compiler MC/DC. Keep the natural event report separate.

## Source pins

| Source | SHA-256 |
| --- | --- |
| `fuzz/src/crash.rs` | `566728dab74379be3583338901a6af39cd90b566fbef7645ddb900f6316bdd51` |
| `fuzz/src/image.rs` | `63de519f564af89680e12d47201bc4696b1002f7ef8a5147f5a97146890f3884` |
| `fuzz/src/lib.rs` | `a94667d125c5f8371dd12932b9a0891514ae94be77d10086fbbb34c70632554e` |
| `fuzz/src/operations.rs` | `699520bfb6c1d8e9d34548176618b8aeefef3d5957e7eac187a793876265cc71` |
| `fuzz/src/registers.rs` | `88f2ce21409b69c670287872731b89a52cbc6eb1141eeae0498f14c839571fc7` |
| `fuzz/src/schedule.rs` | `6a1bed4fe291ce9ad20bcaf61352a5897d657e0cbae7b85dd6a47e63960f62d2` |
| `tools/decision-inventory/src/relocate.rs` | `a85fce9b4f217ae160b8431489cc6dd72edce9d0b6ad9327e1b373828709779c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/benchmark.rs` | `3653c9156ce1af8f1b27d0e362419dd69706fac80f6dba29459455f105faddcf` |
| `xtask/src/compatibility.rs` | `036b3da70dc40dcbce45d4d0fe61894591c0674c180824fef40c7e89abfc37f4` |
| `xtask/src/coordinator_recovery.rs` | `44348037701dc920aef2c1347811959dd59825118fdc84e85110b18d616d750d` |
| `xtask/src/coverage.rs` | `3d07d03d270d14d16c4c9d960635c958dddb4e96a7ea17438da69a21e71fa5b6` |
| `xtask/src/coverage_verify.rs` | `fc387e1831c3817da904fcb651ee65cb353bd42b0f73a11c8401d1c86587c5a1` |
| `xtask/src/coverage_verify/tooling.rs` | `c58981ed21beb92033a2ebf1e46a21af218d8b66f52dca10de657f891752bfc5` |
| `xtask/src/delivery_matrix.rs` | `4f9dd091d8c13b533556b4a01b0fbe263f92cd37f64e904baabe54171751d0cf` |
| `xtask/src/instrumentation.rs` | `3854dbf5a03081fa56d57c1ca385054b5d6c2a4468e7cb26b87bd0d885d1632d` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/probe.rs` | `5793e44937c675d43785de54db30ae555a4148038e8affc47377e2866e0c542b` |
| `xtask/src/r1_plan.rs` | `dc0e440a1089e4648441f38fa6888090b1e25f07358c737f9e572d5a67fd661b` |
| `xtask/src/r1_plan/qualify/dispatch/unix.rs` | `52fb4930781ba67ea34c2e9aca307607391f52b30d8cc2ab9264513eb4ba04d2` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/r1_plan/qualify/worker.rs` | `b8b71f4cd12c9b9090140ce927196fc8fcd116e86d759c6bd6cd89e608f9d122` |
| `xtask/src/rust_source.rs` | `5b2e70c6ca96494204ea94d1adf8be2205135815724c321aa9739a2100434e17` |
| `xtask/src/sqlite_baseline.rs` | `ae7333775bfd88b326acd7a2dcf713ba3f756efb11d8cbced8c57a3413a2dc5f` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |
| `crates/weekend-db-macros/src/record.rs` | `328a45d7cfe315b3f1ff23e0627a8216ade91dcd265f62fae95a0c1b918e5ee8` |
| `tools/sqlite-baseline/src/sqlite.rs` | `895ce1949577b7f732eefae4ee771ac916cd32f353520710dee4dfbee629d236` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/r1_plan/qualify/bundle.rs` | `84293b3abe6373f0423264440d848c38a7059c0bab09166ef956bc5e58ae4249` |
| `xtask/src/snapshot_proof.rs` | `3a6f37f065f74bab278f2f6136cad970b979512f8daac485dabf77bc09811d0c` |
| `xtask/src/toolchain.rs` | `a0e44e9f90a3d893fa9402a64e4c860e44f0e3029020ce9f8395978fa92fa7b5` |
| `xtask/src/msrv.rs` | `d876ce05f0186880ecaccad0127023f48c865fccdd936665f47f4995be3e7910` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |
| `xtask/src/resource_campaign.rs` | `e4d14e6d1c316de2b553231802838ac9be62635ee70053e815b27af8adf2bf54` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/monthly_workload.rs` | `71ac19554b3062ff652d998987b1581f0ff47b948d26ae267b85b96f5c7e43a2` |
| `xtask/src/quota_enospc.rs` | `43bd939ce215ae97035dfed92fb610e0e2dd7c88ef18caa7255bdcc9bd4ccd34` |
| `xtask/src/snapshot_upgrade_linux.rs` | `daf6113e3e0039b56478371ec341d472f582c7fa5efb675cc59d46dc6c1ae853` |
| `xtask/src/supervise.rs` | `38dfdc2d4277992317fb1f675abc0ad57bb18059fa7ba6a8e7b26a4215bdf175` |
| `xtask/src/windows_trace.rs` | `4f34977a84b584686fd4182f4bac0e59a1aadcd9fba7419d991cf9214e7770d2` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:38:5–38:8 | 1130..1133 | for_iteration | stage | prefix-0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:289:5–289:8 | 9723..9726 | for_iteration | commit_crash | prefix-0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:63:5–63:8 | 1906..1909 | for_iteration | crc | prefix-0=image::fixture_crc_matches_the_ecma_vector |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:65:9–65:12 | 1973..1976 | for_iteration | crc | prefix-0=image::fixture_crc_matches_the_ecma_vector |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/lib.rs:35:9–35:12 | 1053..1056 | for_iteration | fixture_image | prefix-0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:36:5–36:8 | 1161..1164 | for_iteration | logical_crc | prefix-0=operations::tests::replay_operations |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:87:9–87:12 | 2595..2598 | for_iteration | resolve | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:100:9–100:12 | 3038..3041 | for_iteration | union | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:108:9–108:12 | 3378..3381 | for_iteration | wire | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:110:13–110:16 | 3465..3468 | for_iteration | wire | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:155:5–155:8 | 4341..4344 | for_iteration | txn_schedule | prefix-0=schedule::checked_in_schedules_replay |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:10:5–10:8 | 416..419 | for_iteration | group | prefix-15=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:800:9–800:12 | 33485..33488 | for_iteration | markdown | prefix-0=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | xtask::xtask | xtask/src/artifact_trace.rs:59:5–59:8 | 1904..1907 | for_iteration | clean_env | prefix-0=artifact_trace::tests_artifacts::trace_environment_retains_only_expected_toolchain_inputs |
| E | xtask::xtask | xtask/src/benchmark.rs:161:5–161:8 | 5576..5579 | for_iteration | summarize | prefix-0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/benchmark.rs:163:9–163:12 | 5662..5665 | for_iteration | summarize | prefix-0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/compatibility.rs:316:9–316:12 | 10453..10456 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:357:5–357:8 | 11876..11879 | for_iteration | snapshot_cases | prefix-0=compatibility::tests_workloads::both_snapshot_directions_must_bind_the_receipts_to_the_export |
| E | xtask::xtask | xtask/src/compatibility.rs:429:5–429:8 | 14387..14390 | for_iteration | typed_cases | prefix-0=compatibility::tests_workloads::staged_migration_requires_preserved_bytes_then_new_writes |
| E | xtask::xtask | xtask/src/compatibility.rs:287:5–287:8 | 9271..9274 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:300:9–300:12 | 9822..9825 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:126:5–126:8 | 4268..4271 | for_iteration | validate | prefix-0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coverage.rs:37:9–37:12 | 1383..1386 | for_iteration | append_exclusion | prefix-0=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage_verify.rs:72:5–72:8 | 2120..2123 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:73:9–73:12 | 2185..2188 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:77:5–77:8 | 2310..2313 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:84:9–84:12 | 2729..2732 | for_iteration | stages | prefix-1=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:29:5–29:8 | 1122..1125 | for_iteration | summarize | prefix-0=coverage_verify::tooling::tests::tooling_filters_dependencies_and_records_unmapped_files |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:61:5–61:8 | 2390..2393 | for_iteration | aggregate | prefix-0=coverage_verify::tooling::tests::tooling_filters_dependencies_and_records_unmapped_files |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:487:5–487:8 | 16928..16931 | for_iteration | verify_isolated | prefix-0=delivery_matrix::tests_artifacts::unix_lane_requires_every_relocation_and_isolated_package |
| E | xtask::xtask | xtask/src/instrumentation.rs:23:5–23:8 | 627..630 | for_iteration | environment | prefix-0=instrumentation::tests::hostile_inherited_flags_and_suppressions_are_replaced |
| E | xtask::xtask | xtask/src/mutations.rs:431:9–431:12 | 14381..14384 | for_iteration | finish_output | prefix-0=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:156:9–156:12 | 5146..5149 | for_iteration | acquire | prefix-0=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/notices.rs:121:5–121:8 | 4152..4155 | for_iteration | candidates | prefix-0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/package.rs:82:5–82:8 | 2572..2575 | for_iteration | source_hashes | prefix-0=package::tests_artifacts::package_source_pins_include_untracked_inputs_and_skip_output |
| E | xtask::xtask | xtask/src/probe.rs:35:5–35:8 | 1047..1050 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:36:9–36:12 | 1090..1093 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:54:9–54:12 | 1604..1607 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/r1_plan.rs:243:5–243:8 | 7393..7396 | for_iteration | render | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan.rs:260:13–260:16 | 8197..8200 | for_iteration | render | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:145:5–145:8 | 4132..4135 | for_iteration | collect | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:126:5–126:8 | 4147..4150 | for_iteration | stage | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:179:5–179:8 | 5979..5982 | for_iteration | stage | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:56:5–56:8 | 1514..1517 | for_iteration | jobs | prefix-0=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:84:5–84:8 | 2412..2415 | for_iteration | attempts | prefix-0=r1_plan::qualify::worker::tests::incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected |
| E | xtask::xtask | xtask/src/rust_source.rs:40:5–40:8 | 1313..1316 | for_iteration | copy_sources | prefix-0=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:223:17–223:20 | 7360..7363 | for_iteration | summarize | prefix-0=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/trace_model.rs:158:25–158:28 | 5913..5916 | for_iteration | expected | prefix-1=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:67:5–67:8 | 2679..2682 | for_iteration | expand | next-0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:82:5–82:8 | 3063..3066 | for_iteration | expand | prefix-0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:37:9–37:12 | 1190..1193 | for_iteration | logical_crc | next-0=operations::tests::replay_operations |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:84:5–84:8 | 2206..2209 | for_iteration | sizes | next-0=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | xtask::xtask | xtask/src/artifact_trace.rs:628:5–628:8 | 22609..22612 | for_iteration | verify_frozen | next-0=artifact_trace::tests_artifacts::frozen_consumers_require_all_three_unchanged_inputs |
| E | xtask::xtask | xtask/src/clean.rs:49:5–49:8 | 1486..1489 | for_iteration | plan | next-0=clean::tests::cleanup_keeps_proofs_and_runner_until_explicitly_requested |
| E | xtask::xtask | xtask/src/clean.rs:29:9–29:12 | 892..895 | for_iteration | plan | next-0=clean::tests::all_paths_are_validated_before_removing_any |
| E | xtask::xtask | xtask/src/coverage.rs:290:5–290:8 | 9763..9766 | for_iteration | calibrate | prefix-0=coverage::tests_artifacts::independent_effects_are_calibrated_before_workspace_reporting |
| E | xtask::xtask | xtask/src/coverage_verify.rs:126:5–126:8 | 3809..3812 | for_iteration | commands_with_exit | prefix-0=coverage_verify::macros::tests_artifacts::replay_rejects_changed_merged_profile_after_exact_diagnostic |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:84:9–84:12 | 3362..3365 | for_iteration | aggregate | next-0=coverage_verify::tests_artifacts::child_and_tooling_reports_keep_separate_mappings |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:396:5–396:8 | 13382..13385 | for_iteration | verify_windows_trace | next-0=delivery_matrix::tests::delivery_windows_trace_requires_each_outcome_and_the_delivered_dll |
| E | xtask::xtask | xtask/src/notices.rs:116:5–116:8 | 3982..3985 | for_iteration | candidates | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/notices.rs:203:5–203:8 | 7335..7338 | for_iteration | collect | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/notices.rs:231:9–231:12 | 8704..8707 | for_iteration | collect | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/r1_plan.rs:107:5–107:8 | 3105..3108 | for_iteration | affected | next-0=r1_plan::tests::ledger_bound_cases_survive_full_and_affected_planning |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:119:5–119:8 | 3764..3767 | for_iteration | replay | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/rust_source.rs:250:13–250:16 | 8694..8697 | for_iteration | qualify | prefix-0=rust_source::tests_planning::compile_only_the_delivered_private_consumer_offline |
| E | xtask::xtask | xtask/src/snapshot_proof.rs:76:5–76:8 | 2627..2630 | for_iteration | scrub_keys | prefix-1=snapshot_proof::tests_workloads::snapshot_artifacts_exclude_discarded_keys_and_combined_errors_are_preserved |
| E | xtask::xtask | xtask/src/toolchain.rs:326:5–326:8 | 10423..10426 | for_iteration | consumers | prefix-1=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:393:5–393:8 | 13180..13183 | for_iteration | plan | prefix-0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:464:9–464:12 | 15870..15873 | for_iteration | plan | prefix-0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:11:5–11:8 | 404..407 | for_iteration | expand | prefix-0=derive::record::tests_local::both_struct_attributes_supply_required_options |
| E | xtask::xtask | xtask/src/artifact_trace.rs:298:5–298:8 | 10139..10142 | for_iteration | local | prefix-0=artifact_trace::tests_artifacts::offline_relocation_binds_overlaid_sources_all_consumers_and_library |
| E | xtask::xtask | xtask/src/msrv.rs:357:5–357:8 | 12147..12150 | for_iteration | run_isolated | prefix-0=msrv::tests_artifacts::offline_minimum_delivery_checks_odin_and_every_isolated_library |
| E | xtask::xtask | xtask/src/msrv.rs:105:9–105:12 | 3418..3421 | for_iteration | run_checks | prefix-0=msrv::tests_artifacts::offline_checks_split_the_locked_compile_and_execution_deadlines |
| E | xtask::xtask | xtask/src/r1_plan.rs:157:5–157:8 | 4941..4944 | for_iteration | campaign_cases | prefix-0=r1_plan::tests_local::all_three_hosts_keep_both_profiles_for_their_first_shard |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:232:5–232:8 | 8466..8469 | for_iteration | save | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:252:5–252:8 | 9025..9028 | for_iteration | verify_files | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:207:9–207:12 | 6456..6459 | for_iteration | job | prefix-0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/resource_campaign.rs:583:5–583:8 | 22478..22481 | for_iteration | archive | prefix-0=resource_campaign::tests_workloads::driver_overlay_tracks_each_current_input_while_pin_comes_from_the_archive |
| E | xtask::xtask | xtask/src/support.rs:331:9–331:12 | 10760..10763 | for_iteration | hash_tree::visit | prefix-1=support::tests_local::copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation |
| E | xtask::xtask | xtask/src/artifact_trace.rs:418:5–418:8 | 14655..14658 | for_iteration | docker_retire | prefix-0=artifact_trace::tests_artifacts::cleanup_needs_absence_even_when_both_removals_returned_success |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:773:5–773:8 | 26897..26900 | for_iteration | verify | prefix-0=delivery_matrix::tests_artifacts::each_controller_must_match_its_platform_and_original_tree |
| E | xtask::xtask | xtask/src/faults.rs:828:9–828:12 | 28079..28082 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::relocated_package_rejects_a_failed_build_before_running_a_consumer |
| E | xtask::xtask | xtask/src/faults.rs:864:9–864:12 | 29795..29798 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::relocated_package_rejects_a_failed_build_before_running_a_consumer |
| E | xtask::xtask | xtask/src/monthly_workload.rs:701:13–701:16 | 24803..24806 | for_iteration | run | prefix-0=monthly_workload::tests_local::incomplete_first_day_cannot_publish_a_month_for_either_driver |
| E | xtask::xtask | xtask/src/monthly_workload.rs:270:9–270:12 | 9017..9020 | for_iteration | run | prefix-0=monthly_workload::tests_local::incomplete_first_day_cannot_publish_a_month_for_either_driver |
| E | xtask::xtask | xtask/src/quota_enospc.rs:113:9–113:12 | 3440..3443 | for_iteration | run | prefix-0=quota_enospc::tests_workloads::offline_worker_copyback_requires_a_complete_receipt_and_unchanged_driver |
| E | xtask::xtask | xtask/src/r1_plan.rs:256:9–256:12 | 7937..7940 | for_iteration | render | prefix-0=r1_plan::tests_local::adjacent_shards_preserve_the_exact_stripe_and_both_profiles |
| E | xtask::xtask | xtask/src/resource_campaign.rs:680:9–680:12 | 26092..26095 | for_iteration | docker | prefix-0=resource_campaign::tests_local::a_failed_worker_receipt_cannot_qualify_even_after_successful_copyback_and_cleanup |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:297:13–297:16 | 10252..10255 | for_iteration | prepare | prefix-0=snapshot_upgrade::linux::tests_local::preparation_tracks_both_copied_executables_and_the_archived_lock |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:207:9–207:12 | 6796..6799 | for_iteration | prepare | prefix-0=snapshot_upgrade::linux::tests_local::preparation_tracks_both_copied_executables_and_the_archived_lock |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:332:9–332:12 | 11972..11975 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:219:5–219:8 | 7200..7203 | for_iteration | summarize | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:222:13–222:16 | 7322..7325 | for_iteration | summarize | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/supervise.rs:743:13–743:16 | 25755..25758 | for_iteration | descendants | prefix-0=supervise::unix::controls::discovery_walks_known_ancestors_and_never_reuses_a_reaped_root_pid |
| E | xtask::xtask | xtask/src/windows_trace.rs:91:5–91:8 | 2842..2845 | for_iteration | verified | prefix-0=windows_trace::tests_artifacts::only_declared_features_and_all_three_payloads_can_pass |
| E | xtask::xtask | xtask/src/windows_trace.rs:124:9–124:12 | 4066..4069 | for_iteration | verified | prefix-2=windows_trace::tests_artifacts::only_declared_features_and_all_three_payloads_can_pass |
| E | xtask::xtask | xtask/src/windows_trace.rs:154:5–154:8 | 5159..5162 | for_iteration | canonical_windows | prefix-0=windows_trace::tests_artifacts::loader_aliases_stay_within_the_selected_drive_or_unc_share |
