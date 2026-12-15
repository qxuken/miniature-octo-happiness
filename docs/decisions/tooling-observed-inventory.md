# Inventory and comparator tests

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
| T1 | `review::tests::a_historical_gap_row_remains_an_individual_gap` |
| T2 | `tests::cfg_three_valued_evaluation_does_not_guess_features` |
| T3 | `review::tests::grouping_and_operand_order_change_the_expected_outcome` |
| T4 | `tests::compound_conditions_cfg_exclusions_and_source_identity_are_explicit` |
| T5 | `review::tests::multiway_match_keeps_the_gap_until_every_arm_has_a_control` |
| T6 | `tests::generated_code_and_unresolved_modules_are_visible` |
| T7 | `tests::module_resolution_carries_cfg_and_external_paths` |
| T8 | `tests::shared_source_changes_between_targets_do_not_overwrite_earlier_provenance` |
| T9 | `relocate::tests::moves_only_unique_unchanged_selectors` |
| T10 | `review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input` |
| T11 | `review::tests::renamed_decisions_and_unknown_schemas_reject` |
| T12 | `review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review` |
| T13 | `review::tests::changed_source_and_reference_bytes_reject` |
| T14 | `review::tests::catalog_review_rejects_target_omissions_unknown_scopes_and_zero_count_changes` |
| T15 | `review::tests::position_only_rows_need_an_explicit_single_source_ledger` |
| T16 | `review::tests::omitted_or_ambiguous_source_dispositions_reject` |
| T17 | `review::tests::windows_coordinator_oracle_must_match_the_current_reviewed_source` |
| T18 | `review::tests::changed_record_identity_ranges_and_denominators_reject` |
| T19 | `review::tests::opt_in_and_nested_tests_cannot_replace_a_regular_test` |
| T20 | `review::tests::repeated_conditions_require_an_exact_control_start_byte` |
| T21 | `review::tests::shared_files_do_not_transfer_historical_rows_or_runtime_scope_to_new_targets` |
| T22 | `review::tests::arm_controls_require_exact_order_and_distinct_one_to_one_names` |
| T23 | `tests::history_survives_reopen_gc_vacuum_backup_and_restore` |
| T24 | `tests::reclamation_rolls_back_partial_delete_count_and_commit_failures` |
| T25 | `tests::invalid_catalog_columns_and_last_retained_view_are_reported` |
| T26 | `tests::full_oracle_rejects_noncanonical_keys_and_corrupted_state` |

| Source | SHA-256 |
| --- | --- |
| `tools/decision-inventory/src/main.rs` | `7982a75a38267925a6e393346aa1518056abd1844f05abbd3a61eb5fc5542d0c` |
| `tools/decision-inventory/src/relocate.rs` | `a85fce9b4f217ae160b8431489cc6dd72edce9d0b6ad9327e1b373828709779c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `tools/sqlite-baseline/src/sqlite.rs` | `895ce1949577b7f732eefae4ee771ac916cd32f353520710dee4dfbee629d236` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:316:9–316:11 | 10614..10616 | if | visit_item | T1 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:45:13–45:15 | 1258..1260 | if | cfg_value | T2 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:380:21–380:23 | 12879..12881 | if | visit_expr | T1, T3 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:46:17–46:19 | 1305..1307 | if | cfg_value | T2 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:48:24–48:26 | 1395..1397 | if | cfg_value | T2, T4 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:412:13–412:15 | 14044..14046 | if | visit_arm | T4, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:412:16–412:19 | 14047..14050 | pattern_test | visit_arm | T4, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:449:9–449:11 | 15268..15270 | if | visit_item_mod | T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:449:12–449:15 | 15271..15274 | pattern_test | visit_item_mod | T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:53:20–53:22 | 1558..1560 | if | cfg_value | T2 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:472:20–472:22 | 16078..16080 | if | visit_item_mod | T6, T7 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:472:23–472:26 | 16081..16084 | pattern_test | visit_item_mod | T6, T7 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:56:24–56:26 | 1693..1695 | if | cfg_value | T2 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:200:9–200:11 | 6357..6359 | if | file | T1, T8 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:205:20–205:25 | 6572..6577 | match | file | T1, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:29:5–29:10 | 741..746 | match | cfg_value | T2 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:250:13–250:15 | 7983..7985 | if | enter | T1, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:31:13–31:15 | 821..823 | if | cfg_value | T2, T4 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:259:13–259:15 | 8352..8354 | if | enter | T1, T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:259:16–259:55 | 8355..8394 | short_circuit_or | enter | T1, T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:262:13–262:15 | 8495..8497 | if | enter | T1, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:269:13–269:15 | 8746..8748 | if | enter | T1, T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:269:16–275:40 | 8749..9000 | short_circuit_or | enter | T1, T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:270:21–275:39 | 8774..8999 | short_circuit_and | enter | T4, T6 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:77:9–77:12 | 3076..3079 | let_else | propose | T9 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:323:26–323:31 | 11995..12000 | match | reconcile | T1, T10, T11, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:328:14–328:15 | 12205..12206 | try_propagation | reconcile | T1, T10, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:338:56–338:57 | 12519..12520 | try_propagation | reconcile | T1, T12, T13 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:347:62–347:63 | 12868..12869 | try_propagation | reconcile | T1, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:352:5–352:7 | 13077..13079 | if | reconcile | T1, T10, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:358:54–358:55 | 13404..13405 | try_propagation | reconcile | T10 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:369:14–369:15 | 13807..13808 | try_propagation | reconcile | T10 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:377:10–377:11 | 14100..14101 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:384:10–384:11 | 14349..14350 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:393:14–393:15 | 14697..14698 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:47:10–47:11 | 1500..1501 | try_propagation | pins | T1, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:407:14–407:15 | 15207..15208 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:414:14–414:15 | 15522..15523 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:450:9–450:11 | 16756..16758 | if | reconcile | T12, T15 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:450:12–450:15 | 16759..16762 | pattern_test | reconcile | T12, T15 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:454:14–454:15 | 16975..16976 | try_propagation | reconcile | T15 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:481:10–481:11 | 17884..17885 | try_propagation | reconcile | T1, T12, T16 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:505:69–505:70 | 19155..19156 | try_propagation | reconcile | T1, T12, T17 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:516:9–516:11 | 19586..19588 | if | reconcile | T1, T10, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:522:14–522:15 | 19817..19818 | try_propagation | reconcile | T10, T14 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:527:48–527:49 | 20006..20007 | try_propagation | reconcile | T1, T18 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:534:10–534:11 | 20287..20288 | try_propagation | reconcile | T1, T12, T18 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:539:6–539:7 | 20437..20438 | try_propagation | reconcile | T1, T18 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:541:9–541:12 | 20500..20503 | for_iteration | reconcile | T1, T12, T19 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:545:13–545:15 | 20627..20629 | if | reconcile | T1, T10, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:579:5–579:8 | 21806..21809 | for_iteration | reconcile | T1, T5, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:586:25–586:26 | 22210..22211 | try_propagation | reconcile | T1, T12, T20 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:613:10–613:11 | 23238..23239 | try_propagation | reconcile | T1, T11, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:616:63–616:64 | 23374..23375 | try_propagation | reconcile | T1, T3, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:617:58–617:59 | 23434..23435 | try_propagation | reconcile | T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:628:25–628:30 | 23960..23965 | match | reconcile | T1, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:632:33–632:35 | 24221..24223 | if | reconcile | T1, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:632:36–632:39 | 24224..24227 | pattern_test | reconcile | T1, T12 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:678:9–678:11 | 26156..26158 | if | reconcile | T1, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:702:13–702:15 | 27501..27503 | if | reconcile | T1, T10, T21 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:702:16–702:93 | 27504..27581 | short_circuit_and | reconcile | T1, T10, T21 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:711:23–711:25 | 28116..28118 | if | reconcile | T1 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:713:17–713:19 | 28320..28322 | if | reconcile | T1, T3 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:715:17–715:170 | 28476..28629 | short_circuit_and | reconcile | T1, T3, T20 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:718:29–718:71 | 28755..28797 | short_circuit_and | reconcile | T1, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:27–721:29 | 28970..28972 | if | reconcile | T1, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:57–721:59 | 29000..29002 | if | reconcile | T1 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:111–721:113 | 29054..29056 | if | reconcile | T1 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:721:146–721:148 | 29089..29091 | if | reconcile | T1, T15 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:722:22–722:24 | 29213..29215 | if | reconcile | T1, T5 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:725:16–725:18 | 29415..29417 | if | reconcile | T1 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:732:5–732:7 | 30800..30802 | if | reconcile | T1, T10 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:770:6–770:7 | 32125..32126 | try_propagation | coordinator_source_pins | T17 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:782:10–782:11 | 32678..32679 | try_propagation | coordinator_source_pins | T17 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:13:5–13:7 | 399..401 | if | ensure | T22 |
| G | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:22:40–22:41 | 596..597 | try_propagation | strings | T22 |
| G | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:42:5–42:7 | 1019..1021 | if | connect | T23 |
| G | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:330:9–330:11 | 11282..11284 | if | sqlite_run | T23, T24, T25 |
| G | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:79:42–79:43 | 2111..2112 | try_propagation | items | T23, T25, T26 |
| G | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:38:5–38:7 | 893..895 | if | connect | T23 |
