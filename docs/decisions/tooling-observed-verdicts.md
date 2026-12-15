# Process reports, replication progress and mutation planning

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
| T1 | `assurance::tests::loopback_ready_exit_stop_and_rejection_record_terminal_state` |
| T2 | `compatibility::tests::both_profiles_reject_existing_and_dangling_outputs_before_build` |
| T3 | `artifact_trace::tests::detached_worker_identity_does_not_invent_git_provenance` |
| T4 | `assurance::tests::campaign_failures_persist_terminal_evidence_and_stdout_cannot_satisfy_marker` |
| T5 | `assurance::tests::exact_expected_exit_rejects_success_and_another_failure` |
| T6 | `assurance::tests::campaign_source_drift_and_timeout_never_qualify` |
| T7 | `assurance::tests::cancellation_between_commands_stays_latched_through_retirement` |
| T8 | `assurance::tests::loopback_unwind_retires_live_server_without_waiting_for_deadline` |
| T9 | `assurance::tests::private_campaign_restricts_output_even_when_initialization_fails` |
| T10 | `artifact_trace::tests::dangling_output_rejects_before_inputs_or_work` |
| T11 | `mutations::tests::source_copy_skips_its_own_output_and_rejects_symlink_escape` |
| T12 | `mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs` |
| T13 | `mutations::preview::tests::cached_or_unrelated_artifacts_and_failed_compilation_never_count` |
| T14 | `mutations::preview::tests::process_test_requires_a_rebuilt_application_and_known_harness` |
| T15 | `mutations::preview::tests::draft_finds_only_a_unique_production_occurrence` |
| T16 | `mutations::preview::tests::test_override_keeps_integration_binary_and_updates_lib_filter` |
| T17 | `mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs` |
| T18 | `mutations::preview::tests::unowned_aliased_or_future_cache_is_never_reused` |
| T19 | `mutations::windows_receipt::tests::archived_command_rechecks_both_streams` |
| T20 | `mutations::windows_receipt::tests::archived_msvc_profile_and_artifact_are_exact` |
| T21 | `mutations::windows_receipt::tests::publication_requires_the_mutants_own_target_and_assertion` |
| T22 | `mutations::windows_receipt::tests::archived_commands_require_exact_arguments_and_clean_retirement` |
| T23 | `mutations::windows::tests::windows_outcomes_require_exact_nonempty_test_failure_and_retirement` |
| T24 | `mutations::windows::tests::coordinator_controls_bind_exact_binary_source_and_assertion` |
| T25 | `mutations::windows::tests::windows_commands_select_each_profile_once_before_exact_test_flags` |
| T26 | `mutations::windows::tests::windows_source_replacement_preserves_crlf_and_test_bytes` |
| T27 | `mutations::windows::tests::publication_registry_pins_both_native_path_assertions` |
| T28 | `mutations::windows::tests::windows_artifact_requires_one_real_owned_test_executable` |
| T29 | `mutations::windows::tests::source_file_list_excludes_only_owned_output` |
| T30 | `r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head` |
| T31 | `r1_plan::tests::ledger_bound_cases_survive_full_and_affected_planning` |
| T32 | `r1_plan::tests::campaign_requires_both_membership_and_selection` |
| T33 | `r1_plan::qualify::tests::base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate` |
| T34 | `r1_plan::qualify::tests::incomplete_and_ambiguous_bindings_fail_before_selection` |
| T35 | `r1_plan::qualify::tests::verification_requires_exact_contents_inventory_and_pin` |
| T36 | `r1_plan::qualify::bundle::candidate::tests::every_candidate_receipt_is_required_even_after_schedule_success` |
| T37 | `r1_plan::qualify::bundle::tests::missing_half_never_runs_or_completes_a_pair` |
| T38 | `r1_plan::qualify::bundle::tests::missing_rejected_or_degraded_evidence_independently_prevents_completion` |
| T39 | `r1_plan::qualify::comparison::tests::ordinary_parents_require_a_consistent_profile_partition` |
| T40 | `r1_plan::qualify::comparison::tests::incomplete_or_inconsistent_inputs_fail_before_comparison` |
| T41 | `r1_plan::qualify::comparison::tests::parent_counts_and_empty_test_receipts_are_distinct` |
| T42 | `r1_plan::qualify::comparison::tests::pair_requires_clean_replays_and_identical_source_and_labels` |
| T43 | `r1_plan::qualify::dispatch::capture::tests::invalid_schedules_never_turn_into_empty_or_partial_download_plans` |
| T44 | `r1_plan::qualify::dispatch::capture::tests::ambiguous_or_mismatched_artifacts_abort_collection` |
| T45 | `r1_plan::qualify::dispatch::tests::publication_selection_and_job_outcomes_remain_separate` |
| T46 | `r1_plan::qualify::dispatch::retry::tests::carried_planner_and_worker_keep_their_original_receipt_ids` |
| T47 | `r1_plan::qualify::dispatch::tests::dispatch_checks_every_page_and_identity` |
| T48 | `r1_plan::qualify::dispatch::retry::tests::every_retry_page_and_job_updates_only_its_own_dispatch` |
| T49 | `r1_plan::qualify::dispatch::unix::tests::host_schedule_binds_profiles_shards_and_case_bytes_independently` |
| T50 | `r1_plan::qualify::dispatch::unix::stage::tests::selection_requires_successful_jobs_and_exact_host_schedule` |
| T51 | `r1_plan::qualify::dispatch::unix::stage::tests::output_is_exclusive_and_cannot_recurse_into_downloads` |
| T52 | `r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile` |
| T53 | `r1_plan::qualify::worker::tests::incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected` |
| T54 | `replica_progress::tests::prior_source_requires_same_enrollment_and_monotonic_revision` |
| T55 | `replica_progress::tests::relations_and_prior_never_fabricate_durable_progress` |
| T56 | `replica_progress::tests::saved_schema_validates_nullable_fields_identifiers_timestamps_and_relation` |
| T57 | `replica_progress::tests::failed_ship_preserves_verified_local_capture_without_acknowledgment` |
| T58 | `replica_progress::tests::rollback_against_prior_stops_before_shipping` |
| T59 | `replica_progress::tests::invalid_identity_and_oversized_revision_reject_before_poll` |
| T60 | `replica_progress::tests::later_recovery_cannot_mask_a_regressing_operation_revision` |
| T61 | `replica_progress::tests::excessive_output_is_rejected_before_the_child_deadline` |
| T62 | `replica_progress::tests::observer_log_setup_failure_launches_no_child` |
| T63 | `replica_progress::tests::timeout_keeps_valid_prior_as_historical_only` |
| T64 | `replica_progress::tests::sampled_poll_rejects_regression_after_an_unavailable_sample_and_continues` |
| T65 | `replica_progress::tests::existing_or_dangling_observation_rejects_before_replication` |
| T66 | `replica_progress::tests::sampled_progress_keeps_durable_age_and_catch_up_separate_from_failed_probes` |
| T67 | `resource_campaign::tests::group_rss_accounts_for_a_live_child_and_rejects_impossible_samples` |
| T68 | `supervise::tests::detached_sessions_are_retired_after_timeout_exit_or_malformed_journal` |
| T69 | `supervise::tests::malformed_journal_fails_after_direct_worker_cleanup` |
| T70 | `resource_campaign::tests::observer_preserves_arguments_and_retires_descendants_after_leader_exit` |
| T71 | `supervise::unix::controls::discovery_walks_known_ancestors_and_never_reuses_a_reaped_root_pid` |
| T72 | `resource_campaign::tests::real_output_cap_and_deadline_retire_child_groups` |
| T73 | `supervise::unix::controls::probe_wait_sampler_and_combined_failures_still_reap` |
| T74 | `supervise::unix::controls::group_eperm_cannot_hide_probe_live_group_or_late_exit_failures` |
| T75 | `assurance::tests::configured_limits_reach_child_files_and_both_streams` |
| T76 | `interactive-supervisor` |
| T77 | `resource_campaign::tests::malformed_json_and_spawn_errors_save_terminal_evidence` |
| T78 | `soak::tests::real_children_need_complete_rounds_and_successful_exit` |
| T79 | `unnamed` |
| T80 | `assurance::tests::paired_commands_overlap_and_both_reports_survive_failure` |
| T81 | `incident_recovery::tests::rejection_adapter_requires_exact_exit_marker_empty_stdout_and_bounded_output` |
| T82 | `trace_model::tests::binary_bounds_and_round_trip` |
| T83 | `trace_model::tests::invalid_v2_validation_and_unknown_version_reject` |
| T84 | `trace_model::tests::finite_v1_conflicts_and_durable_history` |
| T85 | `trace_model::tests::hand_checked_publications_and_missing_delete` |
| T86 | `trace_model::tests::hand_checked_retained_publication_validation_and_reopen` |
| T87 | `trace_model::tests::hand_checked_whole_database_empty_publication_and_terminal_states` |
| T88 | `trace_model::tests::v2_validation_matrix_and_v1_prefix_are_frozen` |
| T89 | `trace_process::tests::trace_admission_records_the_original_error_without_creating_logs` |
| T90 | `trace_process::tests::a_successful_trace_requires_both_output_digests` |

| Source | SHA-256 |
| --- | --- |
| `xtask/src/assurance.rs` | `53602a8371bc7e44e6a3d294bd03c1cd4c87c7215efbb97243ad0d9eaac147cf` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |
| `xtask/src/mutations/windows_receipt.rs` | `63446c8e6801230d98b1502df2ae43b4f65223c42bb76e3036adaca215a07b9b` |
| `xtask/src/mutations_windows.rs` | `975752a2f4a406e8ad1909b2a72a13de5a208cce1c0324e8dbbd3d21fc14b3c8` |
| `xtask/src/r1_plan.rs` | `dc0e440a1089e4648441f38fa6888090b1e25f07358c737f9e572d5a67fd661b` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |
| `xtask/src/r1_plan/qualify/bundle.rs` | `84293b3abe6373f0423264440d848c38a7059c0bab09166ef956bc5e58ae4249` |
| `xtask/src/r1_plan/qualify/comparison.rs` | `c811104872c2502013343a80e481e0335c447f87ae974a0341014048c3b5fefd` |
| `xtask/src/r1_plan/qualify/dispatch.rs` | `a82765777a30f97159c2507d35c68137c4ae792541c93e9dfb59eb99b2526a4e` |
| `xtask/src/r1_plan/qualify/dispatch/retry.rs` | `effaa47a37a8758cf2976a9cf2e1c8be079673142113275f84e22143dca85e63` |
| `xtask/src/r1_plan/qualify/dispatch/unix.rs` | `52fb4930781ba67ea34c2e9aca307607391f52b30d8cc2ab9264513eb4ba04d2` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/r1_plan/qualify/worker.rs` | `b8b71f4cd12c9b9090140ce927196fc8fcd116e86d759c6bd6cd89e608f9d122` |
| `xtask/src/replica_progress.rs` | `5b72a1aa368303d3c43ea004a95e9de59e87f78df2f45614ad56a548601d2830` |
| `xtask/src/replica_progress/monitor.rs` | `53081b155fe4a54391d4cee507f711013dcbac79cfb2c181963f05b26066061c` |
| `xtask/src/supervise.rs` | `38dfdc2d4277992317fb1f675abc0ad57bb18059fa7ba6a8e7b26a4215bdf175` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |
| `xtask/src/trace_process.rs` | `ed3e89b7e430be459268b14101165663a98d1a8ad3278e0d2d017b867115496f` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| G | xtask::xtask | xtask/src/assurance.rs:270:13–270:15 | 10137..10139 | if | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:270:16–270:50 | 10140..10174 | short_circuit_or | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:278:24–278:26 | 10461..10463 | if | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:278:27–278:61 | 10464..10498 | short_circuit_or | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:33:96–33:97 | 1101..1102 | try_propagation | fresh | T2, T3 |
| G | xtask::xtask | xtask/src/assurance.rs:354:54–354:59 | 13179..13184 | match | record | T1, T4, T5, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:360:22–360:24 | 13535..13537 | if | record | T4, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:360:25–360:28 | 13538..13541 | pattern_test | record | T4, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:365:20–365:22 | 13676..13678 | if | record | T4, T5, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:365:23–365:26 | 13679..13682 | pattern_test | record | T4, T5, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:377:9–377:11 | 14365..14367 | if | record | T4, T6 |
| G | xtask::xtask | xtask/src/assurance.rs:407:9–407:11 | 15557..15559 | if | finish | T3, T7 |
| G | xtask::xtask | xtask/src/assurance.rs:407:12–407:15 | 15560..15563 | pattern_test | finish | T3, T7 |
| G | xtask::xtask | xtask/src/assurance.rs:408:13–408:15 | 15596..15598 | if | finish | T6, T7 |
| G | xtask::xtask | xtask/src/assurance.rs:412:13–412:15 | 15787..15789 | if | finish | T6, T7 |
| G | xtask::xtask | xtask/src/assurance.rs:60:9–60:11 | 1943..1945 | if | drop | T1, T8 |
| G | xtask::xtask | xtask/src/assurance.rs:80:58–80:59 | 2680..2681 | try_propagation | new_private | T9 |
| G | xtask::xtask | xtask/src/assurance.rs:92:46–92:47 | 3339..3340 | try_propagation | create | T2, T3 |
| G | xtask::xtask | xtask/src/assurance.rs:109:9–109:11 | 3989..3991 | if | from_directory | T3, T4 |
| G | xtask::xtask | xtask/src/assurance.rs:111:89–111:90 | 4111..4112 | try_propagation | from_directory | T4, T6, T9 |
| G | xtask::xtask | xtask/src/assurance.rs:23:5–23:7 | 669..671 | if | absolute | T3, T4, T10 |
| G | xtask::xtask | xtask/src/assurance.rs:262:21–262:23 | 9772..9774 | if | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:262:24–262:27 | 9775..9778 | pattern_test | ready_process | T1 |
| G | xtask::xtask | xtask/src/assurance.rs:263:49–263:50 | 9871..9872 | try_propagation | ready_process | T1 |
| G | xtask::xtask | xtask/src/mutations.rs:345:9–345:11 | 11682..11684 | if | copy_source | T11 |
| G | xtask::xtask | xtask/src/mutations.rs:429:13–429:66 | 14312..14365 | short_circuit_and | finish_output | T12 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:302:9–302:11 | 10392..10394 | if | fresh_build | T13 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:303:20–303:64 | 10450..10494 | short_circuit_and | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:303:20–303:90 | 10450..10520 | short_circuit_and | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:303:32–303:63 | 10462..10493 | short_circuit_or | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:314:21–315:27 | 10874..10916 | short_circuit_and | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:321:24–326:14 | 11167..11482 | short_circuit_and | fresh_build | T13 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:325:26–325:84 | 11409..11467 | short_circuit_and | fresh_build | T13 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:327:9–327:11 | 11492..11494 | if | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:327:12–327:29 | 11495..11512 | short_circuit_or | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:329:13–329:18 | 11593..11598 | match | fresh_build | T13, T14 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:333:57–333:82 | 11827..11852 | match_guard | fresh_build | T13 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:61:9–61:12 | 1870..1873 | let_else | expand | T15 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:72:9–72:11 | 2313..2315 | if | expand | T15, T16 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:72:12–72:15 | 2316..2319 | pattern_test | expand | T15, T16 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:73:13–73:15 | 2357..2359 | if | expand | T16 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:180:24–180:29 | 6089..6094 | match | acquire | T17, T18 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:238:9–238:11 | 8040..8042 | if | release | T17 |
| G | xtask::xtask | xtask/src/mutations/preview.rs:242:9–242:11 | 8164..8166 | if | release | T17 |
| G | xtask::xtask | xtask/src/mutations/windows_receipt.rs:69:29–69:30 | 2365..2366 | try_propagation | command | T19 |
| G | xtask::xtask | xtask/src/mutations/windows_receipt.rs:69:48–69:49 | 2384..2385 | try_propagation | command | T19 |
| G | xtask::xtask | xtask/src/mutations/windows_receipt.rs:100:47–100:48 | 3385..3386 | try_propagation | binary_path | T20 |
| G | xtask::xtask | xtask/src/mutations/windows_receipt.rs:146:80–146:81 | 4960..4961 | try_propagation | check | T21 |
| G | xtask::xtask | xtask/src/mutations/windows_receipt.rs:25:16–25:18 | 833..835 | if | process | T19, T22 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:79:5–80:36 | 3126..3211 | short_circuit_and | qualifies | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:79:5–81:49 | 3126..3260 | short_circuit_and | qualifies | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:79:25–79:27 | 3146..3148 | if | qualifies | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:85:19–85:21 | 3369..3371 | if | verdict | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:86:5–86:7 | 3411..3413 | if | verdict | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:86:8–86:80 | 3414..3486 | short_circuit_or | verdict | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:102:5–108:93 | 4051..4298 | short_circuit_and | verdict | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:106:11–108:92 | 4171..4297 | short_circuit_or | verdict | T23, T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:136:5–136:7 | 5215..5217 | if | test_command | T24, T25 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:136:8–136:11 | 5218..5221 | pattern_test | test_command | T24, T25 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:145:5–145:7 | 5582..5584 | if | apply_native | T24, T26 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:150:56–150:57 | 5794..5795 | try_propagation | apply_native | T26 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:156:20–156:22 | 5980..5982 | if | pinned_source | T24, T27 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:181:9–181:12 | 6838..6841 | let_else | artifact_path | T24, T28 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:199:40–199:41 | 7512..7513 | try_propagation | artifact | T24 |
| G | xtask::xtask | xtask/src/mutations_windows.rs:219:24–219:80 | 8092..8148 | short_circuit_and | input_names | T29 |
| G | xtask::xtask | xtask/src/r1_plan.rs:148:5–148:8 | 4643..4646 | for_iteration | campaign_cases | T30, T31, T32 |
| G | xtask::xtask | xtask/src/r1_plan.rs:198:5–198:7 | 6032..6034 | if | selection | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan.rs:198:8–198:11 | 6035..6038 | pattern_test | selection | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan.rs:245:9–245:12 | 7501..7504 | for_iteration | render | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan.rs:246:28–246:33 | 7558..7563 | match | render | T30 |
| G | xtask::xtask | xtask/src/r1_plan.rs:251:13–251:15 | 7806..7808 | if | render | T30 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:147:22–147:23 | 4883..4884 | try_propagation | plan_for | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:149:5–149:7 | 4932..4934 | if | plan_for | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:149:8–149:11 | 4935..4938 | pattern_test | plan_for | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:150:27–150:28 | 4985..4986 | try_propagation | plan_for | T33, T34 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:155:66–155:67 | 5225..5226 | try_propagation | plan_for | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:157:33–157:34 | 5322..5323 | try_propagation | plan_for | T30, T33, T34 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:172:23–172:28 | 6068..6073 | match | plan_for | T30, T33 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:230:27–230:28 | 8384..8385 | try_propagation | save | T35 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:233:9–233:11 | 8503..8505 | if | save | T35 |
| G | xtask::xtask | xtask/src/r1_plan/qualify.rs:256:72–256:73 | 9259..9260 | try_propagation | verify_files | T35 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:66:13–66:15 | 1853..1855 | if | check | T36 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:71:9–71:11 | 1975..1977 | if | check | T36 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:74:9–74:14 | 2025..2030 | match | check | T36, T37 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:76:17–76:19 | 2136..2138 | if | check | T37, T38 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:54:31–54:32 | 1559..1560 | try_propagation | profiles | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:59:38–59:39 | 1810..1811 | try_propagation | profiles | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:69:40–69:41 | 2108..2109 | try_propagation | status | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:70:44–70:45 | 2154..2155 | try_propagation | status | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:72:5–72:7 | 2215..2217 | if | status | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:86:41–86:42 | 2714..2715 | try_propagation | status | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:100:8–100:10 | 3240..3242 | if | status | T39, T40, T41 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:176:55–176:56 | 5898..5899 | try_propagation | inspect | T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:185:34–185:35 | 6169..6170 | try_propagation | inspect | T39, T40 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:216:5–216:7 | 7422..7424 | if | inspect | T42 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:59:36–59:37 | 1661..1662 | try_propagation | artifact | T43, T44 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:71:41–71:42 | 2174..2175 | try_propagation | worker | T43, T44 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:159:5–159:7 | 5437..5439 | if | check | T45, T46 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:205:72–205:73 | 7543..7544 | try_propagation | check | T46, T47 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:210:13–210:15 | 7725..7727 | if | check | T46 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:52:17–52:19 | 2466..2468 | if | apply | T46, T48 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:52:47–52:48 | 2496..2497 | try_propagation | apply | T46 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:72:5–72:8 | 3138..3141 | let_else | carried_execution | T46, T48 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:77:5–77:7 | 3291..3293 | if | carried_execution | T46 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:321:68–321:69 | 10937..10938 | try_propagation | host_schedule | T49, T50 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:73:27–73:28 | 2377..2378 | try_propagation | reserve | T51 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:57:9–57:11 | 1583..1585 | if | jobs | T52 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:66:9–66:11 | 1894..1896 | if | jobs | T52 |
| G | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:79:5–79:7 | 2255..2257 | if | attempts | T53 |
| G | xtask::xtask | xtask/src/replica_progress.rs:326:9–326:11 | 10066..10068 | if | reconcile | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress.rs:329:9–329:11 | 10182..10184 | if | reconcile | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress.rs:329:12–329:15 | 10185..10188 | pattern_test | reconcile | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress.rs:334:43–334:44 | 10414..10415 | try_propagation | reconcile | T54 |
| G | xtask::xtask | xtask/src/replica_progress.rs:407:19–407:24 | 12537..12542 | match | valid_timestamp | T55, T56, T57 |
| G | xtask::xtask | xtask/src/replica_progress.rs:481:74–481:75 | 15077..15078 | try_propagation | prior_record | T56, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:481:76–481:77 | 15079..15080 | try_propagation | prior_record | T56, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:508:22–508:23 | 16010..16011 | try_propagation | local_identity | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:517:38–517:39 | 16305..16306 | try_propagation | follower_receipt | T56 |
| G | xtask::xtask | xtask/src/replica_progress.rs:528:22–528:23 | 16724..16725 | try_propagation | follower_receipt | T56, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:594:9–594:11 | 18679..18681 | if | digest_file | T57 |
| G | xtask::xtask | xtask/src/replica_progress.rs:631:69–631:70 | 19982..19983 | try_propagation | invoke | T57, T61 |
| G | xtask::xtask | xtask/src/replica_progress.rs:673:44–673:45 | 21246..21247 | try_propagation | run_cli | T61, T62 |
| G | xtask::xtask | xtask/src/replica_progress.rs:674:9–674:11 | 21257..21259 | if | run_cli | T61, T63 |
| G | xtask::xtask | xtask/src/replica_progress.rs:680:9–680:11 | 21492..21494 | if | run_cli | T57, T61 |
| G | xtask::xtask | xtask/src/replica_progress.rs:737:97–737:98 | 23628..23629 | try_propagation | describe | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:765:21–765:23 | 24678..24680 | if | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:765:24–765:27 | 24681..24684 | pattern_test | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:774:9–774:11 | 24982..24984 | if | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:774:12–774:15 | 24985..24988 | pattern_test | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:780:65–780:66 | 25248..25249 | try_propagation | check | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:786:9–786:11 | 25440..25442 | if | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:786:12–786:15 | 25443..25446 | pattern_test | check | T57, T58 |
| G | xtask::xtask | xtask/src/replica_progress.rs:787:45–787:46 | 25513..25514 | try_propagation | check | T58, T63 |
| G | xtask::xtask | xtask/src/replica_progress.rs:801:9–801:11 | 25909..25911 | if | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:801:12–801:15 | 25912..25915 | pattern_test | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:810:9–810:11 | 26224..26226 | if | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:813:49–813:50 | 26382..26383 | try_propagation | check | T57, T63 |
| G | xtask::xtask | xtask/src/replica_progress.rs:815:29–815:31 | 26458..26460 | if | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:815:32–815:35 | 26461..26464 | pattern_test | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:836:9–836:11 | 27346..27348 | if | check | T57, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:856:18–856:20 | 28053..28055 | if | observe_with_prior | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:874:5–874:7 | 28629..28631 | if | observe_with_prior | T59, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:874:8–874:11 | 28632..28635 | pattern_test | observe_with_prior | T59, T60 |
| G | xtask::xtask | xtask/src/replica_progress.rs:876:9–876:11 | 28704..28706 | if | observe_with_prior | T59, T64 |
| G | xtask::xtask | xtask/src/replica_progress.rs:877:47–877:49 | 28795..28797 | if | observe_with_prior | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:902:5–902:7 | 29560..29562 | if | admit | T64, T65 |
| G | xtask::xtask | xtask/src/replica_progress.rs:902:8–902:11 | 29563..29566 | pattern_test | admit | T64, T65 |
| G | xtask::xtask | xtask/src/replica_progress.rs:916:5–916:7 | 30108..30110 | if | admit | T64, T65 |
| G | xtask::xtask | xtask/src/replica_progress.rs:916:8–916:11 | 30111..30114 | pattern_test | admit | T64, T65 |
| G | xtask::xtask | xtask/src/replica_progress.rs:169:16–169:18 | 4566..4568 | if | valid | T55, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:217:38–217:40 | 6040..6042 | if | new | T57, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:232:9–232:11 | 6465..6467 | if | relation | T54, T59 |
| G | xtask::xtask | xtask/src/replica_progress.rs:235:9–235:11 | 6564..6566 | if | relation | T54, T66 |
| G | xtask::xtask | xtask/src/replica_progress.rs:239:9–239:14 | 6700..6705 | match | relation | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress.rs:242:22–242:65 | 6876..6919 | match_guard | relation | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress.rs:322:9–322:11 | 9902..9904 | if | reconcile | T54, T55 |
| G | xtask::xtask | xtask/src/replica_progress/monitor.rs:55:27–55:29 | 1872..1874 | if | sample | T66 |
| G | xtask::xtask | xtask/src/replica_progress/monitor.rs:79:9–79:11 | 2791..2793 | if | run | T64 |
| G | xtask::xtask | xtask/src/replica_progress/monitor.rs:90:9–90:11 | 3257..3259 | if | run | T64 |
| G | xtask::xtask | xtask/src/replica_progress/monitor.rs:28:9–28:11 | 681..683 | if | sample | T66 |
| G | xtask::xtask | xtask/src/supervise.rs:400:9–400:11 | 12104..12106 | if | signal | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:474:17–474:19 | 14820..14822 | if | probe | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:474:20–474:23 | 14823..14826 | pattern_test | probe | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:633:9–633:11 | 21060..21062 | if | add_group_member | T67 |
| G | xtask::xtask | xtask/src/supervise.rs:688:9–688:12 | 23554..23557 | let_else | journal | T4, T6, T68 |
| G | xtask::xtask | xtask/src/supervise.rs:703:13–703:18 | 24153..24158 | match | journal | T68, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:735:32–735:47 | 25322..25337 | short_circuit_or | descendants | T4, T6, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:738:29–739:98 | 25524..25626 | short_circuit_or | descendants | T4, T6, T68, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:740:13–740:15 | 25640..25642 | if | descendants | T4, T6, T68, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:740:16–740:73 | 25643..25700 | short_circuit_or | descendants | T4, T6, T68, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:740:18–740:43 | 25645..25670 | short_circuit_or | descendants | T4, T6, T70, T71 |
| G | xtask::xtask | xtask/src/supervise.rs:744:17–744:19 | 25799..25801 | if | descendants | T4, T6, T70, T71, T72 |
| G | xtask::xtask | xtask/src/supervise.rs:744:20–745:41 | 25802..25873 | short_circuit_and | descendants | T4, T6, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:744:20–746:98 | 25802..25971 | short_circuit_and | descendants | T4, T6, T70, T71, T72 |
| G | xtask::xtask | xtask/src/supervise.rs:746:25–746:61 | 25898..25934 | short_circuit_and | descendants | T4, T6, T71, T72 |
| G | xtask::xtask | xtask/src/supervise.rs:746:25–746:97 | 25898..25970 | short_circuit_or | descendants | T4, T6, T70, T71, T72 |
| G | xtask::xtask | xtask/src/supervise.rs:746:65–746:97 | 25938..25970 | short_circuit_and | descendants | T4, T6, T70 |
| G | xtask::xtask | xtask/src/supervise.rs:806:9–806:14 | 28067..28072 | match | retire | T4, T6, T73 |
| G | xtask::xtask | xtask/src/supervise.rs:812:9–812:11 | 28273..28275 | if | retire | T4, T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:812:12–812:15 | 28276..28279 | pattern_test | retire | T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:815:9–815:11 | 28383..28385 | if | retire | T4, T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:830:9–830:11 | 28968..28970 | if | retire | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:830:12–830:15 | 28971..28974 | pattern_test | retire | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:848:21–848:23 | 29827..29829 | if | retire | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:848:24–848:27 | 29830..29833 | pattern_test | retire | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:851:25–851:30 | 30058..30063 | match | retire | T4, T6, T74 |
| G | xtask::xtask | xtask/src/supervise.rs:853:36–855:35 | 30151..30294 | match_guard | retire | T4, T6, T74 |
| G | xtask::xtask | xtask/src/supervise.rs:854:37–854:85 | 30211..30259 | short_circuit_and | retire | T4, T6, T74 |
| G | xtask::xtask | xtask/src/supervise.rs:869:21–869:23 | 31012..31014 | if | retire | T6, T73 |
| G | xtask::xtask | xtask/src/supervise.rs:869:24–869:27 | 31015..31018 | pattern_test | retire | T4, T6, T73 |
| G | xtask::xtask | xtask/src/supervise.rs:878:22–878:43 | 31339..31360 | match_guard | retire | T6, T74, T75 |
| G | xtask::xtask | xtask/src/supervise.rs:885:9–885:11 | 31570..31572 | if | retire | T4, T6, T74 |
| G | xtask::xtask | xtask/src/supervise.rs:885:12–885:15 | 31573..31576 | pattern_test | retire | T4, T6, T74 |
| G | xtask::xtask | xtask/src/supervise.rs:888:9–888:11 | 31700..31702 | if | retire | T4, T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:888:12–888:15 | 31703..31706 | pattern_test | retire | T4, T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:896:21–896:26 | 32058..32063 | match | retire | T6, T73 |
| G | xtask::xtask | xtask/src/supervise.rs:911:13–911:15 | 32586..32588 | if | retire | T4, T6, T68 |
| G | xtask::xtask | xtask/src/supervise.rs:962:9–962:11 | 34284..34286 | if | execute_with | T4, T6, T61 |
| G | xtask::xtask | xtask/src/supervise.rs:962:12–962:15 | 34287..34290 | pattern_test | execute_with | T4, T61 |
| G | xtask::xtask | xtask/src/supervise.rs:965:9–965:11 | 34374..34376 | if | execute_with | T4, T6, T76 |
| G | xtask::xtask | xtask/src/supervise.rs:965:12–965:15 | 34377..34380 | pattern_test | execute_with | T4, T6, T76 |
| G | xtask::xtask | xtask/src/supervise.rs:994:63–994:64 | 35475..35476 | try_propagation | execute_with | T6, T77 |
| G | xtask::xtask | xtask/src/supervise.rs:1012:53–1012:58 | 35987..35992 | match | execute_with | T6, T78 |
| G | xtask::xtask | xtask/src/supervise.rs:1024:13–1024:15 | 36469..36471 | if | execute_with | T6, T79 |
| G | xtask::xtask | xtask/src/supervise.rs:1024:16–1024:19 | 36472..36475 | pattern_test | execute_with | T4, T6, T79, T80 |
| G | xtask::xtask | xtask/src/supervise.rs:1038:74–1038:75 | 37247..37248 | try_propagation | execute_with | T4, T6, T75 |
| G | xtask::xtask | xtask/src/supervise.rs:1039:74–1039:75 | 37323..37324 | try_propagation | execute_with | T4, T6, T75 |
| G | xtask::xtask | xtask/src/supervise.rs:1044:17–1044:19 | 37527..37529 | if | execute_with | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1044:46–1044:47 | 37556..37557 | try_propagation | execute_with | T6, T73 |
| G | xtask::xtask | xtask/src/supervise.rs:1047:17–1047:19 | 37621..37623 | if | execute_with | T6, T79 |
| G | xtask::xtask | xtask/src/supervise.rs:1051:17–1051:19 | 37784..37786 | if | execute_with | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1055:17–1055:19 | 37982..37984 | if | execute_with | T6, T68 |
| G | xtask::xtask | xtask/src/supervise.rs:1055:20–1055:79 | 37985..38044 | short_circuit_and | execute_with | T6, T68 |
| G | xtask::xtask | xtask/src/supervise.rs:1057:56–1057:57 | 38191..38192 | try_propagation | execute_with | T68, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:1060:17–1060:19 | 38307..38309 | if | execute_with | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1061:36–1061:38 | 38377..38379 | if | execute_with | T4, T6, T67 |
| G | xtask::xtask | xtask/src/supervise.rs:1063:28–1063:30 | 38458..38460 | if | execute_with | T67, T77 |
| G | xtask::xtask | xtask/src/supervise.rs:1069:48–1069:49 | 38784..38785 | try_propagation | execute_with | T73, T77 |
| G | xtask::xtask | xtask/src/supervise.rs:1071:21–1071:23 | 38829..38831 | if | execute_with | T4, T6, T67, T77 |
| G | xtask::xtask | xtask/src/supervise.rs:1071:24–1071:27 | 38832..38835 | pattern_test | execute_with | T4, T6, T67, T77 |
| G | xtask::xtask | xtask/src/supervise.rs:1084:9–1084:11 | 39373..39375 | if | execute_with | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1084:12–1084:15 | 39376..39379 | pattern_test | execute_with | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1087:9–1087:11 | 39471..39473 | if | execute_with | T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:1087:12–1087:15 | 39474..39477 | pattern_test | execute_with | T4, T6, T69 |
| G | xtask::xtask | xtask/src/supervise.rs:1091:9–1091:14 | 39684..39689 | while | execute_with | T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1091:17–1091:35 | 39692..39710 | short_circuit_and | execute_with | T6, T81 |
| G | xtask::xtask | xtask/src/supervise.rs:1092:13–1092:15 | 39726..39728 | if | execute_with | T6, T75 |
| G | xtask::xtask | xtask/src/supervise.rs:1092:16–1092:19 | 39729..39732 | pattern_test | execute_with | T6, T75 |
| G | xtask::xtask | xtask/src/supervise.rs:1109:9–1109:11 | 40392..40394 | if | execute_with | T4, T6, T79 |
| G | xtask::xtask | xtask/src/supervise.rs:1109:12–1109:68 | 40395..40451 | short_circuit_and | execute_with | T4, T6 |
| G | xtask::xtask | xtask/src/supervise.rs:1109:12–1109:97 | 40395..40480 | short_circuit_and | execute_with | T4, T6, T79 |
| G | xtask::xtask | xtask/src/supervise.rs:192:32–192:37 | 5075..5080 | match | run_controlled | T4, T78 |
| G | xtask::xtask | xtask/src/trace_model.rs:55:23–55:25 | 1824..1826 | if | encode | T82, T83 |
| G | xtask::xtask | xtask/src/trace_model.rs:70:23–70:25 | 2281..2283 | if | decode | T82, T83 |
| G | xtask::xtask | xtask/src/trace_model.rs:72:16–72:18 | 2339..2341 | if | decode | T82 |
| G | xtask::xtask | xtask/src/trace_model.rs:93:21–93:22 | 3037..3038 | try_propagation | decode | T82 |
| G | xtask::xtask | xtask/src/trace_model.rs:97:24–97:25 | 3130..3131 | try_propagation | expected | T83, T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:118:35–118:37 | 4053..4055 | if | expected | T84, T85 |
| G | xtask::xtask | xtask/src/trace_model.rs:130:21–130:23 | 4560..4562 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:132:28–132:30 | 4638..4640 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:134:25–134:27 | 4716..4718 | if | expected | T84, T86, T87, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:134:28–135:70 | 4719..4828 | short_circuit_or | expected | T84, T86, T87, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:134:28–138:86 | 4719..4994 | short_circuit_or | expected | T84, T86, T87, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:134:29–134:66 | 4720..4757 | short_circuit_and | expected | T84, T86, T87 |
| G | xtask::xtask | xtask/src/trace_model.rs:135:33–135:69 | 4791..4827 | short_circuit_and | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:143:29–143:32 | 5166..5169 | for_iteration | expected | T84, T86 |
| G | xtask::xtask | xtask/src/trace_model.rs:145:33–145:35 | 5287..5289 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:145:36–145:39 | 5290..5293 | pattern_test | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:155:28–155:30 | 5778..5780 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:158:25–158:28 | 5913..5916 | for_iteration | expected | T84, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:159:29–159:31 | 5975..5977 | if | expected | T84, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:159:32–159:35 | 5978..5981 | pattern_test | expected | T84, T88 |
| G | xtask::xtask | xtask/src/trace_model.rs:167:25–167:27 | 6313..6315 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:167:28–167:31 | 6316..6319 | pattern_test | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:172:25–172:27 | 6545..6547 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:175:25–175:27 | 6667..6669 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:178:25–178:27 | 6786..6788 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:184:29–184:31 | 7074..7076 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:184:32–184:35 | 7077..7080 | pattern_test | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:214:21–214:23 | 8296..8298 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:214:24–214:27 | 8299..8302 | pattern_test | expected | T84 |
| G | xtask::xtask | xtask/src/trace_model.rs:239:21–239:23 | 9182..9184 | if | expected | T84 |
| G | xtask::xtask | xtask/src/trace_process.rs:86:19–86:20 | 2498..2499 | try_propagation | run | T89, T90 |
| G | xtask::xtask | xtask/src/trace_process.rs:132:20–132:22 | 4219..4221 | if | run | T90 |
