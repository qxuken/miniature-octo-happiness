# Constrained tooling decisions

Each I row is a reviewed source invariant. The
[domain audit](../../tools/decision-inventory/tests/trace/domains.rs)
checks the indicated source bytes, host and full set of feasible event codes
separately in each profile. It removes each feasible event and adds each
excluded event as negative controls. A change to the input contract, source
digest or observed domain requires review. The classifier must still report
missing abstract evidence for each site. These rows earn no mutation,
independence or compiler coverage credit.

### Bounded inputs

- **crash-mode, chunk-width**. A byte modulo five is in 0 through 4.
  The recovery prefix length is four times a two-bit count. A successful
  split therefore has no remainder when grouped by four.
- **image-mode, value-mode**. Image modes above nine leave through the patch
  path before dispatch. Masking an operation by seven gives eight values.
  For each guarded list operation 4 through 7 there is an unguarded arm
  handling an invalid index.
- **snapshot-mode**. The enclosing check admits modes 3 and 4 only.
  The six alternatives cover both Boolean flags in both modes, including
  the combined duplicate arm.
- **quota-mode, space-mode**. Quota accepts only its named commands, with
  media returning before the second dispatch. The two maintenance allowlists
  admit only the quota, capacity, writeback and NTFS labels handled by
  the errno dispatch. The private harness exercises both sets of labels.
- **second-fault, valid-op**. The nine fault labels consume 0 through 8.
  Trace validation restricts the immutable opcode to 1 through 13 before
  interpretation. The second arm consumes 2 through 6.
- **schema-version, age-unit**. The descriptor rejects versions outside
  1 through 3. Migration to version 3 rejects newer records and skips
  version 3. Versions 1 and 2 always decode to years.
- **live-barrier, fault-campaign**. The enclosing guard already matched
  Writeback with live scratch on the same value. The Windows fault block
  explicitly excludes State before matching the unchanged campaign.

### Correlation and traversal

- **file-2 through file-6**. The selector lookup uses the exact file as
  part of its key. Only the same file can reach the equality test. Empty
  or non-string selector file paths have no matching source entry. The five
  nested conjunctions share this constraint. **unique-history** returns
  a singleton only for an unambiguous row and an empty vector otherwise.
  Multiple references cause separate invocations.
- **exit-if, exit-or**. Zero and nonzero tests read the same exit code.
  Of sixteen assignments, eight respect complementation, producing four
  distinct short-circuit traces. **file-present** reads the same immutable
  Boolean twice. Requiring equality leaves 1,024 assignments and fourteen
  traces. The audit enumerates the constrained assignments directly.
- **parent-component, current-component**. The missing path list receives
  only successful file_name results, which are normal components. Parent
  components yield no name and current components are normalized away.
- **skipped-directory**. The recursive walk compares normalized relative
  names at each level. An exact skip prevents descent. A later child
  therefore cannot start with that skipped name and a separator.
- **non-nested**. Root candidates are direct children of target. Every
  other candidate is a target directory beside a tracked manifest.
  Containment would put that manifest under the outer candidate, which
  rejects before the filter. Equality short-circuits the prefix test.
- **unix-worker, stage-worker**. Both consume rows from scheduled in
  capture.rs, which rejects unrecognized host labels. The Unix collection
  branch has already dispatched Windows separately.

### macOS observations

- **detach-exit**. Seven delays and a final sentinel allow repeats on busy.
  The sentinel always returns success or an error. The iterator can never
  be polled for exhaustion.
- **maintenance-profile**. The two platform constants select Ntfs or Apfs.
  Owner quota is a separate option. The private macOS fixture supplies
  both constants, never the parameterized quota variant at this dispatch.

The quota oracle requires Linux observations. The two macOS-only observations
are checked on macOS. The remaining fixture domains are checked on both.
Controller transcripts cannot qualify an untested filesystem or OS.

| Source | SHA-256 |
| --- | --- |
| `examples/support/users.rs` | `9bc8d09ec23c475bc641abc059a54b6c8a211b9fd1b05fbbe3d8ef0c1b87871d` |
| `fuzz/src/crash.rs` | `566728dab74379be3583338901a6af39cd90b566fbef7645ddb900f6316bdd51` |
| `fuzz/src/image.rs` | `63de519f564af89680e12d47201bc4696b1002f7ef8a5147f5a97146890f3884` |
| `fuzz/src/snapshot.rs` | `5494ffef0ccb1a202a2b7f0874d38844742d06e2f38a6a95d6819892498b6969` |
| `fuzz/src/values.rs` | `b3330f3d996c0f2bd5932c11e169195a5e19258915bfda8f08b97352b4ce896c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `tools/quota/fixture.rs` | `04758e5f7ba804c3348f9f6602d51679dd348d52e2c1edc9a66bf42f5de958aa` |
| `tools/resource-envelope/src/resilience.rs` | `9968790397356be1f0c0f79136abf65de9bbd89983eb57165605372cbfc28b50` |
| `tools/resource-envelope/src/space.rs` | `f30a72044aa4a9aa98ca0c17e49b416bfdfc011e6b34f5f9c414bd11749b9da5` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/macos_volume.rs` | `560c40edb20337480643a256bbcf0f863bc4ad3e9f7e2309f4d23314a1212673` |
| `xtask/src/maintenance_space.rs` | `402ec5e967227f12fc6e901e393fdedb253bef1bb235b510a94f8948753b43a0` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/quota_oracle.rs` | `2e2be7f19cfd404eabe99e716a53f5eb97558b68431da95f1ba29b4ecc5c9bf9` |
| `xtask/src/r1_plan/qualify/dispatch/capture.rs` | `ce77eafbe81ce2c8d0645a7ab25e9529bb738b4555ee15790d338041707cfcf0` |
| `xtask/src/r1_plan/qualify/dispatch/unix.rs` | `52fb4930781ba67ea34c2e9aca307607391f52b30d8cc2ab9264513eb4ba04d2` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/replica_progress.rs` | `184723772990029a7a74f958a5306be17974654390127df6587be2b688422df8` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |
| `xtask/src/windows_trace.rs` | `4f34977a84b584686fd4182f4bac0e59a1aadcd9fba7419d991cf9214e7770d2` |

| Status | Target | Position | Bytes | Kind | Owner | Domain |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:82:26–82:31 | 2058..2063 | match | fault_for | crash-mode |
| I | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:271:5–271:8 | 9207..9210 | let_else | commit_crash | chunk-width |
| I | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:107:20–107:25 | 3523..3528 | match | open_structured_image | image-mode |
| I | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:278:32–278:37 | 8939..8944 | match | snapshot_install_schedule | snapshot-mode |
| I | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/values.rs:71:9–71:14 | 2418..2423 | match | value_ops | value-mode |
| I | weekend-db::native_quota | tools/quota/fixture.rs:257:24–257:29 | 9477..9482 | match | run | quota-mode |
| I | weekend-db::typed | examples/support/users.rs:54:5–54:10 | 1525..1530 | match | descriptor | schema-version |
| I | weekend-db::typed | examples/support/users.rs:463:21–463:24 | 15455..15458 | let_else | migrate | age-unit |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:594:17–595:58 | 22429..22513 | short_circuit_and | reconcile | file-2 |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:594:17–596:48 | 22429..22561 | short_circuit_and | reconcile | file-3 |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:594:17–597:46 | 22429..22607 | short_circuit_and | reconcile | file-4 |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:594:17–599:95 | 22429..22736 | short_circuit_and | reconcile | file-5 |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:594:17–607:41 | 22429..23068 | short_circuit_and | reconcile | file-6 |
| I | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:705:13–705:16 | 27769..27772 | for_iteration | reconcile | unique-history |
| I | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:431:33–431:38 | 16200..16205 | match | recovery | second-fault |
| I | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/space.rs:245:25–245:30 | 9097..9102 | match | run | space-mode |
| I | xtask::xtask | xtask/src/clean.rs:79:30–79:65 | 2529..2564 | short_circuit_and | plan | non-nested |
| I | xtask::xtask | xtask/src/macos_volume.rs:27:5–27:8 | 755..758 | for_iteration | retry_detach | detach-exit |
| I | xtask::xtask | xtask/src/maintenance_space.rs:1327:29–1327:34 | 49488..49493 | match | run | maintenance-profile |
| I | xtask::xtask | xtask/src/notices.rs:33:9–33:11 | 1106..1108 | if | resolve | parent-component |
| I | xtask::xtask | xtask/src/notices.rs:35:16–35:18 | 1165..1167 | if | resolve | current-component |
| I | xtask::xtask | xtask/src/quota_oracle.rs:246:13–246:16 | 9039..9042 | let_else | maintenance | live-barrier |
| I | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:183:30–183:35 | 5569..5574 | match | collect | unix-worker |
| I | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:134:23–134:28 | 4406..4411 | match | stage | stage-worker |
| I | xtask::xtask | xtask/src/replica_progress.rs:684:9–684:11 | 21688..21690 | if | run_cli | exit-if |
| I | xtask::xtask | xtask/src/replica_progress.rs:684:12–685:99 | 21691..21820 | short_circuit_or | run_cli | exit-or |
| I | xtask::xtask | xtask/src/replica_progress.rs:292:9–301:70 | 8711..9215 | short_circuit_and | valid | file-present |
| I | xtask::xtask | xtask/src/support.rs:387:30–387:78 | 12765..12813 | short_circuit_or | qualification_inventory::walk | skipped-directory |
| I | xtask::xtask | xtask/src/trace_model.rs:110:13–110:18 | 3694..3699 | match | expected | valid-op |
| I | xtask::xtask | xtask/src/windows_trace.rs:873:28–873:33 | 30254..30259 | match | native | fault-campaign |
