# Qualification campaigns and their validators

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
| T1 | `artifact_trace::tests::environment_preserves_selection_and_removes_overrides` |
| T2 | `artifact_trace::tests::cleanup_requires_matching_owned_uuid_pair` |
| T3 | `artifact_trace::tests::absence_cannot_hide_unbounded_or_unretired_cleanup_commands` |
| T4 | `artifact_trace::tests::vendor_configuration_preserves_aliases_and_rejects_source_collisions` |
| T5 | `benchmark::tests::delivery_requires_matching_benchmark_inputs_and_exact_sample_aggregation` |
| T6 | `benchmark::tests::malformed_incomplete_and_inconsistent_samples_reject` |
| T7 | `benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size` |
| T8 | `benchmark::tests::workload_requires_each_case_and_the_final_history_size_in_both_modes` |
| T9 | `r1_plan::qualify::bundle::candidate::tests::every_candidate_receipt_is_required_even_after_schedule_success` |
| T10 | `check::tests::baseline_python_command_plans_are_preserved` |
| T11 | `clean::tests::all_paths_are_validated_before_removing_any` |
| T12 | `clean::tests::cleanup_keeps_proofs_and_runner_until_explicitly_requested` |
| T13 | `clean::tests::linked_targets_never_delete_their_destination` |
| T14 | `compatibility::tests::locked_fixture_overlays_preserve_original_locks_and_identity_scopes` |
| T15 | `coordinator_recovery::tests::cargo_admission_requires_both_exact_owned_executables` |
| T16 | `coordinator_recovery::tests::recovery_requires_all_exact_schedules_and_actual_nonignored_completion` |
| T17 | `coordinator_recovery::tests::retained_executable_matches_and_build_path_is_unavailable` |
| T18 | `coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope` |
| T19 | `coverage::tests::branch_and_condition_do_not_claim_mcdc` |
| T20 | `coverage::tests::requested_metric_absent_or_zero_is_not_measurement` |
| T21 | `coverage::tests::partial_mcdc_rejects_missing_or_arbitrary_counts` |
| T22 | `coverage::tests::remapped_sysroot_and_wrong_target_are_outside_measured_scope` |
| T23 | `coverage::tests::independent_counts_and_complete_branches_are_distinct` |
| T24 | `coverage::tests::unsupported_requires_the_requested_flag_diagnostic_and_a_clean_compiler_exit` |
| T25 | `coverage::tests::unrelated_probe_failure_is_recorded_as_rejected` |
| T26 | `coverage::tests::llvm_zero_exit_with_mapping_warning_is_degraded` |
| T27 | `coverage_executables::tests::coverage_verdict_uses_only_final_stdout_summary` |
| T28 | `coverage_executables::tests::actual_failed_process_never_reaches_llvm` |
| T29 | `coverage_verify::tests::replay_requires_exact_objects_and_explicit_selection` |
| T30 | `coverage_verify::tests::profiles_require_an_exact_set_of_regular_files_and_matching_pids` |
| T31 | `coverage_verify::tests::shared_sources_resolve_only_inside_the_production_tree` |
| T32 | `r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition` |
| T33 | `coverage_verify::children::tests::child_receipts_require_every_partition_and_keep_scopes_separate` |
| T34 | `coverage_verify::children::tests::xtask_harnesses_require_their_own_launch_count_and_non_test_binary` |
| T35 | `coverage_verify::children::tests::every_launch_needs_one_distinct_child_profile_for_the_exact_binary` |
| T36 | `coverage_verify::macros::tests::diagnostic_requires_exact_primary_error_and_no_extra_messages` |
| T37 | `coverage_verify::macros::tests::one_real_profile_must_belong_to_the_observed_process` |
| T38 | `coverage_verify::tooling::tests::empty_branches_stay_visible_and_malformed_counts_fail` |
| T39 | `coverage_verify::tooling::tests::tooling_filters_dependencies_and_records_unmapped_files` |
| T40 | `r1_plan::qualify::comparison::tests::pair_requires_clean_replays_and_identical_source_and_labels` |
| T41 | `coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals` |
| T42 | `delivered_faults::tests::apfs_seed_and_full_space_reopen_are_distinct_from_retry` |
| T43 | `delivered_faults::tests::exercise_cannot_assert_independent_recovery` |
| T44 | `replica_progress::tests::saved_schema_validates_nullable_fields_identifiers_timestamps_and_relation` |
| T45 | `artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance` |
| T46 | `r1_plan::qualify::dispatch::unix::tests::capture_preserves_plan_and_inventory_errors_before_publication` |
| T47 | `delivery::tests::escaped_self_hashed_and_duplicate_json_paths_reject` |
| T48 | `delivery_matrix::tests::delivery_requires_both_clean_workspace_executions` |
| T49 | `resource_campaign::tests::observation_rechecks_exit_cleanup_samples_and_stream_lengths` |
| T50 | `coordinator_recovery::tests::overlapping_output_is_rejected_before_modifying_package` |
| T51 | `delivery::tests::empty_directory_depth_is_bounded_before_recursion_exhaustion` |
| T52 | `delivery::tests::verified_package_rejects_corruption_extras_symlinks_and_dirty_identity` |
| T53 | `delivery_matrix::tests::workspace_transcript_requires_each_verdict_and_matching_test_counts` |
| T54 | `delivery_matrix::tests::delivery_windows_trace_requires_each_outcome_and_the_delivered_dll` |
| T55 | `delivery_matrix::tests::single_lane_binds_the_controller_bytes_before_using_its_inventory` |
| T56 | `delivery_matrix::tests::delivery_inventories_match_bytes_and_normalize_only_windows_manifests` |
| T57 | `faults::tests::loader_log_requires_the_exact_delivered_path` |
| T58 | `faults::tests::cleanup_attempts_both_retirements_and_both_absence_probes` |
| T59 | `fuzz::tests::delivery_fuzz_requires_archive_inputs_complete_targets_and_actual_logs` |
| T60 | `fuzz::tests::delivery_fuzz_binds_optional_ext4_runtime_to_mount_command_and_cleanup` |
| T61 | `fuzz::tests::delivery_fuzz_rejects_symlinked_artifacts_and_logs` |
| T62 | `fuzz::tests::ext4_runtime_admission_rejects_other_filesystems_and_ambiguous_mounts` |
| T63 | `fuzz::tests::target_inventory_rejects_empty_duplicate_or_unsafe_bins` |
| T64 | `helper_controls::tests::registry_requires_every_integration_target_and_regular_bound_source` |
| T65 | `helper_controls::tests::real_libtest_accounts_for_assertions_and_rejects_empty_or_skipped_execution` |
| T66 | `helper_controls::tests::reports_cannot_hide_failures_or_skips` |
| T67 | `helper_controls::tests::progress_notice_requires_one_known_pending_test_and_a_terminal_result` |
| T68 | `incident_recovery::tests::rejection_adapter_requires_exact_exit_marker_empty_stdout_and_bounded_output` |
| T69 | `incident_recovery::tests::successful_cli_requires_empty_stderr` |
| T70 | `incident_recovery::verify::tests::process_results_require_the_expected_rejection_and_clean_retirement` |
| T71 | `interactive::tests::one_command_consumes_one_bounded_reply_and_graceful_exit_is_reaped` |
| T72 | `interactive::tests::oversized_reply_rejects_and_drop_retires_the_live_group` |
| T73 | `macos_volume::tests::detach_retries_only_clean_busy_and_requires_a_clean_success` |
| T74 | `maintenance_space::tests::ntfs_exhaustion_requires_real_partial_write_and_new_compact_destination` |
| T75 | `maintenance_space::tests::ntfs_owner_quota_requires_the_calibrated_native_code_and_category` |
| T76 | `monthly_workload::tests::trailing_phase_json_and_original_quantile_indices_are_preserved` |
| T77 | `monthly_workload::tests::revised_day_records_distinguish_receipt_resume_from_full_replay` |
| T78 | `notices::tests::actual_packages_not_unused_metadata_and_review_gates` |
| T79 | `notices::tests::declared_paths_and_symlinks_cannot_escape` |
| T80 | `package::tests::core_cargo_features_map_to_the_delivered_abi_bits` |
| T81 | `package::tests::export_comparison_rejects_missing_and_extra_symbols` |
| T82 | `probe::tests::full_inventory_preserves_29_cases_and_explicit_skips` |
| T83 | `probe::tests::duplicate_symbols_are_only_expected_for_rust_static_with_wgpu` |
| T84 | `proof_set::tests::copies_only_listed_files_and_requires_fresh_independent_output` |
| T85 | `proof_set::tests::interrupted_or_corrupt_copy_never_counts_as_complete` |
| T86 | `proof_set::tests::rejects_malformed_duplicate_and_nonlocal_names` |
| T87 | `proof_set::tests::copy_stops_at_the_first_failed_file_or_readback` |
| T88 | `assurance::tests::loopback_ready_exit_stop_and_rejection_record_terminal_state` |
| T89 | `resource_campaign::tests::malformed_json_and_spawn_errors_save_terminal_evidence` |
| T90 | `resource_campaign::tests::group_rss_accounts_for_a_live_child_and_rejects_impossible_samples` |
| T91 | `resource_campaign::tests::invalid_arrival_options_reject_before_creating_output` |
| T92 | `resource_campaign::tests::observer_preserves_observation_cleanup_and_cancellation_failures` |
| T93 | `resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile` |
| T94 | `resource_probe::tests::growth_requires_unique_patch_and_monotonic_released_domains` |
| T95 | `resource_probe::tests::cache_requires_unique_current_or_legacy_sites_and_monotonic_counters` |
| T96 | `rust_source::tests::source_inventory_is_explicit_private_and_in_tree` |
| T97 | `rust_source::tests::metadata_rejects_escapes_publishable_packages_and_git` |
| T98 | `serialization_scale::tests::cleanup_targets_only_matching_owned_resources` |
| T99 | `serialization_scale::tests::breadth_rejects_early_limit_skipped_maintenance_and_wrong_result_types` |
| T100 | `serialization_scale::tests::history_requires_all_roots_and_every_maintenance_phase` |
| T101 | `serialization_scale::tests::instrumentation_accepts_linear_or_indexed_and_rejects_missing_duplicate_sites` |
| T102 | `snapshot_month::tests::month_rejects_missing_extra_and_fabricated_lost_reply_receipts` |
| T103 | `snapshot_month::tests::month_requires_distinct_local_capture_and_follower_observations` |
| T104 | `follower_backup::tests::receipt_parser_separates_local_capture_and_durable_acknowledgment` |
| T105 | `snapshot_upgrade::linux::tests::mutable_or_malformed_images_are_rejected_before_docker` |
| T106 | `snapshot_upgrade::tests::fixture_link_uses_reported_libraries_across_cargo_layouts` |
| T107 | `soak::tests::restored_evidence_checks_payloads_completion_and_timing_summary` |
| T108 | `soak::tests::existing_and_dangling_output_reject_before_external_work` |
| T109 | `soak::tests::failed_source_setup_keeps_terminal_evidence` |
| T110 | `soak::tests::nested_payload_binds_every_round_and_completion` |
| T111 | `soak::tests::wide_nested_requires_exactly_one_refusal_at_first_eviction` |
| T112 | `soak::tests::real_children_need_complete_rounds_and_successful_exit` |
| T113 | `soak::tests::incomplete_inconsistent_and_forged_round_records_reject` |
| T114 | `soak::tests::workload_width_binds_every_round_and_completion` |
| T115 | `soak::tests::timing_summary_requires_measured_phases_and_checks_the_round_clock` |
| T116 | `soak::tests::both_stop_conditions_require_elapsed_time_inside_the_process_clock` |
| T117 | `assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker` |
| T118 | `assurance::tests::source_changes_are_visible_and_corpora_excluded` |
| T119 | `helper_controls::tests::registry_failure_preserves_negative_evidence_before_building` |
| T120 | `assurance::tests::campaign_source_drift_and_timeout_never_qualify` |
| T121 | `sqlite_baseline::tests::invalid_workload_rejects_before_output_and_replay` |
| T122 | `sqlite_baseline::tests::existing_outputs_and_symlinks_reject_before_external_work` |
| T123 | `sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission` |
| T124 | `sqlite_baseline::tests::write_arrivals_check_deadlines_serialization_and_pin_completion` |
| T125 | `study_soak::tests::exact_covering_replies_are_required_across_stable_revisions` |
| T126 | `study_upgrade::tests::fixture_requires_one_native_binary_seam_and_preserves_public_oracles` |
| T127 | `artifact_trace::tests::evidence_prunes_nested_build_caches_before_visiting_them` |
| T128 | `resource_campaign::tests::copied_proof_requires_the_report_and_original_sample_rows` |
| T129 | `serialization_scale::tests::build_overrides_removed_but_rustup_selection_preserved` |
| T130 | `r1_plan::qualify::dispatch::unix::tests::partial_write_and_late_collision_never_publish_partial_or_replace_existing_pins` |
| T131 | `artifact_trace::tests::dangling_output_rejects_before_inputs_or_work` |
| T132 | `toolchain::tests::exact_unix_commands_include_library_header_and_relocatable_rpath` |
| T133 | `toolchain::tests::odin_links_only_packaged_artifact_and_compiler_is_required` |
| T134 | `toolchain::tests::windows_commands_put_import_library_only_after_link` |
| T135 | `toolchain::tests::configuration_hashes_override_and_config_without_credentials` |
| T136 | `toolchain::tests::cargo_home_lookup_matches_platform_environment_case_rules` |
| T137 | `toolchain::tests::runtime_success_and_candidate_eligibility_are_separate` |
| T138 | `toolchain::tests::panic_crt_and_artifact_contracts` |
| T139 | `toolchain::tests::compiler_environment_is_utf16_case_insensitive_and_redacted` |
| T140 | `windows_trace::faults::tests::actual_exhaustion_requires_no_injection_and_a_distinct_read_only_observation` |
| T141 | `windows_trace::faults::tests::exact_outcome_and_fresh_process_revision_are_both_required` |
| T142 | `windows_trace::tests::backslash_payload_keys_are_accepted_and_package_aliases_reject` |
| T143 | `windows_trace::tests::actual_loaded_path_hash_identity_features_pid_and_types_are_required` |
| T144 | `windows_trace::tests::qualified_oracle_bytes_and_hand_computed_cases_are_preserved` |

| Source | SHA-256 |
| --- | --- |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/benchmark.rs` | `3653c9156ce1af8f1b27d0e362419dd69706fac80f6dba29459455f105faddcf` |
| `xtask/src/check.rs` | `3bb7eb71500eb443f0b2289608e3ae82eae5f196e97c7259629355c4d7cc445a` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/compatibility.rs` | `036b3da70dc40dcbce45d4d0fe61894591c0674c180824fef40c7e89abfc37f4` |
| `xtask/src/coordinator_recovery.rs` | `44348037701dc920aef2c1347811959dd59825118fdc84e85110b18d616d750d` |
| `xtask/src/coverage.rs` | `3d07d03d270d14d16c4c9d960635c958dddb4e96a7ea17438da69a21e71fa5b6` |
| `xtask/src/coverage_executables.rs` | `b66a6ffd7f2dee9b2fa0f4ce4986eddf4c6f8451dc9389c0cafd50f4da9c8634` |
| `xtask/src/coverage_verify.rs` | `fc387e1831c3817da904fcb651ee65cb353bd42b0f73a11c8401d1c86587c5a1` |
| `xtask/src/coverage_verify/children.rs` | `c3074f0b8bc18e754afe5ea8ce6c1e26a1a4856af332897b803c11f919825ed7` |
| `xtask/src/coverage_verify/macros.rs` | `422aea797412ad07a56da62216dcc5a3b7b3ad9148d2b604d702042c031ece2e` |
| `xtask/src/coverage_verify/tooling.rs` | `c58981ed21beb92033a2ebf1e46a21af218d8b66f52dca10de657f891752bfc5` |
| `xtask/src/delivered_faults.rs` | `adb0c3f9e44844324ba67e6550123424b4b6fd2231605c3c39dd23d01c795861` |
| `xtask/src/delivery.rs` | `6fd257af131db1925e24b1ed44752d824be5e615f5f59e8361b184fb372f0d63` |
| `xtask/src/delivery_matrix.rs` | `4f9dd091d8c13b533556b4a01b0fbe263f92cd37f64e904baabe54171751d0cf` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/fuzz.rs` | `c49a25a0031ab3cbeaa6b4d303e0c396e2f7c2df8bf2825646403dcd41988680` |
| `xtask/src/helper_controls.rs` | `49040ad27c589978b71c5a956206dea29c0f5c2425d429e2389ada5604fecb37` |
| `xtask/src/incident_recovery.rs` | `31caed485012a32064b678a8813c2536b8af550f3396bab2cc9acde893397cdb` |
| `xtask/src/incident_recovery/verify.rs` | `158273827d1d93d524cecc3a0584ed1b32d4d62b23abb3eab6eb3f0ecfe97bb3` |
| `xtask/src/interactive.rs` | `e03936f132d64f1765567efc00598e784aadc4aacb71582a69871f3848319208` |
| `xtask/src/macos_volume.rs` | `560c40edb20337480643a256bbcf0f863bc4ad3e9f7e2309f4d23314a1212673` |
| `xtask/src/maintenance_space.rs` | `402ec5e967227f12fc6e901e393fdedb253bef1bb235b510a94f8948753b43a0` |
| `xtask/src/monthly_workload.rs` | `71ac19554b3062ff652d998987b1581f0ff47b948d26ae267b85b96f5c7e43a2` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/probe.rs` | `5793e44937c675d43785de54db30ae555a4148038e8affc47377e2866e0c542b` |
| `xtask/src/proof_set.rs` | `1c699f7f270eda5e1d46313c84de2d05a3acf37d3c68614f6afdc7ed307695d4` |
| `xtask/src/qualification_net.rs` | `0c847dc8f58cfeb6ece7dd70af60dc6a442ffdcba959a1c93bd1efe525174fab` |
| `xtask/src/resource_campaign.rs` | `e4d14e6d1c316de2b553231802838ac9be62635ee70053e815b27af8adf2bf54` |
| `xtask/src/resource_probe.rs` | `4b65da88f64119524ce2fe0257917214b1993625c022e07b131287eea1d2594d` |
| `xtask/src/rust_source.rs` | `5b2e70c6ca96494204ea94d1adf8be2205135815724c321aa9739a2100434e17` |
| `xtask/src/serialization_scale.rs` | `396f0888a76395d2878c189d3a5a922206b0d055fa3b673cdaa84b88e36a78be` |
| `xtask/src/snapshot_month.rs` | `86bde06a13cae25ff0fd2ec05acef8cefb0988e08b14fde6ef7617f269be434a` |
| `xtask/src/snapshot_proof.rs` | `3a6f37f065f74bab278f2f6136cad970b979512f8daac485dabf77bc09811d0c` |
| `xtask/src/snapshot_upgrade.rs` | `acf857f2c4cc8a40b9a1f64651cdb39fcda163aa42e792b6d9e4479edf60b73f` |
| `xtask/src/soak.rs` | `16cfd322e40357f821510107c35500f24548edd4021f1396f3219a678bd3ad94` |
| `xtask/src/source_inventory.rs` | `e62886bfb78ec71d344f598e85b065028c32ce1d77fe8896739cffdc52bda02d` |
| `xtask/src/sqlite_baseline.rs` | `ae7333775bfd88b326acd7a2dcf713ba3f756efb11d8cbced8c57a3413a2dc5f` |
| `xtask/src/study_soak.rs` | `430b55111e7145ab89fe9ce1ec5cfe94280dbb18b11087c4164a78e818cf650b` |
| `xtask/src/study_upgrade.rs` | `7624ba2e3597701b188598d0619a48560c4c512c12c0ff84838cedaeb7734782` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |
| `xtask/src/toolchain.rs` | `a0e44e9f90a3d893fa9402a64e4c860e44f0e3029020ce9f8395978fa92fa7b5` |
| `xtask/src/windows_faults.rs` | `eb3b485757058424ab0cb8f6a22eaba8f60bbbce0b50986eb04dc0788aea5e2d` |
| `xtask/src/windows_trace.rs` | `4f34977a84b584686fd4182f4bac0e59a1aadcd9fba7419d991cf9214e7770d2` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| G | xtask::xtask | xtask/src/artifact_trace.rs:43:18–44:51 | 1265..1339 | short_circuit_or | clean_env | T1 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:394:38–394:39 | 13904..13905 | try_propagation | cleanup_commands | T2 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:480:5–481:24 | 16842..16901 | short_circuit_and | retirement | T3 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:480:5–482:24 | 16842..16925 | short_circuit_and | retirement | T3 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:480:5–483:30 | 16842..16955 | short_circuit_and | retirement | T3 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:480:5–484:39 | 16842..16994 | short_circuit_and | retirement | T3 |
| G | xtask::xtask | xtask/src/artifact_trace.rs:101:18–101:20 | 3469..3471 | if | vendor_config | T4 |
| G | xtask::xtask | xtask/src/benchmark.rs:348:63–348:64 | 12642..12643 | try_propagation | verify | T5 |
| G | xtask::xtask | xtask/src/benchmark.rs:54:9–54:12 | 1770..1773 | let_else | parse | T6, T7 |
| G | xtask::xtask | xtask/src/benchmark.rs:105:17–105:19 | 3663..3665 | if | workload | T5, T8 |
| G | xtask::xtask | xtask/src/benchmark.rs:120:9–120:11 | 4221..4223 | if | workload | T5 |
| G | xtask::xtask | xtask/src/benchmark.rs:172:13–172:15 | 5983..5985 | if | summarize | T7 |
| G | xtask::xtask | xtask/src/benchmark.rs:176:22–176:24 | 6127..6129 | if | summarize | T7 |
| G | xtask::xtask | xtask/src/benchmark.rs:181:26–181:28 | 6331..6333 | if | summarize | T7 |
| G | xtask::xtask | xtask/src/benchmark.rs:267:46–267:47 | 9630..9631 | try_propagation | verify | T5, T9 |
| G | xtask::xtask | xtask/src/check.rs:50:16–50:18 | 1193..1195 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:57:9–57:11 | 1453..1455 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:76:5–76:7 | 2047..2049 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:90:5–90:7 | 2623..2625 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:95:5–95:7 | 2767..2769 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:103:9–103:11 | 3027..3029 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:103:12–103:59 | 3030..3077 | short_circuit_and | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:103:12–103:100 | 3030..3118 | short_circuit_and | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:108:9–108:11 | 3249..3251 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:121:9–121:11 | 3641..3643 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:132:5–132:7 | 4104..4106 | if | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:132:8–132:42 | 4107..4141 | short_circuit_and | profile | T10 |
| G | xtask::xtask | xtask/src/check.rs:146:13–146:15 | 4806..4808 | if | profile | T10 |
| G | xtask::xtask | xtask/src/clean.rs:32:13–32:15 | 1016..1018 | if | plan | T11, T12 |
| G | xtask::xtask | xtask/src/clean.rs:35:13–35:15 | 1089..1091 | if | plan | T11 |
| G | xtask::xtask | xtask/src/clean.rs:35:16–38:41 | 1092..1243 | short_circuit_or | plan | T11 |
| G | xtask::xtask | xtask/src/clean.rs:49:5–49:8 | 1486..1489 | for_iteration | plan | T11, T12 |
| G | xtask::xtask | xtask/src/clean.rs:50:9–50:11 | 1519..1521 | if | plan | T11, T12 |
| G | xtask::xtask | xtask/src/clean.rs:50:12–51:47 | 1522..1633 | short_circuit_and | plan | T11, T12 |
| G | xtask::xtask | xtask/src/clean.rs:54:13–54:15 | 1724..1726 | if | plan | T12 |
| G | xtask::xtask | xtask/src/clean.rs:86:56–86:57 | 2772..2773 | try_propagation | run | T11, T12 |
| G | xtask::xtask | xtask/src/clean.rs:93:9–93:11 | 2937..2939 | if | run | T12 |
| G | xtask::xtask | xtask/src/clean.rs:28:34–28:35 | 880..881 | try_propagation | plan | T11, T13 |
| G | xtask::xtask | xtask/src/compatibility.rs:45:9–45:14 | 1485..1490 | match | name | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:98:13–98:15 | 3145..3147 | if | overlay | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:108:37–108:38 | 3412..3413 | try_propagation | overlay | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:111:28–111:30 | 3478..3480 | if | overlay | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:123:26–123:28 | 3979..3981 | if | overlay | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:132:5–132:7 | 4244..4246 | if | overlay | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:162:5–162:7 | 5088..5090 | if | build_plan | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:165:5–165:7 | 5192..5194 | if | build_plan | T14 |
| G | xtask::xtask | xtask/src/compatibility.rs:174:5–174:7 | 5507..5509 | if | expected_identity | T14 |
| G | xtask::xtask | xtask/src/coordinator_recovery.rs:81:35–81:40 | 2631..2636 | match | artifacts | T15 |
| G | xtask::xtask | xtask/src/coordinator_recovery.rs:96:83–96:84 | 3359..3360 | try_propagation | artifacts | T15 |
| G | xtask::xtask | xtask/src/coordinator_recovery.rs:127:9–127:11 | 4337..4339 | if | validate | T16 |
| G | xtask::xtask | xtask/src/coordinator_recovery.rs:174:27–174:28 | 5988..5989 | try_propagation | retain | T17 |
| G | xtask::xtask | xtask/src/coverage.rs:38:13–38:15 | 1421..1423 | if | append_exclusion | T18 |
| G | xtask::xtask | xtask/src/coverage.rs:102:71–102:72 | 3188..3189 | try_propagation | metric_counts | T19 |
| G | xtask::xtask | xtask/src/coverage.rs:106:41–106:42 | 3308..3309 | try_propagation | metric_counts | T19, T20 |
| G | xtask::xtask | xtask/src/coverage.rs:110:42–110:43 | 3433..3434 | try_propagation | metric_counts | T19, T21 |
| G | xtask::xtask | xtask/src/coverage.rs:155:77–155:78 | 4887..4888 | try_propagation | coverage_files | T22 |
| G | xtask::xtask | xtask/src/coverage.rs:186:5–186:7 | 6019..6021 | if | validate_calibration | T19 |
| G | xtask::xtask | xtask/src/coverage.rs:187:23–187:28 | 6065..6070 | match | validate_calibration | T19, T23 |
| G | xtask::xtask | xtask/src/coverage.rs:204:5–204:7 | 6464..6466 | if | unsupported_instrumentation | T24, T25 |
| G | xtask::xtask | xtask/src/coverage.rs:258:5–258:7 | 8512..8514 | if | checked_llvm | T26 |
| G | xtask::xtask | xtask/src/coverage.rs:262:5–262:7 | 8783..8785 | if | checked_llvm | T26 |
| G | xtask::xtask | xtask/src/coverage.rs:262:8–262:34 | 8786..8812 | short_circuit_or | checked_llvm | T26 |
| G | xtask::xtask | xtask/src/coverage_executables.rs:342:5–342:7 | 12564..12566 | if | execute | T27, T28 |
| G | xtask::xtask | xtask/src/coverage_executables.rs:342:8–342:11 | 12567..12570 | pattern_test | execute | T27, T28 |
| G | xtask::xtask | xtask/src/coverage_executables.rs:254:18–254:19 | 9006..9007 | try_propagation | execute | T27, T28 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:332:23–332:24 | 11551..11552 | try_propagation | inventory | T29 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:340:52–340:53 | 11849..11850 | try_propagation | inventory | T29 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:374:35–374:36 | 12871..12872 | try_propagation | profiles | T30 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:376:23–376:24 | 12931..12932 | try_propagation | profiles | T30 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:419:39–419:40 | 14438..14439 | try_propagation | source_key | T31 |
| G | xtask::xtask | xtask/src/coverage_verify.rs:858:27–858:28 | 30697..30698 | try_propagation | receipt_hash | T32, T33 |
| G | xtask::xtask | xtask/src/coverage_verify/children.rs:63:9–63:58 | 2067..2116 | short_circuit_and | bind | T33, T34 |
| G | xtask::xtask | xtask/src/coverage_verify/children.rs:65:71–65:72 | 2226..2227 | try_propagation | bind | T33, T35 |
| G | xtask::xtask | xtask/src/coverage_verify/children.rs:108:44–108:45 | 3993..3994 | try_propagation | receipt | T33 |
| G | xtask::xtask | xtask/src/coverage_verify/children.rs:135:68–135:69 | 5147..5148 | try_propagation | receipt | T33 |
| G | xtask::xtask | xtask/src/coverage_verify/children.rs:138:9–138:11 | 5298..5300 | if | receipt | T33 |
| G | xtask::xtask | xtask/src/coverage_verify/macros.rs:71:5–71:8 | 1925..1928 | let_else | diagnostic | T36 |
| G | xtask::xtask | xtask/src/coverage_verify/macros.rs:98:5–98:8 | 2865..2868 | let_else | profile | T37 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:33:9–33:11 | 1387..1389 | if | summarize | T38, T39 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:36:43–36:44 | 1490..1491 | try_propagation | summarize | T38, T39 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:38:71–38:72 | 1631..1632 | try_propagation | summarize | T38 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:63:23–63:25 | 2471..2473 | if | aggregate | T33, T38 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:64:13–69:18 | 2512..2739 | short_circuit_or | aggregate | T33, T39 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:98:13–99:49 | 3818..3890 | short_circuit_and | aggregate | T33, T38 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:116:44–116:45 | 4623..4624 | try_propagation | receipt | T40, T41 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:126:74–126:75 | 5067..5068 | try_propagation | receipt | T41 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:130:47–130:48 | 5227..5228 | try_propagation | receipt | T41 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:136:80–136:81 | 5513..5514 | try_propagation | receipt | T41 |
| G | xtask::xtask | xtask/src/coverage_verify/tooling.rs:18:71–18:72 | 768..769 | try_propagation | counts | T38 |
| G | xtask::xtask | xtask/src/delivered_faults.rs:22:15–22:17 | 1221..1223 | if | full_space_phase | T42 |
| G | xtask::xtask | xtask/src/delivered_faults.rs:148:9–148:11 | 5372..5374 | if | phase_controls | T43 |
| G | xtask::xtask | xtask/src/delivery.rs:50:65–50:66 | 2280..2281 | try_propagation | deserialize::visit_seq | T44, T45 |
| G | xtask::xtask | xtask/src/delivery.rs:60:63–60:64 | 2653..2654 | try_propagation | deserialize::visit_map | T45, T46 |
| G | xtask::xtask | xtask/src/delivery.rs:61:21–61:23 | 2677..2679 | if | deserialize::visit_map | T45, T47 |
| G | xtask::xtask | xtask/src/delivery.rs:64:63–64:64 | 2882..2883 | try_propagation | deserialize::visit_map | T45, T47 |
| G | xtask::xtask | xtask/src/delivery.rs:73:47–73:48 | 3105..3106 | try_propagation | json | T45, T47 |
| G | xtask::xtask | xtask/src/delivery.rs:76:42–76:43 | 3201..3202 | try_propagation | json_bytes | T45, T48 |
| G | xtask::xtask | xtask/src/delivery.rs:89:27–89:28 | 3631..3632 | try_propagation | read_json | T45, T49 |
| G | xtask::xtask | xtask/src/delivery.rs:94:33–94:34 | 3829..3830 | try_propagation | read_json_hashed | T5, T48 |
| G | xtask::xtask | xtask/src/delivery.rs:133:13–133:15 | 5058..5060 | if | inventory::visit | T50 |
| G | xtask::xtask | xtask/src/delivery.rs:134:67–134:68 | 5143..5144 | try_propagation | inventory::visit | T50, T51 |
| G | xtask::xtask | xtask/src/delivery.rs:158:51–158:52 | 6028..6029 | try_propagation | inventory | T50, T51 |
| G | xtask::xtask | xtask/src/delivery.rs:214:37–214:38 | 7938..7939 | try_propagation | verified | T50, T52 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:314:13–314:18 | 10401..10406 | match | workspace_results | T48, T53 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:404:31–404:82 | 13703..13754 | short_circuit_and | verify_windows_trace | T54 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:416:13–416:15 | 14297..14299 | if | verify_windows_trace | T54 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:530:5–530:7 | 18481..18483 | if | verify_lane | T55 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:530:8–530:11 | 18484..18487 | pattern_test | verify_lane | T55 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:109:20–109:22 | 2941..2943 | if | compare_inventory | T56 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:276:12–276:15 | 8739..8742 | pattern_test | workspace_results | T48 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:278:13–278:15 | 8894..8896 | if | workspace_results | T48, T53 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:278:16–278:56 | 8897..8937 | short_circuit_and | workspace_results | T48, T53 |
| G | xtask::xtask | xtask/src/delivery_matrix.rs:302:19–302:22 | 9884..9887 | pattern_test | workspace_results | T48, T53 |
| G | xtask::xtask | xtask/src/faults.rs:730:9–730:11 | 25009..25011 | if | observes_library | T57 |
| G | xtask::xtask | xtask/src/faults.rs:268:8–272:10 | 8353..8533 | short_circuit_and | cleanup_with | T58 |
| G | xtask::xtask | xtask/src/faults.rs:268:19–268:20 | 8364..8365 | try_propagation | cleanup_with | T58 |
| G | xtask::xtask | xtask/src/fuzz.rs:303:47–303:48 | 12211..12212 | try_propagation | directory | T59, T60 |
| G | xtask::xtask | xtask/src/fuzz.rs:362:20–362:21 | 14690..14691 | try_propagation | verify | T9, T60 |
| G | xtask::xtask | xtask/src/fuzz.rs:395:5–395:7 | 16079..16081 | if | verify | T60, T61 |
| G | xtask::xtask | xtask/src/fuzz.rs:395:8–395:11 | 16082..16085 | pattern_test | verify | T60, T61 |
| G | xtask::xtask | xtask/src/fuzz.rs:53:51–53:52 | 1893..1894 | try_propagation | ext4_mount | T60, T62 |
| G | xtask::xtask | xtask/src/fuzz.rs:476:65–476:66 | 19633..19634 | try_propagation | verify | T59, T60 |
| G | xtask::xtask | xtask/src/fuzz.rs:480:20–480:22 | 19763..19765 | if | verify | T60, T61 |
| G | xtask::xtask | xtask/src/fuzz.rs:480:23–480:26 | 19766..19769 | pattern_test | verify | T60, T61 |
| G | xtask::xtask | xtask/src/fuzz.rs:56:55–56:56 | 2007..2008 | try_propagation | ext4_mount | T60, T62 |
| G | xtask::xtask | xtask/src/fuzz.rs:61:49–61:50 | 2200..2201 | try_propagation | ext4_mount | T60, T62 |
| G | xtask::xtask | xtask/src/fuzz.rs:534:83–534:84 | 22316..22317 | try_propagation | verify | T59, T60 |
| G | xtask::xtask | xtask/src/fuzz.rs:537:86–537:87 | 22494..22495 | try_propagation | verify | T60, T61 |
| G | xtask::xtask | xtask/src/fuzz.rs:550:61–550:62 | 23079..23080 | try_propagation | verify | T59, T60 |
| G | xtask::xtask | xtask/src/fuzz.rs:83:38–83:39 | 3055..3056 | try_propagation | targets | T60, T63 |
| G | xtask::xtask | xtask/src/fuzz.rs:99:37–99:38 | 3575..3576 | try_propagation | targets | T60, T63 |
| G | xtask::xtask | xtask/src/helper_controls.rs:97:69–97:70 | 2902..2903 | try_propagation | external | T64 |
| G | xtask::xtask | xtask/src/helper_controls.rs:201:5–201:8 | 6323..6326 | for_iteration | test_list | T65, T66 |
| G | xtask::xtask | xtask/src/helper_controls.rs:230:9–230:11 | 7299..7301 | if | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:230:12–230:15 | 7302..7305 | pattern_test | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:238:16–238:18 | 7691..7693 | if | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:238:19–238:22 | 7694..7697 | pattern_test | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:244:13–244:15 | 8086..8088 | if | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:244:16–244:19 | 8089..8092 | pattern_test | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:254:89–254:90 | 8594..8595 | try_propagation | validate_with_filtered | T67 |
| G | xtask::xtask | xtask/src/helper_controls.rs:292:64–292:65 | 9956..9957 | try_propagation | validate_with_filtered | T66, T67 |
| G | xtask::xtask | xtask/src/incident_recovery.rs:91:22–91:24 | 2484..2486 | if | command | T68, T69 |
| G | xtask::xtask | xtask/src/incident_recovery.rs:95:10–95:11 | 2625..2626 | try_propagation | command | T68 |
| G | xtask::xtask | xtask/src/incident_recovery.rs:96:9–96:11 | 2636..2638 | if | command | T68, T69 |
| G | xtask::xtask | xtask/src/incident_recovery/verify.rs:40:33–40:35 | 1202..1204 | if | outcome | T70 |
| G | xtask::xtask | xtask/src/interactive.rs:63:13–63:15 | 2152..2154 | if | line_until | T71 |
| G | xtask::xtask | xtask/src/interactive.rs:63:16–63:19 | 2155..2158 | pattern_test | line_until | T71 |
| G | xtask::xtask | xtask/src/interactive.rs:83:9–83:14 | 3115..3120 | while | send_until | T71 |
| G | xtask::xtask | xtask/src/interactive.rs:135:9–135:11 | 4976..4978 | if | drop | T71, T72 |
| G | xtask::xtask | xtask/src/interactive.rs:135:12–135:15 | 4979..4982 | pattern_test | drop | T71, T72 |
| G | xtask::xtask | xtask/src/macos_volume.rs:38:9–38:14 | 1053..1058 | match | retry_detach | T73 |
| G | xtask::xtask | xtask/src/maintenance_space.rs:102:28–102:30 | 3288..3290 | if | verify_phase | T74, T75 |
| G | xtask::xtask | xtask/src/maintenance_space.rs:35:9–35:14 | 949..954 | match | replaces_source | T74 |
| G | xtask::xtask | xtask/src/monthly_workload.rs:150:5–150:7 | 4860..4862 | if | row | T76, T77 |
| G | xtask::xtask | xtask/src/notices.rs:265:9–265:12 | 10137..10140 | for_iteration | collect | T78 |
| G | xtask::xtask | xtask/src/notices.rs:78:5–78:7 | 2495..2497 | if | candidates | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:78:8–78:11 | 2498..2501 | pattern_test | candidates | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:98:9–98:12 | 3262..3265 | for_iteration | candidates::walk | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:102:13–102:15 | 3447..3449 | if | candidates::walk | T78 |
| G | xtask::xtask | xtask/src/notices.rs:110:62–110:88 | 3849..3875 | short_circuit_or | candidates::walk | T78 |
| G | xtask::xtask | xtask/src/notices.rs:124:9–124:14 | 4310..4315 | match | candidates | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:125:22–125:47 | 4348..4373 | match_guard | candidates | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:128:22–128:39 | 4502..4519 | match_guard | candidates | T78 |
| G | xtask::xtask | xtask/src/notices.rs:129:22–129:33 | 4574..4585 | match_guard | candidates | T78, T79 |
| G | xtask::xtask | xtask/src/notices.rs:130:17–130:19 | 4607..4609 | if | candidates | T78 |
| G | xtask::xtask | xtask/src/notices.rs:17:5–17:7 | 576..578 | if | resolve | T50, T78 |
| G | xtask::xtask | xtask/src/notices.rs:22:5–22:10 | 721..726 | while | resolve | T50 |
| G | xtask::xtask | xtask/src/package.rs:48:5–48:8 | 1513..1516 | for_iteration | library_feature_mask | T80 |
| G | xtask::xtask | xtask/src/package.rs:48:75–48:76 | 1583..1584 | try_propagation | library_feature_mask | T80 |
| G | xtask::xtask | xtask/src/package.rs:50:17–50:22 | 1682..1687 | match | library_feature_mask | T80 |
| G | xtask::xtask | xtask/src/package.rs:50:36–50:37 | 1701..1702 | try_propagation | library_feature_mask | T80 |
| G | xtask::xtask | xtask/src/package.rs:95:9–95:14 | 2987..2992 | while | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:95:15–96:81 | 2993..3094 | short_circuit_and | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:96:18–96:80 | 3031..3093 | short_circuit_or | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:100:9–100:11 | 3148..3150 | if | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:104:9–104:14 | 3246..3251 | while | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:104:15–105:80 | 3252..3352 | short_circuit_and | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:105:17–105:79 | 3289..3351 | short_circuit_or | identifiers | T81 |
| G | xtask::xtask | xtask/src/package.rs:116:13–116:85 | 3613..3685 | short_circuit_and | verify_exports | T81 |
| G | xtask::xtask | xtask/src/probe.rs:53:5–53:7 | 1580..1582 | if | labels | T82 |
| G | xtask::xtask | xtask/src/probe.rs:56:13–56:15 | 1693..1695 | if | labels | T82 |
| G | xtask::xtask | xtask/src/probe.rs:69:5–69:7 | 1947..1949 | if | duplicate_result | T83 |
| G | xtask::xtask | xtask/src/proof_set.rs:43:5–43:8 | 1303..1306 | for_iteration | entries | T84, T85, T86 |
| G | xtask::xtask | xtask/src/proof_set.rs:77:61–77:62 | 2490..2491 | try_propagation | regular | T84, T87 |
| G | xtask::xtask | xtask/src/proof_set.rs:123:63–123:64 | 3720..3721 | try_propagation | verify_files | T84, T87 |
| G | xtask::xtask | xtask/src/proof_set.rs:197:17–197:22 | 6187..6192 | match | run | T84, T87 |
| G | xtask::xtask | xtask/src/qualification_net.rs:21:5–21:7 | 672..674 | if | ready_line | T88 |
| G | xtask::xtask | xtask/src/resource_campaign.rs:285:11–285:12 | 10101..10102 | try_propagation | observe_with | T89, T90 |
| G | xtask::xtask | xtask/src/resource_campaign.rs:1192:20–1192:22 | 44952..44954 | if | run | T91 |
| G | xtask::xtask | xtask/src/resource_campaign.rs:252:11–252:12 | 8852..8853 | try_propagation | observe_with | T89, T92 |
| G | xtask::xtask | xtask/src/resource_campaign.rs:263:33–263:34 | 9223..9224 | try_propagation | observe_with | T89, T90 |
| G | xtask::xtask | xtask/src/resource_probe.rs:304:10–304:11 | 10198..10199 | try_propagation | validate_reference | T93 |
| G | xtask::xtask | xtask/src/resource_probe.rs:92:6–92:7 | 3253..3254 | try_propagation | growth_text | T94, T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:94:5–94:7 | 3297..3299 | if | growth_text | T94, T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:125:5–125:7 | 4339..4341 | if | cache_text | T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:144:20–144:22 | 4978..4980 | if | cache_text | T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:242:9–242:11 | 8415..8417 | if | measurements | T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:242:12–242:15 | 8418..8421 | pattern_test | measurements | T95 |
| G | xtask::xtask | xtask/src/resource_probe.rs:259:6–259:7 | 8934..8935 | try_propagation | growth | T94 |
| G | xtask::xtask | xtask/src/resource_probe.rs:270:71–270:72 | 9243..9244 | try_propagation | cache | T95 |
| G | xtask::xtask | xtask/src/rust_source.rs:63:9–63:11 | 2138..2140 | if | copy_sources | T96 |
| G | xtask::xtask | xtask/src/rust_source.rs:88:9–88:11 | 3193..3195 | if | validate_metadata | T97 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:385:52–385:53 | 13545..13546 | try_propagation | cleanup_commands | T98 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:59:30–59:32 | 1574..1576 | if | epochs | T99 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:71:26–71:28 | 1888..1890 | if | cases | T99, T100 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:80:24–80:26 | 2105..2107 | if | cases | T99, T100 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:92:5–92:7 | 2461..2463 | if | phases | T99 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:140:5–140:7 | 3932..3934 | if | validate_events | T99 |
| G | xtask::xtask | xtask/src/serialization_scale.rs:192:30–192:35 | 5553..5558 | match | instrument | T101 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:59:24–59:26 | 2054..2056 | if | observations | T102 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:60:21–60:23 | 2119..2121 | if | observations | T102 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:61:20–61:58 | 2183..2221 | short_circuit_and | observations | T102 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:62:23–62:25 | 2245..2247 | if | observations | T102 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:84:36–84:37 | 3099..3100 | try_propagation | observations | T102, T103 |
| G | xtask::xtask | xtask/src/snapshot_month.rs:85:9–85:11 | 3110..3112 | if | observations | T102 |
| G | xtask::xtask | xtask/src/snapshot_proof.rs:43:35–43:36 | 1584..1585 | try_propagation | receipt | T104 |
| G | xtask::xtask | xtask/src/snapshot_proof.rs:10:5–13:71 | 360..488 | short_circuit_and | hex | T104, T105 |
| G | xtask::xtask | xtask/src/snapshot_proof.rs:13:22–13:70 | 439..487 | short_circuit_or | hex | T104, T105 |
| G | xtask::xtask | xtask/src/snapshot_proof.rs:23:65–23:66 | 864..865 | try_propagation | receipt | T104 |
| G | xtask::xtask | xtask/src/snapshot_upgrade.rs:85:13–85:15 | 2477..2479 | if | from_build | T106 |
| G | xtask::xtask | xtask/src/soak.rs:308:5–308:7 | 10333..10335 | if | driver_command | T107 |
| G | xtask::xtask | xtask/src/soak.rs:308:8–308:11 | 10336..10339 | pattern_test | driver_command | T107 |
| G | xtask::xtask | xtask/src/soak.rs:310:9–310:11 | 10415..10417 | if | driver_command | T107 |
| G | xtask::xtask | xtask/src/soak.rs:323:60–323:61 | 10806..10807 | try_propagation | verify_invocation | T107 |
| G | xtask::xtask | xtask/src/soak.rs:356:26–356:27 | 12089..12090 | try_propagation | verify_evidence | T107 |
| G | xtask::xtask | xtask/src/soak.rs:384:49–384:50 | 13103..13104 | try_propagation | replay | T107 |
| G | xtask::xtask | xtask/src/soak.rs:450:6–450:7 | 15810..15811 | try_propagation | replay | T107 |
| G | xtask::xtask | xtask/src/soak.rs:493:66–493:67 | 17242..17243 | try_propagation | run | T108, T109 |
| G | xtask::xtask | xtask/src/soak.rs:78:18–78:23 | 2541..2546 | match | workload | T110 |
| G | xtask::xtask | xtask/src/soak.rs:80:70–80:71 | 2664..2665 | try_propagation | workload | T110 |
| G | xtask::xtask | xtask/src/soak.rs:94:36–94:38 | 3068..3070 | if | workload | T110, T111 |
| G | xtask::xtask | xtask/src/soak.rs:125:40–125:41 | 4197..4198 | try_propagation | summary | T112, T113 |
| G | xtask::xtask | xtask/src/soak.rs:135:25–135:51 | 4531..4557 | short_circuit_and | summary | T110, T111, T114 |
| G | xtask::xtask | xtask/src/soak.rs:135:25–135:66 | 4531..4572 | short_circuit_and | summary | T110, T111, T114 |
| G | xtask::xtask | xtask/src/soak.rs:135:25–135:93 | 4531..4599 | short_circuit_and | summary | T110, T111, T114 |
| G | xtask::xtask | xtask/src/soak.rs:141:9–141:11 | 4812..4814 | if | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:173:63–173:64 | 6094..6095 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:173:93–173:94 | 6124..6125 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:185:50–185:51 | 6652..6653 | try_propagation | summary | T113, T115 |
| G | xtask::xtask | xtask/src/soak.rs:195:56–195:57 | 7027..7028 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:195:86–195:87 | 7057..7058 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:201:42–201:43 | 7268..7269 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:202:45–202:46 | 7315..7316 | try_propagation | summary | T113 |
| G | xtask::xtask | xtask/src/soak.rs:252:6–252:7 | 8925..8926 | try_propagation | observe | T112 |
| G | xtask::xtask | xtask/src/soak.rs:253:73–253:74 | 9000..9001 | try_propagation | observe | T112 |
| G | xtask::xtask | xtask/src/soak.rs:270:5–270:7 | 9408..9410 | if | verify_duration | T116 |
| G | xtask::xtask | xtask/src/source_inventory.rs:61:5–61:7 | 1727..1729 | if | walk | T45, T117 |
| G | xtask::xtask | xtask/src/source_inventory.rs:64:5–64:8 | 1785..1788 | for_iteration | walk | T117, T118, T119, T120 |
| G | xtask::xtask | xtask/src/source_inventory.rs:69:9–69:11 | 1945..1947 | if | walk | T117, T118 |
| G | xtask::xtask | xtask/src/source_inventory.rs:77:9–77:11 | 2262..2264 | if | walk | T117, T118 |
| G | xtask::xtask | xtask/src/source_inventory.rs:80:17–81:62 | 2372..2437 | short_circuit_or | walk | T26, T60, T117 |
| G | xtask::xtask | xtask/src/source_inventory.rs:80:17–85:18 | 2372..2608 | short_circuit_or | walk | T26, T60, T117 |
| G | xtask::xtask | xtask/src/source_inventory.rs:80:17–89:18 | 2372..2797 | short_circuit_or | walk | T26, T60, T117 |
| G | xtask::xtask | xtask/src/source_inventory.rs:28:9–28:11 | 974..976 | if | snapshot | T5, T45 |
| G | xtask::xtask | xtask/src/sqlite_baseline.rs:75:20–75:21 | 2023..2024 | try_propagation | admit | T121, T122 |
| G | xtask::xtask | xtask/src/sqlite_baseline.rs:85:57–85:58 | 2384..2385 | try_propagation | admit | T122, T123 |
| G | xtask::xtask | xtask/src/sqlite_baseline.rs:125:5–125:7 | 3680..3682 | if | check_round | T123 |
| G | xtask::xtask | xtask/src/sqlite_baseline.rs:177:93–177:94 | 5659..5660 | try_propagation | arrival_timings | T124 |
| G | xtask::xtask | xtask/src/sqlite_baseline.rs:188:19–188:21 | 6138..6140 | if | arrival_timings | T124 |
| G | xtask::xtask | xtask/src/study_soak.rs:244:9–244:11 | 7667..7669 | if | observe | T125 |
| G | xtask::xtask | xtask/src/study_upgrade.rs:87:5–87:7 | 2850..2852 | if | fixture | T126 |
| G | xtask::xtask | xtask/src/support.rs:375:9–375:12 | 12223..12226 | for_iteration | qualification_inventory::walk | T46, T127 |
| G | xtask::xtask | xtask/src/support.rs:383:13–383:15 | 12575..12577 | if | qualification_inventory::walk | T107, T127, T128 |
| G | xtask::xtask | xtask/src/support.rs:383:16–387:79 | 12578..12814 | short_circuit_or | qualification_inventory::walk | T107, T127, T128 |
| G | xtask::xtask | xtask/src/support.rs:383:17–384:73 | 12579..12682 | short_circuit_and | qualification_inventory::walk | T127 |
| G | xtask::xtask | xtask/src/support.rs:398:13–398:15 | 13181..13183 | if | qualification_inventory::walk | T127 |
| G | xtask::xtask | xtask/src/support.rs:399:72–399:73 | 13271..13272 | try_propagation | qualification_inventory::walk | T127 |
| G | xtask::xtask | xtask/src/support.rs:418:56–418:57 | 13964..13965 | try_propagation | qualification_inventory | T127 |
| G | xtask::xtask | xtask/src/support.rs:434:18–435:51 | 14410..14482 | short_circuit_or | cargo_build_env | T129 |
| G | xtask::xtask | xtask/src/support.rs:60:9–60:14 | 1478..1483 | match | library | T10 |
| G | xtask::xtask | xtask/src/support.rs:285:35–285:36 | 9365..9366 | try_propagation | new | T130, T131 |
| G | xtask::xtask | xtask/src/toolchain.rs:336:34–336:36 | 10765..10767 | if | consumers | T132, T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:337:58–337:59 | 10857..10858 | try_propagation | consumers | T133, T134 |
| G | xtask::xtask | xtask/src/toolchain.rs:344:17–344:19 | 11059..11061 | if | consumers | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:360:46–360:48 | 11733..11735 | if | consumers | T132 |
| G | xtask::xtask | xtask/src/toolchain.rs:361:39–361:41 | 11815..11817 | if | consumers | T132 |
| G | xtask::xtask | xtask/src/toolchain.rs:396:19–396:24 | 13313..13318 | match | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:416:14–416:15 | 14112..14113 | try_propagation | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:417:38–417:40 | 14154..14156 | if | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:422:22–422:24 | 14299..14301 | if | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:438:9–438:11 | 14837..14839 | if | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:461:5–461:7 | 15718..15720 | if | plan | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:60:9–60:11 | 1891..1893 | if | configuration | T135, T136 |
| G | xtask::xtask | xtask/src/toolchain.rs:60:12–63:46 | 1894..2052 | short_circuit_or | configuration | T135, T136 |
| G | xtask::xtask | xtask/src/toolchain.rs:82:9–82:11 | 2633..2635 | if | configuration | T136 |
| G | xtask::xtask | xtask/src/toolchain.rs:98:17–98:22 | 3296..3301 | match | cargo_home | T135, T136 |
| G | xtask::xtask | xtask/src/toolchain.rs:135:5–135:33 | 4430..4458 | short_circuit_and | candidate_eligible | T137 |
| G | xtask::xtask | xtask/src/toolchain.rs:138:8–138:13 | 4536..4541 | match | artifacts | T132, T133, T138 |
| G | xtask::xtask | xtask/src/toolchain.rs:179:13–179:15 | 5993..5995 | if | which | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:189:6–189:7 | 6301..6302 | try_propagation | windows_tool | T133, T134 |
| G | xtask::xtask | xtask/src/toolchain.rs:199:9–199:11 | 6571..6573 | if | windows_identity | T139 |
| G | xtask::xtask | xtask/src/toolchain.rs:199:12–199:15 | 6574..6577 | pattern_test | windows_identity | T139 |
| G | xtask::xtask | xtask/src/toolchain.rs:293:5–293:10 | 9495..9500 | match | library_flags | T133 |
| G | xtask::xtask | xtask/src/toolchain.rs:307:8–307:13 | 9887..9892 | match | dependency | T133 |
| G | xtask::xtask | xtask/src/windows_faults.rs:15:5–15:10 | 317..322 | match | expected | T140 |
| G | xtask::xtask | xtask/src/windows_faults.rs:17:28–17:30 | 386..388 | if | expected | T140, T141 |
| G | xtask::xtask | xtask/src/windows_trace.rs:102:50–102:51 | 3374..3375 | try_propagation | verified | T142 |
| G | xtask::xtask | xtask/src/windows_trace.rs:140:12–140:14 | 4676..4678 | if | canonical_windows | T143 |
| G | xtask::xtask | xtask/src/windows_trace.rs:184:9–184:11 | 6123..6125 | if | attestation | T143 |
| G | xtask::xtask | xtask/src/windows_trace.rs:206:5–206:7 | 6794..6796 | if | case | T144 |
| G | xtask::xtask | xtask/src/windows_trace.rs:206:8–206:11 | 6797..6800 | pattern_test | case | T144 |
