# Tier B operational checks

[Replay guide](../tooling-review.md#operational-checks-and-examples) · Rust 1.100.0 · 15 December 2026

Each E row binds a source site to the operation tested below. The unit
of evidence is successful operation, a representative failure and its
observable effect or cleanup. A row for a call using `?` does not imply
that every syscall at that site failed. I denotes a reviewed invariant.
These rows do not establish compiler MC/DC, independent mutation
detection, durability on a new device or a new release qualification.
The previous seven observed pairs still have to replay in both profiles.

## Contracts

| Key | Checked operation and failure boundary |
| --- | --- |
| Seeds | Run each generator separately with a file obstructing the output directory. Require exit 1 and unchanged sentinel bytes. Remove it, regenerate from empty and compare every file with its tracked counterpart. Counts by generator are 70 core, 7 CRDT, 66 operations and 36 snapshot inputs. Keep the older extended image as additional input. |
| Clock | Two threads obtain one epoch, one leader publishes it. An arrival due immediately returns on or after that epoch. A later arrival cannot return early. Join the worker. |
| Pressure | The native compound run builds nested values and holds concurrent drafts. Allocation succeeds until the cap. The next commit returns Limit, retry returns Closed, physical length stays fixed and live bytes return to baseline after the workers join. Require the release event and native completion. |
| Cache | Shared and independent seeds reopen from revision 138 with 63 retained IDs. Duplicate creation must fail. On fresh copies test metadata, reused value and new value, verify drafts and reopen revision 139 with 64, 63 and 63 IDs respectively. Delete each copy. |
| Trace | Generate a 32-digit lowercase hex nonce, reject existing and dangling output entries, round-trip a newline-terminated record and reject a missing parent. Exercise legacy and modern Cargo config, ambiguity and preexisting source policy. Preserve the old file on rejection. |
| Stage | Compare recursive contents. Reject existing or missing parents, symlinks and an untracked runner input. Stage a Git index with a nested file and exact lockfile. Discard the scratch tree. |
| Campaign | Record exits 0 and 7 and require verified cleanup for both. Reject a tag, wrong prefix, wrong length, nonhex and uppercase digest before a command. A real native fault run resolves a matching immutable image, completes the fault schedule, retires the container and verifies absence. |
| Follower | Provision, transfer and restore. The rejected transfer still reports local capture but no durable receipt. Reseed in a fresh directory and verify follower contents after a successful transfer. |
| Journal | The operator campaign reopens recovered state in fresh processes and checks the expected journal outcomes. CLI fixtures distinguish success from rejection, including exit status, stderr, empty rejected stdout and output bounds. |
| Session | Send two commands, require separate replies and reap the child. Reject a second line, oversized output, partial EOF, expired deadlines and a closed pipe. A full nonblocking pipe reaches its deadline. In a separate copy inject Interrupted on the first write and require the same replies. |
| Maintenance | Native maintenance commands must identify different processes. The intentional success control under expected pressure requires the specific assertion and exit 101. Actual exhausted copies require fresh verification and successful retry after releasing space. |
| NTFS | Bind the private drive and owner, create and verify probe ownership, exhaust quota, then raise it and sync a cluster. Remove the probe and verify fresh opens and retry. |
| APFS | Install and verify the source and backup, set and sync source permissions and keep original metadata across exchange and cleanup exhaustion. The hosted run also checks busy detach and sync refusal. |
| Month | Bind a local port and exercise the macOS client and Linux server. Check the failed build leaves no verified result and Docker cleanup succeeds. A pinned retry completes 30 days and 432 event rows, exports the server files and verifies cleanup. |
| Rows | Test empty and heterogeneous CSV rows, missing fields, nulls, numbers, quotes, commas, CR and LF. Reject a missing parent. Compare each flushed JSON line to the in-memory rows. A read-only output cannot append a successful row. |
| Copy | Copy a nested library and empty directory. Reject a file at the destination and a symlink in the input. Missing C and Odin consumers restore original bytes and log location. An obstructed restore must report and retain the relocated package without overwriting the obstruction. |
| Ballast | Check zero and 65,537 bytes, including the final partial block. A read-only write fails with EBADF at zero and a Linux null-device sync fails with EINVAL after one byte. Inject Interrupted before writing and retry. Reject NUL, missing paths and wrong owner. Check same-device space and release scratch. |
| Controller | Copy an exact-sized executable with matching digest and mode 0555. Reject oversize, symlink and overwrite. The process fixtures cap output and require timeout cleanup. Native Linux runs stage the image, apply ownership and operation limits, check fresh roots and prove loop and mount retirement. |
| Writeback | The Linux controller validates a held fixture identity, arms the selected fault before releasing it, and checks process reports and media across remount. Exercise failed publication and maintenance barriers, then verify recovered bytes, current and retained state, retry and cleanup. |
| Binding | The binding immediately above the destructure is constructed as a JSON object literal. A failed hash returns before construction. The non-object branch cannot be selected by workload input. |

## Native evidence and scope

The following jobs ran against the parent `f98a300a`. The production
decisions and their ordered inputs are identical across this stack.
Only test code changed in the affected Rust modules. Recheck these
campaigns when their implementations or fixtures change.

* [Linux operator recovery](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49494321677/job/152368394894) and [Windows operator recovery](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49494321677/job/152368395616) use the qualified engine artifact selected in the workflow.
* [Linux quota, inode exhaustion and writeback](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49494321677/job/152368395497) and [Windows maintenance owner quota](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49494321677/job/152368395317) exercise the native controllers. Ordinary Docker tests cover only the unprivileged helpers.
* The [macOS maintenance step](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49494321677/job/152368395290) completed the APFS cases. This records the named step separately from the whole job.

Local runs of `follower-backup-restore`, `faults native` and
`monthly-workload` used the same parent. The Docker build rejected Rust
1.99.1. Rust 1.100.0 completed the workload in 47.65 seconds of scheduled
work. These are operational observations. They do not reset performance
thresholds.

## Source bindings

| Source | SHA-256 |
| --- | --- |
| `fuzz/examples/crdt_seeds.rs` | `45533b55f81d0c9f7b355c19946ba33b11df54576c1cd2b5de625d94444ff807` |
| `fuzz/examples/operations_seeds.rs` | `7990c5f26f154faab8996b7ca0623d83172a862ff03eeb1aa1749918ceeb0932` |
| `fuzz/examples/seed_corpus.rs` | `c69ee07de0f0f87008693a1c7f5380775eb97950db66c7f1d2926918886ed83b` |
| `fuzz/examples/snapshot_seeds.rs` | `4c08993ec89843cc8234d8d042f2fcdfa7108e4bb9ebf4b4ddd63b57e7456e68` |
| `tools/resource-envelope/src/breadth_sustained.rs` | `15f71391ac4aa121ed8c042c19019d6bf85c49e62cf8830e9dfd0da429e62284` |
| `tools/resource-envelope/src/compound.rs` | `8d34a9c2288017ceee1908099c6933e5519228d377c8062952d56af2f7f6e624` |
| `tools/serialization-scale/examples/cache-forks.rs` | `e504d96c0ebc13bdf2ec04547d2934de7844486698585576ee2b6cce6603ff0d` |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/follower_backup.rs` | `27635ce94ecaebc27c6ba86dc3ec6d7ef63761bcaa260300522b734c4dfbc713` |
| `xtask/src/incident_recovery.rs` | `31caed485012a32064b678a8813c2536b8af550f3396bab2cc9acde893397cdb` |
| `xtask/src/interactive.rs` | `e03936f132d64f1765567efc00598e784aadc4aacb71582a69871f3848319208` |
| `xtask/src/maintenance_space.rs` | `402ec5e967227f12fc6e901e393fdedb253bef1bb235b510a94f8948753b43a0` |
| `xtask/src/monthly_workload.rs` | `71ac19554b3062ff652d998987b1581f0ff47b948d26ae267b85b96f5c7e43a2` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/quota_guest.rs` | `82ac24eb28590eb30de368270d622418d0d190e4f2ba1968b9df9c1f3f5565a9` |
| `xtask/src/quota_host.rs` | `a10d5cdb3722771de8b5a4e683b90fdc7e772dd3c13e2a25d8f408999de656c9` |
| `xtask/src/quota_writeback.rs` | `946fba589218567fc275f45e648b8fed8cb87a91ef1dcc3a3bbf071b0fe2d4b4` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db-fuzz::crdt_seeds | fuzz/examples/crdt_seeds.rs:33:51–33:52 | 1054..1055 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::crdt_seeds | fuzz/examples/crdt_seeds.rs:3:5–3:8 | 65..68 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::crdt_seeds | fuzz/examples/crdt_seeds.rs:31:39–31:40 | 964..965 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::crdt_seeds | fuzz/examples/crdt_seeds.rs:32:9–32:12 | 975..978 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:35:14–35:15 | 1001..1002 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:4:5–4:8 | 133..136 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:9:46–9:47 | 291..292 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:11:5–11:8 | 304..307 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:16:10–16:11 | 474..475 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:22:6–22:7 | 613..614 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:23:5–23:8 | 620..623 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:27:10–27:11 | 784..785 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:29:5–29:8 | 797..800 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::operations_seeds | fuzz/examples/operations_seeds.rs:30:9–30:12 | 821..824 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:28:68–28:69 | 1000..1001 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:33:6–33:7 | 1106..1107 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:38:6–38:7 | 1229..1230 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:39:5–39:8 | 1236..1239 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:53:10–53:11 | 1742..1743 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:55:5–55:8 | 1755..1758 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:70:43–70:44 | 2282..2283 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:72:5–72:8 | 2295..2298 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:9:29–9:30 | 295..296 | try_propagation | seed | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:14:5–14:8 | 372..375 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:140:60–140:61 | 3981..3982 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:142:5–142:8 | 3994..3997 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:156:40–156:41 | 4420..4421 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:161:5–161:8 | 4540..4543 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:164:71–164:72 | 4708..4709 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:166:5–166:8 | 4721..4724 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:169:74–169:75 | 4905..4906 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:171:5–171:8 | 4918..4921 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:187:41–187:42 | 5402..5403 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:19:10–19:11 | 588..589 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:20:68–20:69 | 658..659 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:23:55–23:56 | 754..755 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:24:67–24:68 | 823..824 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:25:5–25:8 | 830..833 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::seed_corpus | fuzz/examples/seed_corpus.rs:26:75–26:76 | 924..925 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:32:10–32:11 | 1067..1068 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:38:6–38:7 | 1195..1196 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:39:5–39:8 | 1202..1205 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:63:55–63:56 | 2023..2024 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:6:35–6:36 | 237..238 | try_propagation | seed | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:10:5–10:8 | 319..322 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:11:63–11:64 | 401..402 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:13:5–13:8 | 414..417 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:18:73–18:74 | 691..692 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:20:5–20:8 | 704..707 | for_iteration | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:25:10–25:11 | 883..884 | try_propagation | main | Seeds |
| E | weekend-db-fuzz::snapshot_seeds | fuzz/examples/snapshot_seeds.rs:27:5–27:8 | 896..899 | for_iteration | main | Seeds |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:110:9–110:11 | 3322..3324 | if | wait | Clock |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:261:9–261:11 | 8980..8982 | if | wait_for_arrival | Clock |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:327:9–327:12 | 10655..10658 | for_iteration | pressure | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:330:9–330:12 | 10731..10734 | for_iteration | pressure | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:128:5–128:8 | 3664..3667 | for_iteration | nested | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:263:9–263:12 | 8436..8439 | for_iteration | pressure | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:272:17–272:20 | 8790..8793 | for_iteration | pressure | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:298:9–298:12 | 9630..9633 | for_iteration | pressure | Pressure |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:301:17–301:22 | 9742..9747 | match | pressure | Pressure |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:71:5–71:8 | 1896..1899 | for_iteration | seed | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:73:9–73:12 | 1971..1974 | for_iteration | seed | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:80:5–80:8 | 2227..2230 | for_iteration | seed | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:83:9–83:12 | 2354..2357 | for_iteration | seed | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:88:9–88:11 | 2600..2602 | if | seed | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:213:5–213:8 | 6800..6803 | for_iteration | measure | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:222:28–222:33 | 7094..7099 | match | measure | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:232:25–232:30 | 7519..7524 | match | measure | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:253:5–253:8 | 8486..8489 | for_iteration | measure | Cache |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:263:5–263:7 | 8813..8815 | if | measure | Cache |
| E | xtask::xtask | xtask/src/artifact_trace.rs:388:35–388:36 | 13638..13639 | try_propagation | nonce | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:388:55–388:56 | 13658..13659 | try_propagation | nonce | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:71:5–71:10 | 2307..2312 | match | output_path | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:73:19–73:59 | 2448..2488 | match_guard | output_path | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:81:53–81:54 | 2845..2846 | try_propagation | write_json | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:83:27–83:28 | 2897..2898 | try_propagation | write_json | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:94:31–94:32 | 3265..3266 | try_propagation | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:101:18–101:20 | 3469..3471 | if | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:102:24–102:26 | 3533..3535 | if | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:103:36–103:37 | 3589..3590 | try_propagation | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:107:55–107:56 | 3687..3688 | try_propagation | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:113:51–113:52 | 4066..4067 | try_propagation | vendor_config | Trace |
| E | xtask::xtask | xtask/src/artifact_trace.rs:114:32–114:33 | 4100..4101 | try_propagation | vendor_config | Trace |
| E | xtask::xtask | xtask/src/faults.rs:429:27–429:28 | 14069..14070 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:445:42–445:43 | 14583..14584 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:450:5–450:8 | 14689..14692 | for_iteration | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:450:32–450:33 | 14716..14717 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:454:45–454:46 | 14831..14832 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:469:49–469:50 | 15356..15357 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:470:27–470:28 | 15385..15386 | try_propagation | stage_runner | Stage |
| E | xtask::xtask | xtask/src/faults.rs:64:34–64:35 | 1867..1868 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:69:76–69:77 | 2102..2103 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:69:78–69:79 | 2104..2105 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:70:67–70:68 | 2173..2174 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:74:56–74:57 | 2301..2302 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:77:26–77:27 | 2357..2358 | try_propagation | fresh | Stage |
| E | xtask::xtask | xtask/src/faults.rs:88:23–88:24 | 2704..2705 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:89:5–89:8 | 2711..2714 | for_iteration | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:89:36–89:37 | 2742..2743 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:90:26–90:27 | 2771..2772 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:91:35–91:36 | 2808..2809 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:94:9–94:11 | 2923..2925 | if | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:95:46–95:47 | 2985..2986 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:98:43–98:44 | 3102..3103 | try_propagation | copy_tree | Stage |
| E | xtask::xtask | xtask/src/faults.rs:117:57–117:58 | 3569..3570 | try_propagation | new | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:152:47–152:48 | 4651..4652 | try_propagation | call | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:173:35–173:36 | 5453..5454 | try_propagation | call | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:182:10–182:11 | 5793..5794 | try_propagation | save | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:194:9–195:41 | 6094..6149 | short_circuit_and | image | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:194:9–198:75 | 6094..6272 | short_circuit_and | image | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:198:26–198:74 | 6223..6271 | short_circuit_and | image | Campaign |
| E | xtask::xtask | xtask/src/faults.rs:209:6–209:7 | 6606..6607 | try_propagation | image | Campaign |
| E | xtask::xtask | xtask/src/follower_backup.rs:87:37–87:38 | 1941..1942 | try_propagation | init | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:99:10–99:11 | 2255..2256 | try_propagation | init | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:146:10–146:11 | 3780..3781 | try_propagation | ship | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:153:9–153:11 | 3985..3987 | if | ship | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:160:52–160:53 | 4253..4254 | try_propagation | ship | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:165:80–165:81 | 4490..4491 | try_propagation | ship | Follower |
| E | xtask::xtask | xtask/src/follower_backup.rs:185:10–185:11 | 5184..5185 | try_propagation | ship | Follower |
| E | xtask::xtask | xtask/src/incident_recovery.rs:290:91–290:92 | 10392..10393 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:304:11–304:12 | 10860..10861 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:305:49–305:50 | 10911..10912 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:306:47–306:48 | 10960..10961 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:311:9–311:12 | 11231..11234 | for_iteration | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:319:14–319:15 | 11580..11581 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:321:66–321:67 | 11716..11717 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:326:14–326:15 | 11876..11877 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:331:14–331:15 | 12031..12032 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:333:79–333:80 | 12122..12123 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:334:43–334:44 | 12167..12168 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:351:11–351:12 | 12850..12851 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:352:40–352:41 | 12892..12893 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:356:41–356:42 | 13167..13168 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:357:57–357:58 | 13226..13227 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:403:10–403:11 | 14808..14809 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:404:38–404:39 | 14848..14849 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:405:54–405:55 | 14904..14905 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:445:10–445:11 | 16228..16229 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:446:46–446:47 | 16276..16277 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:447:44–447:45 | 16322..16323 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:448:9–448:12 | 16333..16336 | for_iteration | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:449:37–449:38 | 16403..16404 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:456:32–456:33 | 16893..16894 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:91:22–91:24 | 2484..2486 | if | command | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:95:10–95:11 | 2625..2626 | try_propagation | command | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:96:9–96:11 | 2636..2638 | if | command | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:240:43–240:44 | 8609..8610 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:244:76–244:77 | 8769..8770 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:250:83–250:84 | 9076..9077 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:255:10–255:11 | 9209..9210 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/incident_recovery.rs:271:14–271:15 | 9752..9753 | try_propagation | journals | Journal |
| E | xtask::xtask | xtask/src/interactive.rs:38:84–38:85 | 1248..1249 | try_propagation | start | Session |
| E | xtask::xtask | xtask/src/interactive.rs:58:24–58:29 | 1891..1896 | match | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:59:67–59:68 | 1990..1991 | try_propagation | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:60:31–60:70 | 2023..2062 | match_guard | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:63:13–63:15 | 2152..2154 | if | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:63:16–63:19 | 2155..2158 | pattern_test | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:66:66–66:67 | 2428..2429 | try_propagation | line_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:83:9–83:14 | 3115..3120 | while | send_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:85:13–85:18 | 3230..3235 | match | send_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:88:31–88:73 | 3411..3453 | match_guard | send_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:89:31–89:72 | 3497..3538 | match_guard | send_until | Session |
| E | xtask::xtask | xtask/src/interactive.rs:98:40–98:41 | 3815..3816 | try_propagation | command | Session |
| E | xtask::xtask | xtask/src/interactive.rs:31:39–31:40 | 873..874 | try_propagation | start | Session |
| E | xtask::xtask | xtask/src/interactive.rs:32:50–32:51 | 925..926 | try_propagation | start | Session |
| E | xtask::xtask | xtask/src/maintenance_space.rs:364:14–364:15 | 11371..11372 | try_propagation | create_probe | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:369:38–369:39 | 11582..11583 | try_propagation | create_probe | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:383:45–383:46 | 11951..11952 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:384:78–384:79 | 12031..12032 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:394:60–394:61 | 12478..12479 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:397:66–397:67 | 12586..12587 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:398:13–398:16 | 12601..12604 | for_iteration | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:409:18–409:19 | 13020..13021 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:410:39–410:40 | 13061..13062 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:415:93–415:94 | 13295..13296 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:416:69–416:70 | 13366..13367 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:417:73–417:74 | 13441..13442 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:418:73–418:74 | 13516..13517 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:419:78–419:79 | 13596..13597 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:420:87–420:88 | 13685..13686 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:421:44–421:45 | 13731..13732 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:426:35–426:36 | 13917..13918 | try_propagation | setup | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:471:83–471:84 | 15553..15554 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:472:94–472:95 | 15649..15650 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:473:72–473:73 | 15723..15724 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:474:54–474:55 | 15779..15780 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:475:28–475:29 | 15809..15810 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:481:35–481:36 | 16022..16023 | try_propagation | raise | NTFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:687:93–687:94 | 24124..24125 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:688:91–688:92 | 24217..24218 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:689:51–689:52 | 24270..24271 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:690:72–690:73 | 24344..24345 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:691:32–691:33 | 24378..24379 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:692:52–692:53 | 24432..24433 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:694:81–694:82 | 24543..24544 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:695:81–695:82 | 24626..24627 | try_propagation | install | APFS |
| E | xtask::xtask | xtask/src/maintenance_space.rs:221:14–221:15 | 6884..6885 | try_propagation | command | Maintenance |
| E | xtask::xtask | xtask/src/maintenance_space.rs:222:63–222:64 | 6949..6950 | try_propagation | command | Maintenance |
| E | xtask::xtask | xtask/src/maintenance_space.rs:228:62–228:63 | 7154..7155 | try_propagation | command | Maintenance |
| E | xtask::xtask | xtask/src/maintenance_space.rs:236:13–236:15 | 7401..7403 | if | command | Maintenance |
| E | xtask::xtask | xtask/src/maintenance_space.rs:237:91–237:92 | 7509..7510 | try_propagation | command | Maintenance |
| E | xtask::xtask | xtask/src/maintenance_space.rs:308:14–308:15 | 9758..9759 | try_propagation | tool | NTFS |
| E | xtask::xtask | xtask/src/monthly_workload.rs:354:55–354:56 | 13341..13342 | try_propagation | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:362:6–362:7 | 13507..13508 | try_propagation | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:363:5–363:8 | 13514..13517 | for_iteration | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:365:9–365:12 | 13578..13581 | for_iteration | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:367:27–367:32 | 13667..13672 | match | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:372:26–372:28 | 13862..13864 | if | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:378:50–378:51 | 14092..14093 | try_propagation | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:380:19–380:20 | 14119..14120 | try_propagation | write_csv | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:440:13–440:14 | 16288..16289 | try_propagation | workload | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:444:75–444:76 | 16474..16475 | try_propagation | workload | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:448:12–448:13 | 16545..16546 | try_propagation | workload | Month |
| I | xtask::xtask | xtask/src/monthly_workload.rs:453:5–453:8 | 16814..16817 | let_else | workload | Binding |
| E | xtask::xtask | xtask/src/monthly_workload.rs:458:63–458:64 | 17071..17072 | try_propagation | workload | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:459:54–459:55 | 17127..17128 | try_propagation | workload | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:460:26–460:27 | 17155..17156 | try_propagation | workload | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:478:6–478:7 | 17561..17562 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:61:40–61:41 | 1785..1786 | try_propagation | free_port | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:489:62–489:63 | 17978..17979 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:61:54–61:55 | 1799..1800 | try_propagation | free_port | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:492:13–492:14 | 18127..18128 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:499:10–499:11 | 18317..18318 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:529:55–529:56 | 19183..19184 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:551:52–551:53 | 19807..19808 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:557:10–557:11 | 19981..19982 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:563:10–563:11 | 20149..20150 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:579:10–579:11 | 20530..20531 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:595:10–595:11 | 20973..20974 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:599:55–599:56 | 21113..21114 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:608:10–608:11 | 21562..21563 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:615:14–615:15 | 21784..21785 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:616:21–616:22 | 21806..21807 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:621:38–621:39 | 21988..21989 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:648:18–648:19 | 22939..22940 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:649:13–649:14 | 22954..22955 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:662:12–662:13 | 23270..23271 | try_propagation | docker | Month |
| E | xtask::xtask | xtask/src/monthly_workload.rs:196:54–196:55 | 6567..6568 | try_propagation | save | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:197:37–197:38 | 6606..6607 | try_propagation | save | Rows |
| E | xtask::xtask | xtask/src/monthly_workload.rs:198:28–198:29 | 6636..6637 | try_propagation | save | Rows |
| E | xtask::xtask | xtask/src/package.rs:510:36–510:37 | 19105..19106 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:511:5–511:8 | 19112..19115 | for_iteration | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:511:38–511:39 | 19145..19146 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:512:26–512:27 | 19174..19175 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:513:35–513:36 | 19211..19212 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:515:9–515:11 | 19285..19287 | if | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:516:75–516:76 | 19376..19377 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:518:72–518:73 | 19467..19468 | try_propagation | copy_tree | Copy |
| E | xtask::xtask | xtask/src/package.rs:542:58–542:59 | 20025..20026 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:544:6–544:7 | 20054..20055 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:546:35–546:36 | 20143..20144 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:553:9–553:12 | 20349..20352 | for_iteration | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:554:72–554:73 | 20445..20446 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:556:13–556:15 | 20511..20513 | if | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:561:19–561:20 | 20755..20756 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:563:49–563:50 | 20827..20828 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:568:5–568:7 | 20948..20950 | if | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:568:8–568:11 | 20951..20954 | pattern_test | relocate | Copy |
| E | xtask::xtask | xtask/src/package.rs:576:20–576:21 | 21224..21225 | try_propagation | relocate | Copy |
| E | xtask::xtask | xtask/src/quota_guest.rs:97:5–97:10 | 2859..2864 | while | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:99:9–99:14 | 2967..2972 | match | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:104:23–104:61 | 3162..3200 | match_guard | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:108:73–108:74 | 3367..3368 | try_propagation | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:112:9–112:11 | 3423..3425 | if | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:112:12–112:15 | 3426..3429 | pattern_test | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:115:68–115:69 | 3573..3574 | try_propagation | fill | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:122:64–122:65 | 3749..3750 | try_propagation | statvfs | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:133:29–133:30 | 4183..4184 | try_propagation | space | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:138:44–138:45 | 4367..4368 | try_propagation | space | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:139:43–139:44 | 4412..4413 | try_propagation | space | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:140:44–140:45 | 4458..4459 | try_propagation | space | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:147:42–147:43 | 4610..4611 | try_propagation | inode_ballast | Ballast |
| E | xtask::xtask | xtask/src/quota_guest.rs:149:42–149:43 | 4685..4686 | try_propagation | inode_ballast | Ballast |
| E | xtask::xtask | xtask/src/quota_host.rs:359:9–359:11 | 11514..11516 | if | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:369:9–369:11 | 11817..11819 | if | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:369:12–369:15 | 11820..11823 | pattern_test | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:382:41–382:42 | 12244..12245 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:388:56–388:57 | 12429..12430 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:389:58–389:59 | 12500..12501 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:392:36–392:37 | 12583..12584 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:409:22–409:27 | 13261..13266 | match | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:423:9–423:11 | 13758..13760 | if | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:424:26–424:27 | 13797..13798 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:426:73–426:74 | 13882..13883 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:439:47–439:48 | 14388..14389 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:440:47–440:48 | 14437..14438 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:441:63–441:64 | 14502..14503 | try_propagation | command | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:630:47–630:48 | 20694..20695 | try_propagation | private_directory | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:631:38–631:39 | 20734..20735 | try_propagation | private_directory | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:778:38–778:39 | 25583..25584 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:779:27–779:28 | 25612..25613 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:783:20–783:21 | 25729..25730 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:789:18–789:19 | 25897..25898 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:790:72–790:73 | 25971..25972 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:796:63–796:64 | 26159..26160 | try_propagation | copy_executable | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1100:72–1100:73 | 38153..38154 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1101:49–1101:50 | 38204..38205 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1102:69–1102:70 | 38275..38276 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1107:49–1107:50 | 38563..38564 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1110:71–1110:72 | 38684..38685 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1121:73–1121:74 | 39217..39218 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:1122:71–1122:72 | 39290..39291 | try_propagation | seed | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:279:57–279:58 | 9033..9034 | try_propagation | create | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:288:36–288:37 | 9310..9311 | try_propagation | prepare | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:294:31–294:32 | 9505..9506 | try_propagation | prepare | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:295:35–295:36 | 9542..9543 | try_propagation | prepare | Controller |
| E | xtask::xtask | xtask/src/quota_host.rs:297:28–297:29 | 9634..9635 | try_propagation | prepare | Controller |
| E | xtask::xtask | xtask/src/quota_writeback.rs:332:42–332:43 | 10739..10740 | try_propagation | medium | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:333:86–333:87 | 10833..10834 | try_propagation | medium | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:334:52–334:53 | 10887..10888 | try_propagation | medium | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:346:58–346:59 | 11372..11373 | try_propagation | new | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:355:37–355:38 | 11707..11708 | try_propagation | new | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:43:71–43:72 | 1399..1400 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:43:80–43:81 | 1408..1409 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:52:30–52:31 | 1788..1789 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:53:33–53:34 | 1823..1824 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:58:29–58:30 | 1932..1933 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:59:85–59:86 | 2019..2020 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:62:51–62:52 | 2128..2129 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:67:48–67:49 | 2278..2279 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:81:91–81:92 | 2731..2732 | try_propagation | held_fixture | Writeback |
| E | xtask::xtask | xtask/src/quota_writeback.rs:841:66–841:67 | 28392..28393 | try_propagation | prepare | Writeback |
