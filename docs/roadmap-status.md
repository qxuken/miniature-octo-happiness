# Production qualification status

The [v2 paged reader](paged-reads.md) supports existing files. The [v3 packed directory](packed-directory.md) adds on-disk copy-on-write and independently stored small values. With a 64 MiB engine budget, macOS/APFS and Linux/ext4 both reopened and verified two million-row snapshots after a one-key replacement appended 16 KiB. The subsequent [format 4 capacity and migration](storage-capacity.md) checkpoint covers migration, externally stored blobs, larger files and follower recovery.

Release scope includes the local store, typed Rust, snapshot replication,
CRDT peers and coordinator, as requested on 2026-11-09. The project uses
`MIT OR Apache-2.0`. Cargo packages stay private with `publish = false`.
After [PR #112](https://github.com/qxuken/miniature-octo-happiness/pull/112) merged, [PR #113](https://github.com/qxuken/miniature-octo-happiness/pull/113) continued storage propagation qualification. [PR #114](https://github.com/qxuken/miniature-octo-happiness/pull/114) merged with runtime and capacity qualification. [PR #115](https://github.com/qxuken/miniature-octo-happiness/pull/115) merged into main at `70e3c832` with [124 replayed shard receipts](remaining-roadmap.md#hosted-mutation-receipts-at-20d26b0) and the proof transfer checks. The [remaining-work handoff](remaining-roadmap.md#follow-up-implementation-and-qualification) tracks the seven release gates.

The [same-source parent runs](coverage-executables.md#benchmark-and-file-worker-parents-at-31d9322) measured 59 of 68 executables on Docker Linux arm64 and 58 on macOS arm64. Nine were unqualified on both hosts at that revision. The [targeted macro replay](coverage-executables.md#macro-expansion-parents-at-5560c6d) subsequently measured the expansion parent on both hosts. [Generated-code controls](coverage-executables.md#generated-record-and-resolution-controls-at-2ce9573) caught 17 mutations per host and profile. [Compiler replay](coverage-executables.md#downstream-compiler-diagnostics-at-e67d738) verified 24 downstream diagnostics per host. The Linux-only suite accounts for the parent-count difference. The [Rust verifier](coverage-executables.md#rust-replay-at-736fd9c) reproduced all 68 Linux and 67 macOS exports after local restoration. [Frozen plans](qualification-automation.md#freeze-and-verify-a-plan) are available. [Resumable local R1 execution and audit](qualification-automation.md#run-and-audit-local-r1-jobs) cover macOS and Linux. [Unix mutation receipts](qualification-automation.md#replay-two-archived-unix-workers) and [native coverage comparisons](coverage-executables.md#compare-two-full-native-replays) now have separate checks. [Direct CLI replay](coverage-executables.md#direct-cli-replay-at-79aab53) measured 41 child profiles per host in a separate targeted campaign. [Tooling reports](coverage-executables.md#separate-xtask-reports-at-85036e2) cover the three xtask parents separately. [Commands and supervision replay](coverage-executables.md#supervision-children-at-c84c776) verified 27 xtask launches per host. [Windows coordinator replay](remaining-roadmap.md#windows-coordinator-replay-at-fcfa926) now checks both hosted profiles. [Windows publication replay](remaining-roadmap.md#windows-publication-replay-at-21217a8) checks both path errors. The [scheduled bundle verifier](qualification-automation.md#verify-one-scheduled-bundle) now checks these inputs against one frozen plan. Combined candidate acceptance remains open.

The [continuous maintenance trials](compound-resource-envelope.md#continuous-arrivals-through-offline-compaction-at-c56b4ab) kept arrival deadlines across eight offline compactions. All 36 trials replayed. At 75 edits/s every configuration accumulated a backlog. At 37.5 edits/s, batches of two and four cleared all edits within the arrival window on both hosts.

The [application batching comparison](compound-resource-envelope.md#application-transaction-batching-at-27f5d34) measured per-edit response including time to fill each transaction. Two edits per transaction performed best at the higher macOS rate. Single edits performed best at the lower macOS rate and both Docker Linux rates.

The [R3 writer rate sweep](compound-resource-envelope.md#writer-queue-and-flush-attribution-at-22f8911) verified 22 runs and all 64 retained views per final image. At 187.5 offered writes/s, the median macOS run reached 286.201 ms response p99. File syncs dominated serialized publication in the separate timing build. The production engine retains all three barriers.

The R1 source ledger has **zero open runtime and driver records** across 4,036 runtime and 333 driver decisions. The remaining [7,760 open records](remaining-roadmap.md#downstream-compiler-diagnostics-at-e67d738) concern tooling, including 5,732 in the xtask binary target. [Mutation verdict evidence](remaining-roadmap.md#mutation-verdict-streams-at-0afecc9) · [Final driver evidence](remaining-roadmap.md#worker-errors-and-receipts-at-3a4c97c). Compiler-wide MC/DC remains unmeasured. [Native Windows evidence](decisions/native-logical-publication.md#windows-publication-mutation-qualification) · [Deferred prefix decision pairs](remaining-roadmap.md#deferred-prefix-selection-at-e528b40) · [Fuzz campaign verdict checks](remaining-roadmap.md#consistent-live-and-restored-fuzz-verdicts-at-5435075)

The [immutable `e2d2268` qualification](candidate-qualification-e2d2268.md) records package, CI/sanitizer, fuzz and benchmark evidence at that source. The [`7ec2cb5` rehearsal](candidate-qualification-7ec2cb5.md) records its own recovery and distributed workloads.
The project name is provisional. Baseline `1e883c8` checkpoints the prior
decision tests and first four fuzz targets.

## Native Windows storage-capacity qualification

At `874acdb`, the storage-capacity suite passed on Linux, macOS and Windows. The Windows job completed in 26m50s with a 64 MiB reader budget. Peak bytes below count engine allocations. [Qualification run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46188414134) · [Windows measurements](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46188414134/job/141113440827)

| Windows workload | Open | Full check | Peak reader bytes | Other measurements |
| --- | ---: | ---: | ---: | --- |
| 1,000,000 packed keys | 274.846 ms after edit | 276.789 ms | 4,416,144 | Fill 18.428 s. Point lookup p50/p95 8.2/17.5 µs. One edit appended 16,384 bytes in 16.772 ms. Scans of both current and retained snapshots took 501.021 ms combined. |
| Dense 4,328,767,488-byte file | 18.132 ms | 3.633 s | 1,068,085 | Fill 403.869 s. |
| 1,014,595,584-byte primary | 4.460 ms | 869.445 ms | 207,776 | The end-to-end workload took 261.994 s, including shipping, durable follower acknowledgment, backup and restore. |

Across 50 fresh processes reading the warm 1,014,595,584-byte fixture, p50/p95 was 4.598/4.871 ms for open, 1.166/1.215 ms for a 1 MiB point lookup and 857.235/874.306 ms for full check. Peak reader allocation was 1,060,597 bytes.

The [R3 fresh-open and cache fork checkpoint](serialization-cache-forks.md)
checks 96 native publications on shared and independent near-cap graphs
using macOS/APFS and Docker Linux/ext4. All 12 cross-platform replays
reproduce exact files from identical seeds and reopen revision 139 with
every retained root. The run measures fresh-process open and publication
latency plus core heap and process RSS. Sustained deployment evidence
and service budget approval remain open.

The [Linux-primary snapshot rehearsal](live-replication-month.md#linux-primary-and-macos-follower-at-9f942db)
passes the 30-day schedule against the native macOS follower. Fresh restores
verify all 31 retained views on APFS and ext4. After follower restart and
duplicate delivery, both polls report revision 93 with the same digest and
all durable files match their original bytes.

The [arm64 delivery checkpoint](delivery-checkpoint-1f3f42a.md) qualifies
all four package masks on macOS and Docker Linux at `1f3f42a`. Fresh
extraction verifies the package manifests, optimized 134-cell traces and
all 24 restored C, C++ and Odin consumer runs. PR #82 also passes
28 checks at its previous head `9e5ebee`, with the release-only
compatibility job skipped.

The [later compatibility checkpoint](compatibility-1f3f42a.md) passes
storage, typed migration, snapshot wire, snapshot CLI and Study CLI on
macOS and Docker Linux at `1f3f42a`. The Study guard admits the exact audited
test-only source change, with twelve mutation detections across both hosts
and profiles. Stable replay passes 55 cases in each profile on both hosts.

The [extended ASan campaign](fuzz-qualification-1f3f42a.md) completed
1,425,865 executions across all 22 targets at `1f3f42a`. Fresh extraction
reproduces the verifier's source and actual completion counts.

The [four-platform delivery report](delivery-checkpoint-2596c57.md)
verifies all sixteen package profiles on tested merge `2596c57`.
Two restored verifiers reproduce the package, benchmark and bounded
fuzz results. The original hosted x64 recovery artifacts are bound to
the exact delivered libraries.

The [December 12 dependency audit](remaining-roadmap.md#locked-dependencies-and-registry-status-at-6efaba1) checked all 14 lockfiles against 1,641 advisories. Updating three yanked Serde packages in four lockfiles cleared all warnings. The captured registry metadata also verifies the checksums and yank status of all 141 distinct registry packages. Final candidate distribution review, owner approval and evidence custody remain open.

The [R2 operational refresh](r2-qualification.md) uses engine `6b657e5` for fresh
Mac/Linux operator, offline StudyProgress and live snapshot-month rehearsals.
All scoped local workloads pass, including preserved retained roots, exact
receipts, six paired restarts, stable repeat sync and four reconciled snapshot
replies. The corrected three-platform operator gate passes, including 41
native Windows outcomes and the source-protection/exclusive-lease controls.
The macOS harness additionally verifies bounded normal retirement of a busy
owned APFS image and the original namespace ENOSPC/reopen/retry scenario.
R2 remains open for delivered-artifact qualification of pending-intent/coordinator
restoration, plus deployment/handoff profiles. The follow-up
[pending-pair matrix](coordinator-pending-restore.md) now covers four unresolved
intent captures, a second lost reply and fresh current/retained readers.
Frozen `4cc2678` passes debug/release on macOS/APFS and Docker Linux/ext4,
with a passing Windows test cross-check. PR #4 head `7df2dc2` then passes all
19 hosted checks, including the matrix in both profiles on native Windows.
The [source-package controller](coordinator-artifact-recovery.md) next reuses
those exact recovery observations against relocated private artifacts.
Frozen `f2e4d35` passes all eight schedule/profile combinations on macOS/APFS
and Docker Linux/ext4; complete package/source inventories and retained
executables are audited. Review fixes reject unexpected stderr and restrict
evidence before its first write. Native Windows source-package/ACL execution
and operator/deployment handoff remain required at that local checkpoint.
PR #5 head `2bc8e79` subsequently passes all 22 checks: native Windows private
creation and source-package recovery, all three post-download package runs,
workspace ASan/TSan (765 passing tests/seven ignores each) and bounded fuzzing.
The [hosted artifact audit](coordinator-artifact-recovery.md#hosted-verification-at-pr-5)
records complete inventories, original archive digests and the separate
Windows controller scope. The [two-writer handoff](coordinator-operator-handoff.md)
now adds a complete assigned-slot checkpoint, stale/mixed-set and old-credential
rejections, continued writes and a fresh raw-row observer. Frozen controller
`f5287e6` passes all 85 outcomes in both selected-CLI profiles on macOS/APFS
and Docker Linux/ext4. The audit checks all 286 payloads and 336 source inputs
per run; all owned Docker resources are retired. The complete macOS xtask suite
passes 237 tests/two explicit ignores per profile, with strict Clippy on both
hosts and passing Windows cross-checks. PR #6 head `3de695f` subsequently
passes all 22 checks, including six native handoff rehearsals (debug/release
selected CLIs on macOS, Linux and Windows), plus workspace ASan/TSan with
766 tests/seven ignores each. The [hosted audit](coordinator-operator-handoff.md#hosted-native-follow-up-at-pr-6)
checks all six inventories and keeps Windows's 33-input scope separate from
Unix's 336. Actual deployment/account/owner handoff remains open.
PR #3 passes all 19 checks at
`952b5c3`, with successful native macOS and TSan retries after runner-capacity
cancellations. This is not a final
release or a replacement for the immutable artifact qualification.

The [R1 refresh after merged main](r1-qualification.md) adds current source and
reference pins, explicit runtime/driver/tooling scopes, conservative historical
row reuse, admin export pairs and repeatable typed/CRDT/snapshot caller controls.
Mac and Docker Linux pass the recorded debug/release suites and the named mutant
outcomes. PR #2's final head passes all 16 checks, including native Windows and
TSan. R1 remains open for the explicit per-record G queue, generated/compiler
MC/DC and further individual pairs; this does not replace the prior candidate
artifact qualification.
The first hosted R1 run exposed a Windows-only mutation-command compile error.
The caller correction and host regression pass local Windows cross-checks on
Rust 1.99.0/1.99.1 and the hosted Windows RNG/owner-quota checks. The minimum-Rust
rerun then exposed overlapping coordinator storage fixtures and real socket
deadlines; the corrected fixture passes native Windows in both profiles, as
recorded in the R1 report. Each hosted result retains its exact source.

All legacy protocol, native coordinator CLI, service, stop and shared
listener source records have dispositions. The latest `6855f58` audit
passed 166 tests on macOS and 167 on Docker Linux/ext4 per profile, with
all 12 controls detected. That audit left 76 runtime gaps in
shared TLS and Windows storage, plus 7,441 tooling gaps. Native Windows
execution for this source and the compiler and delegated coverage
obligations remain open. Earlier lifecycle and legacy coordinator tests
passed on the Windows minimum-Rust lane at `908f3c5`.
[Platform stop and readiness qualification](decisions/coordinator-platform-signals-current.md)
and [hosted follow-up](decisions/coordinator-client-io-current.md#hosted-windows-evidence-for-earlier-batches).

At `c6869a2`, shared TLS credential failure paths have directed evidence
in both binaries and the live-month example. macOS passed 175 tests and
Docker Linux/ext4 passed 176 in each profile, with all 54 named mutations
caught on both platforms. Ten Windows x64 test executables linked per
profile. Native execution remains pending. The queue has 58 runtime and
7,423 tooling gaps.
[Credential I/O qualification](decisions/shared-tls-credential-io-current.md)

At `0fe8b54`, both TLS endpoint roles have directed handshake and first
transport-error evidence in all three targets. Each profile passed 181
tests on macOS and 182 on Docker Linux/ext4 and detected all 30 named
mutations on both platforms. Ten Windows x64 test executables linked per
profile. Native execution remains pending. That audit left 38
runtime and 7,413 tooling gaps.
[Handshake admission qualification](decisions/shared-tls-handshake-current.md)

At `0cd752b`, Rustls setup, both session roles and socket timeout setup have
directed source evidence. Each profile passed 196 tests on macOS and 197
on Docker Linux/ext4 and caught all 46 named mutations on both platforms.
Ten Windows x64 test executables linked per profile. Native execution
remains pending. The audit leaves 18 runtime gaps in Windows storage and
7,384 tooling gaps.
[Session and transport qualification](decisions/shared-tls-transport-current.md)

At `ee67459`, the Windows parent and leaf open flow exercises twelve
failure stages and verifies handle cleanup. Each profile passed 291 tests
on macOS and 301 on Docker Linux/ext4, including both golden images.
Both hosts detected all 12 controls. Three Windows x64 test executables
linked per profile. The audit leaves six native path-entry records and
7,384 tooling gaps. Native Windows execution remains pending.
[Windows open-flow qualification](decisions/windows-open-flow-current.md)

At `24b6e34`, both Unix hosts passed 22 supervisor tests and caught all
17 result controls per profile. The audit closes 14 tooling records and
leaves 7,370 tooling gaps.
[Supervisor result qualification](decisions/supervisor-result-pairs-current.md)

The hosted Windows x64 job tested the exact `c44c26d` tree in debug and
release. Both profiles passed the drive-prefix and early-path guard test
and the native open and reopen regression. All runtime source records now
have dispositions. Tooling, compiler MC/DC and release gates remain open.
[Native Windows path entry](decisions/windows-native-path-entry-current.md)

The Ubuntu native `c44c26d` run caught a loopback port-reuse race in
the refusal fixture. The corrected source `9e50334` passed 196 macOS and
197 Docker Linux tests per profile and detected all three refusal
mutations on both hosts. Hosted follow-up remains pending.
[Socket-refusal qualification](decisions/tls-connect-refusal-current.md)

The Ubuntu native job for `9e5ebee` passed the socket-refusal regression
in both Study and snapshot binaries in debug and release. The archived
job log verifies the four results and identifies the exact merge tree.
[Hosted Ubuntu verification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45765188872/job/139724314903)
[Hosted evidence checksums](decisions/hosted-tls-refusal-9e5ebee.sha256)

The Windows minimum-Rust job for the same tree passed the debug retry
regression, then failed in release after TLS admission when the follower
returned `Io`. Its command exited with a test failure and verified cleanup.
The separate native Windows job passed the same test in both profiles.
The verified minimum-Rust artifact leaves the failing operation unresolved.
[Minimum-Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45756615197/job/139696612818)
[Original evidence checksums](decisions/windows-msrv-retry-c44c26d.sha256)

The targeted rerun used the same Windows tree and passed both profiles
of the retry regression and the full minimum-Rust job. The restored
archive verifies the exact job, source and test-output hashes. The
cause of the original `Io` remains unresolved.
[Targeted Windows rerun](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45756615197/job/139716521805)
[Rerun evidence checksums](decisions/windows-msrv-retry-c44c26d-attempt2.sha256)

The Windows x64 minimum-Rust job at `9e5ebee` passed the Study retry
regression in debug and release. Fresh extraction verified all four
feature masks and 5,021 declared payload hashes across the packages,
C/C++/Odin trace and Odin fault reports. The 30 trace cases, six Odin
publication cases and native NTFS exhaustion drill used the same
combined DLL. The full-volume drill reopened revision 3 with retained
revision 2 and committed revision 4 after space was freed.
[Hosted Windows qualification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45765188872/job/139724315057)
[Artifact checksums](decisions/hosted-windows-msrv-9e5ebee.sha256)

At `52605e4`, macOS and Docker Linux passed all 28 supervisor and trace
tests and caught all 12 named controls per profile. The batch closes 13
tooling records and leaves 7,357 open. [Supervisor output qualification](decisions/supervisor-output-flow-current.md)

At `1ec259c`, the Study retry assertion distinguishes transport and
storage failures. Both Unix hosts passed 85 Study tests and caught all
six retry controls per profile. Native Windows follow-up remains pending.
[Study retry diagnostics](decisions/study-retry-diagnostic-current.md)

At `05e99c6`, the Linux supervisor checks the process identity it will
use for ownership, including malformed records, reaped identities and
comparison with the live process table. Both profiles caught all 23
controls. The reconciliation closes 14 tooling records and leaves
7,343 open. [Process-identity qualification](decisions/supervisor-proc-identity-current.md)

At `4a3ea5d`, the supervisor and process-table commands return an
error when stdout cannot accept their response. The regression verifies
the child result and cleanup report independently. Both Unix hosts
caught the two response controls in both profiles.
[Supervisor response delivery qualification](decisions/supervisor-cli-response-current.md)

The hosted `9e5ebee` fuzz smoke job passed 55 debug replay tests and
20,842 AddressSanitizer executions over all 22 manifest targets and 253
committed seeds. The two counts below the 1,000-run cap were 441 for
schema/index migration and 401 for adversarial tree keys. A fresh
source bundle and artifact restoration reproduced the hosted verification
byte for byte. The verified merge tree matches the PR head.
[Hosted fuzz run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45765188623)
[Artifact checksums](decisions/hosted-fuzz-9e5ebee.sha256)

At `92ff7bf`, a trace requires both output digests before it can
qualify. The evidence records the exact exit and verified cleanup when
one digest is missing. Both Unix hosts passed their xtask unit and
supervisor integration suites and caught six mutations in each profile.
Source reconciliation leaves 7,340 tooling gaps.
[Trace log evidence](decisions/trace-log-evidence-current.md)

| Gate | Progress and remaining evidence |
|---|---|
| Current immutable candidate | [`e2d2268`](candidate-qualification-e2d2268.md) binds all sixteen four-platform packages, 3 × 17 benchmark samples, 22-target ASan fuzzing (1,441,898 actual runs), and 31 stable replay tests in debug/release. All fourteen required CI jobs pass on attempt 1, including workspace ASan/TSan and calibrated C/Rust ASan. The snapshot flush regression passes Mac/APFS and Linux/ext4 without weakening zero-progress checks. Fresh operational rehearsals, owner/device decisions and broader decision/workload/support acceptance remain in the [unfinished roadmap](remaining-roadmap.md). |
| Credential cutover | Stopped-endpoint [snapshot](snapshot-credential-cutover.md) and [StudyProgress](study-credential-cutover.md) leaf/pin replacement passed native macOS, Linux and Windows debug/release. The tests verify stale identities, preserved local progress and retained roots, and repeat sync. Live reload, actor migration and other versions remain separate. |
| Decision ledger | Scoped metadata, graph, transaction, memory, FFI, I/O, simulator and replacement pairs exist. The historical [source audits](decisions/README.md) classify 2,561 explicit records across 51 files, including shared TLS separately for each binary profile. Later VALUE/DATA index and [buffer-growth controls](serialization-buffer-growth.md) have separate mappings; fresh [shared-cache inventory](serialization-cache-sharing.md) has 2,604 records and 319 macro blind spots. Historical mappings, supplemental FFI/derive mappings and current inventory counts remain distinct. Signed alternate leaves are rejected by both exact-pin checks. Directed [handshake pairs](tls-handshake-decisions.md) now establish unfinished-handshake/pending-write independence at both endpoints; four guard omissions are detected. Delegated failures, generated-code inventory and compiler MC/DC measurement remain separate obligations. |
| Fuzzing | All 22 targets passed the [exact-7e0e44f extended ASan campaign](fuzz-qualification-7e0e44f.md): 1,442,896 actual executions, including 40,217 register-causality executions, under per-target 100,000-run/120-second bounds. All 244 seeds and scoped source/lock hashes stayed unchanged; separate stable replay passed 29 tests. The strict delivery verifier binds this campaign, three benchmark samples and all 16 four-platform packages to that same source. Earlier campaigns keep their original scope. Longer campaigns and broader oracles remain. |
| Inspection | Read-only graph verification and CLI implemented. Typed index checking is available. Native error context and cheap append-space queries implemented. Verification stage/structure-start offsets implemented and fault-tested. |
| Backup/restore | Verified create-new copy, retained roots and process restore tested. Typed restore across processes and old retained schemas is tested. Deployment restore-time budgets remain. |
| Migration/salvage | Logical export/import format 1 implemented with frozen fixture. Explicit complete-root salvage is tested. Future-version conversion remains. |
| Storage lifecycle | Compaction exists. Append headroom and near-cap recovery/compaction tests implemented. Indexed recovery measured near the cap. Cleanup policy and device qualification remain. |
| Resources | Per-value/transaction limits and opt-in aggregate core layout admission exist. A [four-axis native qualification](resource-envelope.md) passed macOS/APFS and Docker Linux/overlayfs: 64 depth-64 retained roots, near-exact 64 MiB core saturation/recovered draft admission, the synthetic exact image boundary, and a naturally full image with 63 MiB reachable payload. A requested 1 MiB worker stack completed its bounded parser/value workload. RSS is measured separately, not capped by core accounting. The later [compound profile](compound-resource-envelope.md) combines large payloads, 64 depth-64 roots, eight held drafts, 96 MiB saturation and 98.58% image occupancy, with contention/RSS and directed recovery on Mac/Linux. Other feasible combinations, longer load and native Windows remain. |
| Packaging | The [four-platform `7e0e44f` checkpoint](private-delivery.md#four-platform-checkpoint-at-7e0e44f) passes all 16 combined/isolated Rust 1.99.0 packages, exact C11/C++17/Odin consumers and relocation. Combined packages also pass fresh Rust source consumers and exact 134-cell traces. Final-candidate consolidation remains. [V2 cross-language traces](artifact-trace-validation-modes.md) now compare both validation modes through exact relocated Mac Rust/C/Odin and Linux ext4 Rust/C against one independent 134-cell oracle, preserving v1 bytes. [Exact 21e5d26](local-qualification-21e5d26.md) private Mac/Linux artifacts and copied-source Rust consumers passed, including relocation and independent hash checks. Runtime identity and private artifact checks added. Private identity/notice checks existed at a7dc343; later relocation testing exposed and fixed its temporary loader-path defect. Windows compiled consumers passed at 1ca5e5ab. Windows private packaging passed 6266359; macOS Odin relocation passed locally. Clean 4203e0a source profile passed native and isolated Linux builds; registry inputs remain external. |
| Compatibility | The [typed rollout and rollback](typed-schema-rollout.md) passes on macOS/APFS, Docker Linux/ext4 and Windows/NTFS. [Frozen a7dc343 ↔ 21e5d26 storage cases](storage-compatibility-21e5d26.md) pass both writers/readers on Mac, Linux and Windows. The [dcd2402 ↔ 315068f core wire pair](snapshot-compatibility.md#windows-ntfs-result) passes both directions on macOS and Windows private loopback. The pinned [authenticated snapshot](snapshot-cli-upgrade.md) and [StudyProgress](study-cli-upgrade.md) CLI upgrades pass on Mac, Linux and Windows. The [pinned snapshot upgrade pair](snapshot-cli-upgrade.md#recorded-mixed-os-result-2026-11-16) also passes both supported directions with native macOS clients and persisted Linux ext4 followers, exact reopen and repeat-shipment stability. Additional schema transitions, version pairs and mixed-OS deployment profiles remain open. |
| Native matrix | The [`7e0e44f` package matrix](private-delivery.md#four-platform-checkpoint-at-7e0e44f) passes native macOS arm64/APFS, Docker Linux arm64/ext4, hosted Linux x64/ext4 and hosted Windows x64/NTFS debug/release workspace and combined/isolated package checks at Rust 1.99.0. Hosted PR checks at `6cc8ef3` and `bc56084` passed Mac arm64, Linux x86_64 and Windows MSVC x86_64, including the native package jobs, Rust/C sanitizers, Linux quota and library coverage. Native Windows at `af91f05` also passed follower backup/reseed, credential cutover and all 20 exact-DLL cases. Local Mac/Linux C fault and Odin evidence retain their own scope. Candidate consolidation and device power-loss gates remain. |
| Unsafe/concurrency | [Fresh exact-21e5d26 sanitizer checks](sanitizer-qualification-21e5d26.md) passed Mac workspace Rust ASan/TSan and calibrated shared-runtime C/Rust ASan on Mac and Docker Linux. Thread/process/sanitizer tests exist. Bounded ownership/admission Loom models, negative controls, Miri and abort checks passed. C-side ASan passed macOS and Linux with calibration at 4203e0a and 2490631. A fresh independent [core unsafe-boundary review](unsafe-review-2490631.md) found no actionable defect under the documented FFI and quiescence contracts; 13 focused Miri tests passed. The review covers the named source files, not dependencies or every target ABI. At [7e0e44f](private-delivery.md#four-platform-checkpoint-at-7e0e44f), rebuilt-std macOS workspace ASan/TSan and calibrated Linux x64 C/Rust ASan also pass. Other model, instrumentation and platform profiles retain separate gates. |
| Typed Rust | Models/migrations/indexes exist. Verification/rebuild implemented and fault-tested. Explicit bounded migration with atomic progress tested. A [mixed-version rollout and rollback](typed-schema-rollout.md) passed on macOS and Docker Linux for an additive default and fixed unique layout. Additional schema/platform profiles and the final candidate remain. |
| Snapshot replication | Verified snapshots and separate acknowledgment exist. Manifest bounds, cleanup, compaction and explicit reseed are tested. Offline CLI cleanup and macOS/Linux manifest compaction now preserve the exact receipt and retained graph; Windows compaction rejects before opening files and uses explicit fresh-directory reseeding. The 14 focused app tests passed macOS debug/release and Linux debug, with macOS strict Clippy; local Windows cross-compilation was blocked by missing SDK headers. The private [weekend-replicate CLI](replication-operations.md#authenticated-native-cli) adds exact-leaf mTLS, distinct ALPN, bounded socket deadlines and same-export retry. Exact tree `a0aad9f9ff95a2998ca623b654c452ae02658b6b` passed macOS and Linux/ext4 nine app plus one CLI test in debug/release, macOS strict Clippy/full Rust/C/Odin checks, and authenticated Mac→Linux ship/restart/poll: follower revision 13 retained root 1@11 and exact digest survived primary advancement to 14. That historical qualification predates subsequent audit tests and maintenance commands. Optional Linux Clippy was unavailable. Separate native macOS [dcd2402 ↔ 315068f core wire-v1 qualification](snapshot-compatibility.md) passed both directions using original locked dependencies: durable 4/retained 2, independent export digest, reopen/retry, and mutated v255 **poll header** rejection with follower files unchanged. This does not qualify upload faults or mixed-version CLI TLS/trust rotation. Frozen `65d142e` also passed the native macOS [verified follower backup/restore and fresh-stream reseed](follower-backup-restore.md): current 4/retained 2, exact former/new receipts, wrong-enrollment status and authenticated-upload rejection, and all original files unchanged. This requires maintained quiescence and does not implement automatic fencing/failover. Broader deployment, checkpoint/OS combinations and physical power-loss qualification remain. |
| CRDT peers | Fixed two-actor TLS demo exists. Register admission rejects unwitnessed retirement and incompatible cyclic histories, with bounded causal-event/frame oracles. The [explicit migration example](crdt-policy-migration.md) qualifies reviewed schema/policy conversion, fresh identities, stale-backup recovery and repeat sync. Native macOS/Linux process tests now verify both old writer leases, six staging interruptions, independent destination reopening and complete old current/retained preservation. Serial/default debug/release pass after correcting a child-output fixture bug. Raw reserved-row ownership, distributed quiescence/routing, operational cutover and broader policy/deployment qualification remain application gates. |
| Performance | Original [serialization scaling](serialization-scale.md) and [history](serialization-history-scale.md) reports preserve the linear-search baselines. The [VALUE index](serialization-identity-index.md) and [DATA index](serialization-data-index.md) now pass exact-byte and allocation/budget/crash/retained-root checks on Mac/Linux. DATA comparison work at 64 roots drops from 108,036 to 39,837 including sorting/searches; small histories use more comparisons. [Charged buffer growth](serialization-buffer-growth.md) passes the same compound workload on Mac/Linux, reduces measured copy-domain peak from 166.76 to 143.22 MiB and preserves 17 exact images; live cache slack increases and clean timing/RSS outcomes are mixed. [Shared cache/index reuse](serialization-cache-sharing.md) now reduces entry clones and per-publication rebuild/sort work while adding retained index memory and cold-open work. Affected-cache forks and additional resource profiles remain; no general latency bound is claimed. A [matched durable-history SQLite baseline](sqlite-baseline.md) passed full current/retained byte oracles across 192 data commits, 12 separate pins and 96 warm-cache reopens per engine on macOS APFS, including verified backup/restore/compaction. Three finite small-state rounds are a baseline, not representative scale, service budgets, stack/RSS bounds or other-platform performance qualification. |
| Authenticated peer workload | Frozen ed8f9f9 passed [30 real CLI offline/sync rounds](study-peer-soak.md) between macOS/APFS and Docker Linux/ext4 with exact pins. All six paired post-acknowledgment SIGKILL restarts preserved exact local revisions and displayed values; repeated covering exchanges added no commits after convergence. The final Python-O launcher and independent review passed. This is a bounded accelerated scenario, not a wall-clock month, long-duration soak, new-candidate or native Windows qualification. |
| Coordinator | The [legacy capacity case](../apps/write-coordinator/README.md#finite-native-receipt-capacity-qualification) passed 1,024 permanent receipts on macOS, Linux and Windows. The [opt-in sequenced mode](../apps/write-coordinator/README.md#sequenced-requests-for-long-running-writers) stores one receipt per slot, rejects retired requests and passed 1,152 native writes with repeated maintenance on macOS and Linux. The [journal lifecycle workload](#coordinator-and-journal-lifecycle), [admission](coordinator-admission.md), [operator stop](coordinator-shutdown.md) and [journal reconciliation/exhaustion drills](coordinator-journal-check.md) add restart, backup/restore, lost-reply and full-journal evidence. Deployment budgets, slot assignment and stale-restore policy remain owner gates. |
| Release operations | [Native Windows and macOS](windows-private-package.md#recorded-rust-1990-qualification) pass workspace and combined-feature package checks at the declared minimum, Rust 1.99.0. The [current native Windows profile](windows-private-package.md#recorded-native-windows-odin-result) passes all 30 C/C++/Odin exact-DLL cases at `bf7cc30`. The [native x86_64 and Docker arm64 Linux ext4 minimum profiles](linux-minimum-package.md#recorded-native-x86_64-and-arm64-results) pass the workspace, combined private package and optimized 134-cell trace on the same source at `5a6ffd2`. The [dependency review](local-baseline-ffdf506.md) passed the twelve checkpoint locks plus the new progress fixture against 1,490 frozen advisories. Quota provisioning stopped before engine execution on the available kernel. Support/security policy and provenance recorded; capped cross-OS month and restore passed. [1,800-second Mac/Linux soaks](soak.md#extended-macos-and-linux-controls-at-7a9e661) passed the tiny-record lifecycle workload; longer deployment soak, latency guarantees and final bundle remain. |

The full acceptance inventory is in [production-readiness.md](production-readiness.md).
Rows stay open until evidence is recorded. Physical power-loss qualification
needs the declared OS/filesystem/device stack. Configured CI and executed
qualification are recorded separately.

### Snapshot flush schedules and Linux runtime correction (2026-11-17)

The [snapshot filesystem checkpoint](snapshot-flush-filesystem.md) adds exact
Ready/terminal flush schedules, seven seeds, a captured retry regression and a
standalone native-file regression. The Linux failure reproduced without database
code on a host-shared `fuseblk` mount. Both build and runtime files now use a
named ext4 volume for this qualification; an opt-in xtask admission check rejects
the former setup before running targets. Zero-progress reads still fail, and
local commit and follower durable acknowledgments remain separate.

macOS and Linux passed 31 replay tests in each profile, strict fuzz Clippy and
1,000 actual ASan runs for each snapshot target. Real negative/positive runtime
admission controls and six controller tests passed. The record includes the
intermittent failure and setup failures, not just successful reruns. This is
scoped progress on base `9f086d3`, not a replacement for the immutable candidate
or closure of the full production roadmap. Crates remain unpublished.


Exact `2490631` [local qualification](local-qualification-2490631.md) passed the
listed macOS/Docker Linux, sanitizer, package, feature-profile, model and bounded
fuzz gates. Windows linked 47 test executables but executed none; exact-head
native Windows/NTFS and C/C++ package execution remain open. Hosted jobs were
billing-blocked, and line/branch metrics are not measured MC/DC.

## Recorded combined execution

The 2026-11-09 local worktree passed `python3 tools/check.py` in debug and
release on macOS 27.0.1 arm64 with rustc 1.99.1, including Rust/C/Odin
consumers. A source snapshot passed `python3 tools/check.py --skip-odin`
on aarch64 Linux 7.0.14-linuxkit using the local Docker `rust:1-bookworm`
image and overlayfs. That run includes native Rust/C file, process and
thread tests. Snapshot manifest SHA-256 is
`48b4e7ed925d9d2e26a647ca376d9887b87bd2a413b6ce561ac875acdbd258bc`.
The source tar SHA-256 is
`a18d2956c8a632eba76194567f728b77633a5f6f63bc1987392f94fa889dc11a`.
These runs precede subsequent distributed fuzz/coverage additions.
They establish execution on those configurations. Later checkpoints supply native Windows evidence below; physical-device
power-loss qualification remains outstanding.

The allocator null-result test passed natively and under Miri. It replaces
only a thread-local allocation result and checks input destruction and
retry, without exhausting system memory.

Dependency review on 2026-11-09 resolved 76 workspace packages. `cargo audit
--json` reported no vulnerabilities or warnings using RustSec database
commit `309392b18f6b17022f82c701f300433126901068` (1,422 advisories).
This is a database scan of the current lockfile, with no ignored advisories.
License identifiers and notices are being included in private artifacts.

The owner selected a Linux server and macOS client with a simulated month
of stored workload, and `sec@qxuken.dev` as security contact/release owner.
The 30-day simulated workload passed on an actual Linux server/macOS client pair. Measurements and concrete ext4/APFS execution are recorded. The later macOS
600-second soak adds finite wall-clock evidence; longer deployment soak and
physical-device qualification remain open.

Checkpoint `a7dc343` passed native macOS/Ubuntu, AddressSanitizer,
ThreadSanitizer and coverage in GitHub Actions run `42525776563`. Windows
Rust and ctypes passed; its compiled-consumer command incorrectly treated
the import library as C/C++ source. The `/link` fix has a portable command
regression; native compiled consumers subsequently passed at 1ca5e5ab, and
Windows private packaging passed at 6266359. Private artifact creation from
that clean checkpoint passed runtime identity, C/C++, symbol and dependency
notice checks. No registry publication was performed.

The subsequent batch adds indexed recovery (160 ms median for 16,000 scalar
records in a 66,093,056-byte image on this host), append-space diagnostics,
scoped native error context, bounded typed migrations and five macro/typed/operational
fuzz targets. A native 240-edit lifecycle run measured commit/reopen/copy
latencies near the image cap with 64 retained roots. See DESIGN.md for scoped tests and limitations.

The full workspace `tools/check.py` passed again after the indexed recovery,
headroom, diagnostics and typed migration changes, in debug and release on
arm64 macOS, including Rust, C and Odin consumers.

Checkpoint 83954e8 passed all native jobs, AddressSanitizer, ThreadSanitizer,
coverage and Linux bounded fuzzing. The 17 fuzz targets completed 16,409 actual
executions; one hit its configured time budget. This precedes the subsequent
live-budget, source-audit, application/tree fuzz and packaging additions.

## Integrated audit checkpoint (2026-11-12)

The [source inventory](decision-inventory.md) and [module ledgers](decisions/README.md)
classified 2,415 records at checkpoint 8556dc1 with explicit residuals. The later
snapshot CLI audit adds 115 records without changing that historical scope.
Generated Model::patch now has a
direct type-ID acceptance/rejection test. The four focused register guard/oracle
tests passed Miri; the bounded honest-history oracle enumerates 5,461 prefixes.
The current 22-target corpus passed 25 stable replay tests. Historical frozen
4203e0a extended fuzzing completed 1,384,848 executions across 21 targets with
100,000-run / 120-second per-target limits, seed 2; ten reached the run limit
and eleven the time bound. The raw extended cache expired. DESIGN.md records
the observed per-target counts, toolchain and limits. The register target
passed 1,000 ASan runs before the guard fix; the post-fix rerun exited successfully
but its surviving summary does not retain an independently recountable run count. Neither campaign qualifies later arbitrary edits.

The [600-second macOS soak](soak.md) completed 924 rounds and 59,136 writer
commits with concurrent readers, retained roots, reopening and compaction under
a 16 MiB core budget. This adds finite wall-clock evidence, not production-scale
or physical power-loss assurance. Native macOS/Ubuntu/Windows and sanitizer CI
passed checkpoint 4203e0a; newly added tests/CRDT guards need fresh candidate CI.


Audit checkpoint `8556dc1`: fuzz run `43248620063` passed all 22 targets
with 21,031 actual executions. Engine checks run `43248619666` passed native
Ubuntu/Windows, C ASan and Rust ASan.
Hosted macOS, coverage and TSan jobs were cancelled due to runner capacity,
not recorded as passes. This checkpoint excludes the new authenticated CLI;
its independent exact-tree evidence is linked from the replication runbook.

Before offline maintenance, checkpoint `939d683` passed all executed jobs in
Engine run `43258936460` attempt 2 and fuzz run `43258936624`. Native macOS job
`131350167575` was blocked before runner execution by GitHub account billing/
spending limits. Exact archived-source local macOS full checks and TSan passed;
this is not a hosted macOS pass and no workflow change was made.

Shared private CLI TLS hardening now passes 33 focused tests per debug/release
profile on both macOS and Docker Linux with strict Clippy. Study requires
coordinated peer upgrades for `study-progress/1`; snapshot retains its profile.
Five Windows test executables cross-link with Mise-pinned Rust/cargo-xwin;
native Windows behavior remains unexecuted. Source-decision ledgers now bind
2,557 records/51 files/316 macro blind spots, with shared TLS counted per target.
See [TLS evidence and remaining independence obligations](shared-app-tls.md).

The following local tranche adds the directed handshake pairs, explicit CRDT
migration reference, matched SQLite baseline and authenticated cross-OS peer
workload linked above. Whole-workspace all-feature/all-target strict Clippy and
workspace formatting passed after integration; the isolated baseline driver's
formatting also passed. Runtime evidence retains each report's exact frozen
source or explicit overlays. It is not one newly qualified release candidate,
and no repository visibility, remote branch or Cargo publication changed.

## Native limits and coverage-tool qualification

The next tranche adds native migration interruptions, actual Linux ENOSPC during
backup/restore/compaction, and the four distinct resource cases linked above.
The [native error drill](native-fault-drills.md) preserves source/backup bytes,
reopens acknowledged and retained state, and verifies fresh retries after freeing
only bounded private tmpfs ballast. Quotas, other filesystems and device failure
remain separate. Root and independent reviews found and corrected test-marker
and supervisor-timeout weaknesses; no core publication change was required.

[Coverage calibration](coverage-calibration-96e105f.md) now distinguishes full
branch outcomes from independent condition effects, rejects malformed/zero
denominators and unexpected source scope, and binds its fixture/runner. A frozen
library-only condition-mode run passed 124 tests and measured 953/1,133 branch
outcomes across 29 repository files. MC/DC instrumentation is rejected by both
tested compiler builds and is explicitly unsupported, not inferred from branch
results or LLVM's zero-denominator column. Existing manual pairs retain their
own source/condition scope. The initial historical 2490631 check established
only absence of remapped-sysroot leakage. The later
[diagnostic audit](historical-coverage-audit.md) found incompatible mappings and
withdraws both aggregates; those earlier raw totals are not qualified coverage.

Whole-workspace strict Clippy and formatting passed after this integration;
the resource driver also passed standalone formatting/Clippy and six normal and
optimized Python controls. All proof remains tied to the reports' source
checkpoints/overlays. Native Windows execution, combined/adversarial limit cases,
declared deployment budgets, longer soak and real device power-loss gates remain
open. Nothing was pushed or published.


## Local candidate and assurance corrections (2026-11-13)

Exact [21e5d26 qualification](local-qualification-21e5d26.md) passed complete
macOS and Docker Linux/ext4 checks, private relocated artifact consumers and
copied Rust-source isolation. The 652 Mac and 47 Linux packaged artifacts were
independently rehashed against their package manifests; both 568-file source
inventories matched the frozen commit. No crate or repository was published, no remote branch was updated,
and hosted CI was not run.

Coverage investigation identified an assurance defect: successful LLVM exit
status hid profile/mapping mismatches. The corrected driver rejects those
warnings and preserves diagnostics. Historical workspace aggregates at 1ca5e5a
and 2490631 are withdrawn; exact-21e5d26 stable line and nightly condition
aggregates also reject. The explicitly labeled core-library line command passed
124 tests with one executable and no LLVM warnings. The configured future job
uses that scope; full-workspace functional checks remain separate. The
[separate-executable companion](coverage-executables.md) produced 36 clean
independent parent reports in its expanded run, while twelve empty test/source
scopes and all children/build profiles stayed unqualified. These percentages
cannot be pooled into a workspace score. Compiler MC/DC remains unsupported.

The [fresh sanitizer qualification](sanitizer-qualification-21e5d26.md) uses
unchanged exact-21e5d26 sources. Mac workspace ASan and TSan each passed 405
reported tests with rebuilt instrumented standard library. Calibrated shared
C/Rust ASan passed memory, threaded and native-file consumers on Mac and Docker
Linux; both deliberate language-specific controls were detected on both platforms.
This Linux result is the C/Rust consumer profile, not a full Linux workspace
TSan run. Source, compiler, runtime, consumer and log hashes bind each result.

Six [typed guards](typed-decision-gaps-21e5d26.md) now have direct public-API
controls: poisoned Write, duplicate primary ID, absent deletion, corrupt unique
claim ownership, nonfresh initialization and exact format-marker admission.
Eighteen tests pass Mac/Linux debug and release; six isolated guard mutations
are detected. Warning-free same-object condition reports show both outcomes,
including the same closure instantiation for the poisoned Write. The source
ledger remains 2,561 records/51 files/316 macro blind spots; these outcomes
refine dispositions without changing production source or its denominator.

Native Windows/NTFS remains a release gate: current Rust/process tests,
compiled C/C++/Odin consumers and private artifact relocation, authenticated
replication/follower maintenance, migration interruptions, receipt capacity,
credential ACL provisioning and resource workloads need actual execution.
MSVC cross-linking establishes build compatibility only. Physical power-loss
qualification, combined/adversarial bounds, deployment latency/restore budgets
and longer representative soak also remain open.

The root review preserved 37 compact local proof records at
`target/local-assurance-review-21e5d26/index.json`, SHA-256
`721c111fa60798d31ea5fc1badf6ce0d4feec9910d593da535cb66c65c777a01`.
Copies retain exact original hashes, separate source/overlay identities and
explicit coverage supersessions; no private credentials or binaries were copied.
Package manifests, sanitizer artifacts and full coverage mappings remain in
their separately recorded local directories. These ignored artifacts are not
a permanent retention or release promise. Final workspace formatting, strict
all-feature/all-target Clippy and whitespace checks passed after source freeze.


## Requirement audit, operational observations and longer native runs

The [acceptance audit](production-acceptance-audit.md) now maps each functional,
surface, module, fuzz and delivery requirement to evidence and unresolved work.
It does not close delegated or unmeasured conditions by association. Four
[direct macro expansion pairs](macro-expansion-guards-032dadf.md) add same-process
attribution and four detected guard mutations for diagnostics already covered
by downstream compilation. Production source spans and inventory counts remain
unchanged.

The [serialization experiment](serialization-scale.md) compares identical logical
content with distinct versus shared value identities across three breadths and
eight requested epochs. Distinct 128→512 breadth produces approximately 16×
cache comparisons. The largest distinct case correctly admits seven epochs,
rejects the eighth before publication, then preserves every current/retained
byte through reopen, backup, restore and compaction. Its required new VALUE
regions exceed physical headroom independently of the observed error. The strict
launcher validates the full phase sequence; early limits or omitted maintenance
cannot qualify. Whole-process sampled RSS and clean phase timings remain finite
observations; index design remains separate; the later history-axis report below extends to 64 roots.

The [shared artifact trace](artifact-trace.md) now exercises optimized source
Rust, C and Odin consumers on Mac, and Rust/C on a private Linux ext4 volume.
Every 59-step transcript matches an independent model of complete nested values,
transaction conflicts/terminal states, overlays, current/held/retained roots and
reopening. Exact packages identify 21e5d26. Root review corrected dangling output
admission and strengthened buffer-length/sentinel/error-output checks before
final qualification. An earlier host-bind rustc SIGBUS occurred before driver
execution; its cause remains unestablished, and the final ext4 result is recorded
separately. This does not qualify all public API/error variants or Windows.

The [replica progress helper](replica-progress.md) emits versioned private JSON
with separately inspected local capture, fresh authenticated follower receipt,
exact/newer/behind/different-digest relation and historical prior metadata.
Failed transfers never turn a local export or old saved receipt into a fresh
remote acknowledgment. Fourteen controls including native TLS lost response,
restart, refusal, repeat poll, stale capture and digest conflict pass normally
and with Python -O on Mac/Linux. Review also closed bounded-output, child cleanup
and malformed-input gaps. No core wire, publication barrier or application API
changed; timestamps describe observations, not elapsed replication lag.

[Mac](soak.md#extended-macos-and-linux-controls-at-7a9e661) and
[Linux ext4](soak-linux-7a9e661.md) each passed the full 1,800-second tiny-record
native lifecycle workload at 7a9e661. Mac completed 1,941 rounds/124,224 writer
commits; Linux completed 10,578 rounds/676,992 writer commits. Both preserved
all current/retained/maintenance oracles, bounded accounting and exact summary
arithmetic. These extend duration on the measured configurations, without
claiming month-long uptime, larger cardinalities or device power loss.

The [baseline review](local-baseline-ffdf506.md) separately verifies the declared
minimum compiler and immutable advisory scan. Actual EDQUOT remains untested:
the attempted quota fixture could not mount before any engine operation, and
the available kernel lacks the relevant quota formats. Native Windows, device
failure, further feasible decision pairs, final candidate consolidation and owner
service/support budgets remain open; stopped credential cutover is recorded below. All changes and
proof are local; repository and crates remain private, with no push/publication.

A compact local review index at
`target/local-assurance-review-3cd621c/index.json` preserves copies of fourteen
selected evidence indices and three independent reviews. Original artifacts
retain their source/platform scopes; this is not a final release bundle.
Completed Docker scratch containers/volumes were removed only after checking
the exported evidence. Host artifacts and all three tool/runtime images remain.

## Stopped credential cutover and maximum retained-history axis

New [snapshot](snapshot-credential-cutover.md) and
[StudyProgress](study-credential-cutover.md) process tests pass Mac/Linux debug,
release and strict targeted Clippy from frozen a56083c plus their separate test
overlays. Reachable stale credential/pin attempts reject, an interrupted cutover
preserves acknowledged state, and coordinated fresh credentials succeed. Snapshot
local capture 4 remains distinct from follower receipt 3 until a valid upload;
full retained rows, export digests and unchanged poll/reopen manifests are checked.
Study peers preserve offline edits and both retained records, converge complete
causal state, and add no commit during repeat sync. These drills do not qualify
torn configuration writes, live reload, actor migration or binary upgrades.

The [history axis](serialization-history-scale.md) passes 32 paired processes
across Mac/Linux at 1/8/32/64 roots. DATA comparisons reach 108,036 at 64 roots,
matching independent arithmetic; complete current/retained bytes survive reopen,
backup, restore and compact. No production optimization follows from these small
finite timings. Six controls include cleanup failure and requested compiler
selection; review fixes were rerun under frozen v3 sources.

[Linux Rust 1.99.0](local-toolchains-a56083c.md) now passes the complete existing
Rust/C checker on ext4, complementing the Mac minimum check. It covers exact
a56083c before the new test overlays. The dated 2026-11-12 compiler still rejects
MC/DC instrumentation. The [artifact trace selector correction](artifact-trace.md#compiler-selector-correction-and-fresh-replay)
also passes nine controls and fresh optimized Mac Rust/C/Odin and Linux Rust/C
replays, all five transcripts unchanged. Prior proofs retain their original
compiler/source scope. All steps remain local/private; native Windows, device
and quota-capable execution, broader mixed-version/decision cases, final
candidate consolidation and owner service/support choices remain open.

Root integration review at a8e8122 additionally passes workspace formatting,
strict all-feature/all-target Clippy and all-feature debug workspace tests on
Mac Rust 1.99.1. The 57 successful summaries report 422 tests, including doctests;
these are not a coverage denominator. All 165 selected tracked code/Cargo inputs
stay unchanged. The current combined debug run complements the separate native
debug/release cutover qualifications; it is not a new packaged release matrix.
Proof: `target/roadmap-cutover-review-a8e8122/{evidence.json,summary.json}`.

The compact local index `target/local-assurance-review-a8e8122/index.json`
preserves eighteen selected proof/review records and checks all nineteen
package manifests remain private. It retains the distinct source/compiler
scopes; this is not the final release bundle. Runtime production sources remain
unchanged from 21e5d26, and no remote or registry action occurred.

## Actual binary upgrades and delivered publication errors

Named [snapshot](snapshot-cli-upgrade.md) and [study](study-cli-upgrade.md) release
CLI upgrades now pass native Mac/Linux gates using separate original archives
and lockfiles. Snapshot 315068f/365daf6 interoperate in both directions with
exact durable receipts and full retained bytes. Pre-ALPN study fb80989/current
365daf6 reject a mixed deployment without losing local commits, then converge
after coordinated upgrade with both retained records intact. Repeat/restart
sync adds no commits. Neither pair establishes arbitrary version compatibility.

The [134-cell delivered trace](artifact-trace-validation-modes.md) now compares
Records and WholeDatabase under data, empty and retention-metadata publications
through five optimized Rust/C/Odin or Rust/C consumers. All transcripts match
an independent model; original v1 bytes/oracle and thirty additional actual
driver controls remain separate. Packages still identify exact 21e5d26.

The [Linux delivered-C drill](delivered-c-faults.md) separately verifies cleared
commit outputs, terminal/recovery-required states and request-ID reconciliation
in six fresh recovery processes. IO and uncertainty reopen complete revision
3 or 4 as expected; all final states are 4 with retained revision 2. Injected
syscall EIO and actual tmpfs ENOSPC are explicitly distinct from device power
loss. Five helper controls pass normal/-O on Mac and Linux; 91 copied artifacts
and both owned-resource absences were verified.

Review corrected descendant cleanup, copied-proof/source verification and
independent Docker cleanup. Actual negative controls detect exited-leader
leaks, corrupted copied artifacts and cleanup failures. Fresh v2 upgrade proofs
bind the fixed tools; older passing runs keep their original narrower scope.
Runtime production sources remain unchanged. Further delivered language/platform
failure profiles, actor-generation rollout, native Windows, device/quota
execution, remaining feasible decision pairs, final immutable candidate and
owner service/support decisions remain open. All work is local/private.

Root review reran forty helper/oracle controls normally and under Python `-O`
(eighty reported executions), including actual descendant cleanup and strict
two-process fault-result schemas. Formatting and whitespace checks pass.
`target/assurance-review-a35e5dc/index.json` retains their logs/hashes, copies of
four final gate indices and the nineteen private package-manifest checks.
This compact checkpoint preserves distinct evidence scopes rather than creating
a unified release bundle or coverage denominator.
The [continuous helper runner](helper-controls.md) closes that local wiring gap:
all nineteen suites run in separate normal/`-O` workers, with exact test IDs,
explicit skips, source stability and bounded process/output cleanup. Frozen
Mac/Linux runs each pass 268 tests plus four registered skips across 38 workers;
seventeen runner controls include the detached-child/grandchild regressions found
during review. The workflow now schedules the same Mise-pinned command on both
POSIX platforms. Their [hosted executions](hosted-qualification-cd7cdfe.md) now
pass separately; the local results retain their own scope. Native Windows
helper portability is not inferred.

## Hosted native platform execution

The [cd7cdfe gate](hosted-qualification-cd7cdfe.md) passes actual native Mac arm64,
Linux x86_64 and Windows MSVC x86_64 checks, including compiled Windows C/C++
clients and package relocation. All six native package manifests/payloads are
checked, with raw Windows hashes and checkout line-ending conversion recorded
explicitly. The previously unexecuted native Windows profile now has scoped
evidence. Packaged Rust source, Odin and broader delivered state/error traces
retain their separate profiles.

All 22 fuzz targets, hosted helper controls, Linux C/Rust ASan/atomic models,
Rust ASan and a complete PR TSan run pass. The duplicate push TSan run timed out
near the final capacity test; it receives no passing credit. Measured complete
and incomplete runs support increasing only TSan's budget to 40 minutes, keeping
all 1,024 receipts, restarts, replays and maintenance checks and adding uncaptured
phase progress. PR/main-push/manual engine triggers avoid duplicate feature-branch
matrices. Runner-capacity cancellation and its scoped retry remain explicit.

The library-only line/region coverage report has clean LLVM diagnostics and
stable source. Branch/MC/DC denominators are unmeasured; no withdrawn pooled
percentage is restored. Physical durability, actual quota, remaining feasible
decision pairs, complete advertised feature/ABI profiles, final immutable
candidate and owner service/support choices remain open. Crates remain private.

## Native Linux quota exhaustion and recovery

The [Linux quota controller and fixture](native-quota.md) are implemented and
wired into a dedicated Ubuntu 24.04 job. Local checks include twelve normal/`-O`
controls and Linux ext4 semantic/fresh-process/no-quota negative controls. The
complete helper runner now covers twenty suites, forty workers, 292 passes and
four registered skips per run. The hosted job now passes at `5e665f1`: actual
errno 122 is distinct from global disk exhaustion, current/retained revisions
3/2 survive failure and fresh reopen while full, and retry/reopen reaches 4/2
after freeing ballast. Complete row bytes, source/tool identities, uploaded
artifact digest and all 56 evidence payloads are rechecked; mount and loop
absence are proven. This closes the named F05 native append quota profile.
Other quota failure phases/filesystems and physical power-loss assumptions
remain separate obligations. No crates are published.

## Completed quota integration checkpoint

PR head `e20ceceebd6f8ba1ec0da89a7514f93d6ffd706b` has completed green
[Engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43484984404)
and [bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43484984417).
All ten engine jobs passed: native Mac/Linux/Windows checks and packages,
Mac/Linux helper controls, native Linux quota recovery, Rust ASan/TSan,
Linux C/Rust ASan with atomic models, and core-library coverage. Fuzz helper
controls, committed-seed/model replay and all manifest targets also passed.
The Windows native job executed its compiled C/C++ consumers; that conditional
step is intentionally skipped on Mac/Linux. No other engine steps were skipped.

This closes the pending full-CI integration check for the quota work. The
source-bound detailed quota artifact audit remains at `5e665f1`, and earlier
package/coverage audits retain their named revisions. This update verifies job
and step outcomes rather than claiming a new artifact-payload audit or complete
MC/DC/device qualification. The API status snapshot is preserved in
`target/ci-progress-e20cece/index.json`, SHA-256
`9fe9b542238b147773ef5df9356eaf6b5ecbf123a8482d3675327630db3e6669`.
Remaining release-candidate, device, broader failure-profile and owner gates
remain open. Crates remain unpublished.

## Windows delivered trace prepared for native testing

The [Windows C/C++ handoff](windows-artifact-trace.md) now includes an executable
runner, exact reference package/manifest/DLL pins, native-agent commands and
acceptance criteria. It reuses the existing 134-cell model/common consumer,
checks process-local DLL path/hash/identity before and after execution, and adds
compatibility, input-rejection and loader-mismatch controls in both languages.

Local controls and cross-compilation pass; the complete helper runner now has
21 suites, 42 workers, 316 passes and four registered skips. Native MSVC and
Windows execution are explicitly pending. The existing Windows smoke/relocation
qualification is not relabeled as a full-state trace pass. No new automatic
native trace CI gate or production runtime change is introduced by this handoff.

## Native Windows delivered trace completed

The [native result record](windows-artifact-trace.md#native-results-2026-11-13)
qualifies clean harness `80eb0c2` with the exact pinned reference DLL source
`7a490e5ce24910d5d8ec96abe0fb9d218ea9e870`. All twenty C11/C++17 cases pass
on native Windows 11 Pro build 26300, fixed local C: NTFS, x64 MSVC toolset
14.51.36231 (compiler 19.51.36247.0), SDK 10.0.26100.0 and Mise Python 3.14.8.
Twelve controls pass normally and under `-O`. Assertions remain enabled in both
optimized builds; the delivered header/import library and unchanged oracle
are used. No engine or harness fix was required.

Every successful transcript matches exactly, loader proofs bind actual
path/hash/source/ABI/format/features/PID before and after execution, and every
rejection exits 3 without a database. All 23 command trees are cleaned up;
package and harness hashes remain stable. Evidence and its complete hash
inventory are retained locally at
`C:\Users\21asg\AppData\Local\weekend-trace-80eb0c2-20261113\result-initial`;
`evidence.json` SHA-256 is
`ceab27169583071ffa533a4987b6e54af8d47b6898ec7c4d148469cea46f175e`.
This closes the named F15 Windows full-state trace profile, independently of
earlier preparation checks. Other feature/ABI/platform profiles, device and
failure-injection qualification, final candidate and owner gates remain open.
Evidence is local, and no automatic Windows trace CI gate is added. No crates
are published.

## VALUE identity index implemented and qualified locally

The [serialization index report](serialization-identity-index.md) records the
production change from linear VALUE identity search to a bounded, charged,
temporary hash index. Emission-order caches remain authoritative; rebuilding
from recovered caches, equal-content distinct nodes and shared descendants
preserve their original offsets and bytes. Ten fixed-identity images match the
linear baseline byte-for-byte on both Mac and Linux, including retained roots,
reopen, backup, compaction and a subsequent append. No disk/wire/public API or
durability barrier changes; follower durable acknowledgment remains separate.

Both breadth/history axes pass independent complete-state checks in 56 paired
processes. The largest distinct case drops from 440,169,243 to 147,132 identity
comparisons including index rebuild/growth, with unchanged accepted history,
file sizes and cap rejection. DATA comparison counts remain unchanged through
64 retained roots; its accumulated history cost remains open. Four sequential
clean runs show modest commit-time improvement and broadly overlapping
maintenance costs, not a latency distribution or general speedup guarantee.

All-feature core tests pass Mac debug/release (299 per profile) and Linux
aarch64/ext4 Docker debug/release (303 per profile), each with one parent-invoked
helper intentionally ignored. These runs include allocation/budget sweeps,
crash publication/recovery, retained roots and compaction. New collision,
wraparound, cache rebuild, OOM rollback and budget controls also pass Miri.
All 25 fuzz replays, strict workspace Clippy, formatting and six launcher
controls in normal/optimized Python pass. Fresh inventory has 2,571 source
records / 317 macro blind spots and no parse failures; the codec follow-up keeps
the old disposition table's historical scope. All 19 Cargo packages remain
unpublished. Source hashes and local evidence hashes are recorded in the report.

Next: evaluate remaining DATA/cache-vector work and compound resource profiles,
continue feasible decision/failure-profile qualification, then reconcile one
immutable candidate's full platform/artifact matrix. Native Windows has not
executed this new runtime change. The owner cleaned its earlier worktree:
the twenty-case exact-DLL pass remains a recorded historical result, but its raw
proof ZIP is unavailable here. Repeat and retain that gate for the final
candidate; do not claim surviving proof storage from the old paths.

## DATA revision index implemented and qualified locally

The [DATA index report](serialization-data-index.md) adds a temporary charged
revision-sorted vector of cache positions and binary lookup. DATA cache/emission
order, first-match behavior, next-collection validation and publication barriers
remain unchanged. Sorting never selects emission order; rebuilding supports
current-first recovered caches. New index allocation/growth is fallible and
charged, and the index is discarded before publication. Follower durability
acknowledgment remains separate; Cargo packages remain unpublished.

All seventeen fixed-identity images match the baseline byte-for-byte on Mac
and Linux: the original VALUE lifecycle plus seven images covering 64 retained
roots, metadata/empty commits, revision gaps, reopen, release, backup/compaction
and a later append/retain. Existing allocation/budget/crash/recovery and retained
root suites pass in all-feature core debug/release: 302 tests per profile on
Mac, 306 on Linux aarch64/private ext4 Docker, with one intentionally ignored
parent-invoked helper per profile. Linux's two separate image-export tests pass
and owned container/volume absence is verified. Both new index controls pass
pinned Miri, all 25 fuzz replays pass, and strict workspace Clippy/formatting
passes. The helper registry passes 318 tests plus four registered skips across
42 workers; all 19 Cargo manifests still disable publication.

The unchanged independent full-state oracle passes both scaling axes against
baseline and candidate in 56 clean/probe processes. DATA comparisons at
1/8/32/64 roots change from 12/516/16,132/108,036 to
23/686/9,728/39,837, including index sorting and searches. Small histories do
more comparison work; the result is not a universal latency speedup. VALUE
lookup and all disk/wire/public APIs remain unchanged. Fresh inventory has
2,577 records / 318 macro blind spots and no parse failures; changed controls
are documented separately from historical disposition tables.

Next: combined near-cap/concurrent resource profiles and remaining index-rebuild,
cache-cloning/vector-growth costs, feasible decision/failure-profile gates, and
one immutable candidate's complete platform/artifact matrix. This runtime change
still needs native Windows/candidate qualification. The historical Windows pass
and unavailable proof ZIP remain recorded without claiming a new DLL test.

## Compound near-cap drafts, readers and recovery qualified

The [compound profile](compound-resource-envelope.md) qualifies exact engine
c583ca7 using a private frozen Rust/Python harness on Mac arm64/APFS and Docker
Linux aarch64/ext4. It combines 48 large values and all 64 distinct depth-64
retained roots. Physical image occupancy is 94.48% before concurrency and
98.58% after 32 successful commits by eight writer threads, with two concurrent
readers checking current/pinned values. Eight additional held drafts plus real
fillers saturate a 96 MiB requested-core domain; failed publication is terminal,
preserves revision/bytes, and dropping pending work restores the exact baseline
charge. Peak admission remains 107 bytes below the cap. A naturally oversized
candidate rejects without changing the image.

Complete current/retained byte oracles pass after budget failures, fresh-process
reopen and quiescent backup/restore/compaction. A 96 MiB copy budget rejects
before destination writes; 256 MiB succeeds. This is a tested budget pair, not
a minimum copy-memory formula. Native lifecycle RSS, fresh-inspector RSS and
simulator RSS are measured in separate processes; allocation domains and RSS
are explicitly distinct. The report records finite commit/reader samples and
single reopen/copy latencies without converting them into deployment SLOs.

Eight directed failures retain two more drafts and over 90% core pressure.
Allocation/append or dropped-root failures reopen 212; surviving root/witness
or an acknowledged commit reopen 213. Retry/later commit survives another
crash/reopen as 213/214, with all 64 retained roots intact. These faults model
persistence; native fresh-process reopen does not establish device power loss.

Targeted existing library/allocation/budget/durability/compaction/headroom/
retention/concurrency tests pass 183 per Mac debug/release profile. Five new
Python controls are wired into the continuous helper registry, now 44 workers,
328 passes and four registered skips. Focused controls also pass Linux normally
and under optimized Python. Review fixed exact-output-limit handling and
retiring descendants while keeping the leader PID reserved through cleanup;
final v4 platform runs bind those fixes. Strict driver Clippy/formatting and
source/binary/copied-proof hash checks pass. Owned Docker containers/volumes
and runtime groups are verified retired. Production sources and durability/
follower acknowledgment semantics are unchanged; all 19 Cargo packages remain
unpublished.

This closes one combined finite profile. Next remain cache-copy/vector-growth
costs, additional feasible near-cap shapes and longer schedules, systematic
compound/recovery/maintenance faults, delivered/network/native Windows profiles,
owner budgets and one immutable candidate. Earlier Windows results retain their
original source and unavailable-proof status; no new Windows pass is inferred.

## Cache and byte-vector growth qualified

The [growth comparison](serialization-buffer-growth.md) binds baseline fe4d057
and engine 742079c on Mac arm64/APFS and Docker Linux aarch64/ext4. Charged
bounded geometric capacity replaces exact-per-append codec growth; dominating
Writer bulk appends stay exact, and only Limit permits an exact fallback.
Existing allocator/unsafe code and all serialization/publication/acknowledgment
contracts remain unchanged. All 17 golden images remain exactly equal.

The complete compound profile passes again: 64 depth-64 roots, eight held
drafts, 96 MiB saturation, 98.58% image occupancy, 32 commits/two readers,
fresh-process oracles and eight pressured recovery/retry cases. Native grow
calls fall 423,138 → 231,839; measured copy-domain peak falls 166.76 → 143.22 MiB.
A clean exact-library copy rejects at 160 MiB before the change and succeeds
afterward on both OSes. Reopened cache slack adds about 126 KiB of charged live
memory. All capacity remains charged; arbitrary old budget thresholds are not
guaranteed unchanged. Clean latency/RSS comparisons include mixed results and
a slower Mac repeat; no universal speedup or service bound is claimed.

Mac core-package debug/release pass 305 tests each, Linux 309 each, plus golden
exports; three new tests pass Miri. All 25 fuzz replays, strict Clippy/formatting
and 330 helper controls plus four registered skips pass. Fresh inventory has
2,584 records/51 files and 318 macro blind spots, with zero parse failures;
new memory/codec mappings retain explicit MC/DC residuals. Owned Docker/groups
are verified retired. All 19 package manifests stay unpublished.

Next: cache cloning and index rebuild/sort/out-of-order insertion, additional
feasible near-cap combinations and longer schedules, systematic compound/
maintenance/second failures, owner service budgets and a final immutable
platform/artifact candidate. Historical Windows evidence retains its original
source and unavailable-proof status; a fresh native Windows test is still due.

## Cache cloning and index rebuilding qualified

The [cache-sharing comparison](serialization-cache-sharing.md) binds baseline
36592ee and engine 910e490. Immutable VALUE/DATA owners permit metadata-only
reuse and separate affected-cache forks. Index copying avoids per-encode hash
rebuilds and DATA sorting, while native open builds indexes once before
stabilization. No new unsafe/public/format path, barrier or follower-ack contract
is introduced. All 17 exact images, current/retained byte oracles and the eight
compound crash/retry outcomes pass again on Mac/Linux.

Native VALUE clones decrease 411,664 → 269,672; rebuild visits decrease
444,476 → 62,132; DATA sort input decreases 14,898 → 454. Hash-slot copying is
new work. Reopened core usage increases about 129 KiB and repeated recovery
performs more index work; clean timing/RSS observations retain mixed results.
The 96 MiB compound cap, all 64 depth-64 roots, eight drafts, 32 contended
commits/two readers, copy limits and 98.58% image occupancy remain qualified.
Both revisions retain 160 MiB clean-copy success. No universal speedup is claimed.

The named remaining growth MC/DC case is closed: hold rounded admission's
Limit fixed and toggle `capacity != needed` with exact versus rounded requests.
Native debug/release, Miri and Linux execute the false arm and existing true arm.
Two new cache tests cover immutable reuse, entry/index/header failures, exact
rollback and full candidate allocation sweeps. Mac core profiles pass 307 tests
each and Linux 311 each; remaining Mac workspace packages pass 126 tests.
All 25 fuzz replays and strict Clippy/format checks pass. Fresh inventory has
2,604 records/51 files, 319 macro blind spots and no parse failures. Supplemental
memory/codec mappings keep compiler MC/DC and generated/delegated code separate.
All 19 packages remain unpublished.

Next: interrupted near-cap maintenance, second failures during recovery and
longer compound schedules, then reconcile one immutable platform/artifact
candidate. Affected-cache forks/cold-open work and additional shapes remain
measured optimization opportunities, guided by owner latency/memory budgets.
Historical Windows results remain source-bound; this runtime still needs native
Windows qualification.

## Interrupted near-cap maintenance and repeated recovery qualified

The [new finite matrix](near-cap-interruption-recovery.md) at `3136017` passes
Mac arm64/APFS and Docker Linux aarch64/ext4. Fifty-two native SIGKILL cases per
OS cover every source/target durability barrier, metadata/namespace edges and
sampled large I/O. Each canonical image equals the original or compacted control,
then passes a fresh-process complete current/all-64-retained-root oracle. Retry
with scratch names still present succeeds and passes another fresh checker.
Original bytes remain unchanged; only private test directories are retired.
Kernel/device power loss and automatic production orphan cleanup remain separate.

Each platform also passes 108 near-cap recovery cases: six prior commit states
× nine failing opens × two crash policies. Another witness-sync failure follows
without a successful handle on the actual medium between failed opens. Only a
visible nondurable root can fall from 213 to 212; a durable/acknowledged 213 is
preserved. Full current/retained values, lease release and later acknowledged
213/214 fresh-process reopening pass. A 40 MiB core limit rejects without a
handle; publication barriers and follower-durable acknowledgment stay unchanged.

A 42-case smaller regression runs in the regular durability target. Mac core
profiles pass 308 tests each, Linux 312 each, with strict core/private-driver
Clippy and formatting. New helper controls validate complete matrices, source
identity, numeric/Boolean types, kill/exchange positions, calibration and cleanup;
the continuous registry includes them. The report records final evidence hashes
and exact platform scopes. No production code/format or AST denominator changes.
All 19 packages remain unpublished.

Next: additional shapes and longer schedules; maintenance ENOSPC/quota/device
failures and broader torn/all-offset recovery sequences; remaining delivered,
network and native Windows profiles; one immutable candidate's complete
artifact/sanitizer/fuzz/compatibility matrix and owner service budgets. These
finite results advance composed failures without closing those distinct gates.

## Near-cap maintenance ENOSPC and quota recovery qualified

The [new space-exhaustion drill](maintenance-space-exhaustion.md) freezes
`74fd4e8`. Backup, restore and in-place compaction pass actual Linux tmpfs
ENOSPC and hosted Ubuntu ext4 EDQUOT with the existing 98.58%-full image and
all 64 depth-64 retained roots. Quota exhaustion occurs with ample global space.
Each failure produces an incomplete copy, preserves source/backup bytes, and
permits fresh-process full current/retained verification while still full.

After freeing owned ballast, same-UID write/fsync succeeds and all three
maintenance operations retry successfully. Partial images reject; backup and
restore refuse existing destinations; compaction retries with its partial
scratch present. Successful output matches the good backup exactly. Maintenance
keeps revision 212; a later acknowledged commit reopens 213 with all retained
roots unchanged. Both profiles have 32 distinct fixture processes, negative
controls and proven cleanup. Exact uploaded quota binary, artifact digest,
source-tree equivalence and all copied payload hashes pass root review.

The original append-quota gate passes again, as do 34 targeted Mac regressions
per debug/release profile, new/legacy quota controls in both Python modes,
strict private-driver Clippy, formatting and workflow lint. No production
engine/format/AST or follower-ack contract changes. All 19 packages remain
unpublished. This closes the named near-cap copy-phase ENOSPC/EDQUOT gate.

The final complete helper run passes 344 controls plus four registered skips
across 52 workers. Two earlier local attempts failed in the existing compound
output-limit helper with an incomplete observer report. Diagnostics now retain
the original assertion instead of masking it with KeyError; the intermittent
cause still needs reproduction. Full results and failed-attempt paths are in
the report; CI helper checks pass separately on Mac/Linux at the checkpoint.

Next: other maintenance error phases (including delayed writeback and namespace
operations), device and other filesystem/OS profiles; additional shapes/longer
schedules and broader torn/all-offset recovery; remaining delivered/network and
native Windows profiles; one immutable candidate's full artifact/sanitizer/fuzz/
compatibility matrix and owner service budgets. Finite kernel-error results do
not establish physical power-loss durability or automatic orphan collection.

## Incomplete helper observer reports fixed

The [observer finalization fix](helper-observer-finalization.md) reproduces the
missing `failure` field deterministically: a failing cleanup process-table proof
used to jump past the terminal report write. An outer finalizer now records
startup, cleanup, wait and cancellation errors before they propagate, preserving
an earlier observation error separately from cleanup failure. Failed cleanup
still rejects qualification; group ownership, reaping, output/time bounds and
EPERM proof requirements are unchanged. The output-limit test again requires
the actual terminal report and successful cleanup.

Five new controls reject the old observer in normal/optimized Python and pass
against the fix. Full Mac arm64 and Docker Linux aarch64 registries each pass
354 controls plus four registered optional skips (358 tests, 52 workers), with
Mise-pinned Python 3.14.8, unchanged input hashes and verified process cleanup.
An additional 300 real output-limit iterations pass; copied Linux payload hashes
and private container/volume absence are reviewed. The spontaneous historical
trigger did not recur; the report distinguishes that unknown trigger from the
reproduced and fixed finalization defect. No production engine, format,
publication/follower-ack contract or Rust decision denominator changes.
All 19 Cargo manifests remain unpublished. The maintenance/failure/candidate
roadmap above continues; this closes the incomplete-report helper defect.

## Private Rust xtask migration, first batch

The [private xtask](xtask.md) moves check, build, package and cleanup orchestration
to Rust with a clap-derived CLI. The original six check-command plans remain
golden controls; debug/release tests, native consumers, Odin/wgpu, exact-artifact
checks, attribution, relocation and source/configuration gates are retained.
Python ABI/platform-policy/attribution/source validators remain leaf checks;
legacy check/release scripts forward to xtask. CI uses the new entry points.

Cleanup keeps the running tool cache and saved qualification outputs unless
`--proofs` is explicit. Dry-run, source/self/symlink protection and nested-cache
controls accompany real failed-subprocess tests. Compiler-compatible Windows
paths use dunce. Linux validation exposed and reproduced a pre-existing short
checkout-root false positive in the delivered-source oracle; absolute path-token
matching now distinguishes `/src` from `/registry/src`, preserving real checkout
and undelivered-sibling rejection. Both Python modes cover the regression.

Engine/wire/ABI behavior and separate follower durability acknowledgment remain
unchanged. All 20 manifests stay private; no publication command is added.
Product coverage keeps tooling separate, and no xtask MC/DC score is claimed.
Next: bounded process/fault-runner migration with existing ownership/deadline/
output-bound controls, then independent validation before retiring Python leaf
policies/oracles. Native Windows and immutable-candidate qualification retain
their own source/platform gates.

Frozen `964efef` passes full Mac/Linux check/build pipelines: actual logs preserve
all 44/36 original commands and arguments. Each platform's helper registry passes
356 controls and four registered skips across 52 workers. Follow-up `c17cd76`
closes an empty-image source-isolation bypass and requires explicit profile
success. Eleven latest Rust controls pass debug/release on Mac; hardened clean
package profiles pass again on Mac/Linux, with C/C++ relocation, native Rust
source, and Mac Odin plus Docker source isolation. All source/artifact hashes
are independently reviewed in the [qualified results](xtask.md#verified-first-batch-results).
Dirty/existing-output/selected-abort/empty-image/wrong-ID controls reject as
required. Actual cleanup retains proofs/runner and reduces the main target to
about 572 MiB. Native Windows remains a CI gate for these new entry points;
no crate is published and no production-release closure is inferred.


## Rust supervision and fault-runner migration (2026-11-15)

The [bounded supervision batch](xtask-supervision.md) moves POSIX process ownership,
deadlines, capped pipes, RSS, process journals, cancellation and terminal reports
into the private Rust xtask. Compatibility, quota, resource and helper execution
adapters share it. Native permission/ENOSPC and exact-delivery fault parent/worker
orchestration now live in Rust; independent Python byte/state/package oracles and
privileged OS/profile scheduling retain separate scope. New Docker tool snapshots
preserve the workspace graph and locked dependencies independently of the engine.

The deadline/output/cleanup regressions cross the Rust supervisor interface.
Former Python OS mocks move to Rust injection controls with real child retirement;
adapter tests preserve observation/cleanup errors and refuse the oracle on failure.
Detached/reparented helpers, exact 8 MiB limits, inherited file limits, cancellation,
no-overwrite, disabled injection and fail-closed Docker absence queries remain.
Both full helper registries pass 352 checks plus four registered skips across
52 workers per platform, using Python 3.14.8 on Mac arm64 and Docker Linux aarch64.
The native tmpfs campaign and all six exact-package C fault modes pass; recovery
runs in fresh processes without the shim, validates retained revision 2 and retry
to revision 4. The compound native/inspect/eight-fault profile passes with its
independent byte/retained-root oracle. All owned containers/volumes are absent.

Engine bytes, durability barriers and separate follower acknowledgment remain
unchanged; no product MC/DC claim is added. Crates remain unpublished. Next:
remaining Python profile/network/OS orchestration where useful, independent leaf
oracle migration only with cross-checks, and the roadmap's remaining platform,
maintenance-phase/device and immutable-candidate qualification gates. This tooling
step does not close the production-readiness roadmap.

Final reviewed Rust controls pass 27 tests per debug/release profile on Mac and
Docker Linux. Strict all-target Clippy, formatting and Windows MSVC cross-target
Clippy pass. A transport-import finalization edge case and isolated legacy-CLI
import path are reproduced and fixed during review. Thirty-two additional real
exact-limit/overflow iterations pass without retaining their large temporary
payloads. Maintenance ENOSPC also passes through the native Rust supervisor:
32 fixture processes, 30 phase records, complete retained roots, full-space
reopening and successful maintenance retry, with independent owned-resource
absence. Proof review hashes and the precise split between Rust execution and
retained Python policies/oracles are in the linked report. Native Windows runtime
and production/candidate qualification are not inferred from these tooling checks.

Final local proof-review index SHA-256:
`9b05901a864a22d429a53c128b967f95cf649430bdab79776b0afc830bf9bcfb`.
All 20 manifests remain unpublished; no crates.io operation is performed.

## Hosted quota controller inventory fix (2026-11-15)

CI on `61df2be` exposes a false tool-stability rejection: `supervision.py` is in
the pre-run inventory but absent from both post-run inventories. One shared
inventory function now feeds all three checks. A regression reaches the end of
both native and maintenance `main` paths with mocked OS provisioning, accepts
stable tools, and requires an actual supervision-file mutation to fail closed
with cleanup evidence. Both positive cases fail against the previous code with
the hosted error. The inherited helper file-size limit remains enforced; no
privileged provisioning is performed by the control. See the
[diagnosis and scope](xtask-supervision.md#hosted-quota-inventory-regression).
Engine bytes, durability barriers, follower acknowledgment and crate privacy
remain unchanged. Native hosted EDQUOT validation remains required after pushing
this fix.

Both local full helper registries pass **354 checks + four registered skips,
52 workers** on Mac arm64 and Docker Linux aarch64 (Python 3.14.8). Source
stability, all worker retirements and owned Docker container/volume absence are
verified. Local review index SHA-256 is
`5912160693a98ed58610ac4867032bb6ef939f70421953f9b70a6c5c602a1ec8`;
its evidence stays under ignored `target/ci-quota-inventory/`.

The quota fix `95206ed` passes hosted native Linux quota and maintenance EDQUOT,
plus native Mac/Linux/Windows, helper, coverage, fuzz and address-sanitizer jobs.
Its remaining TSan failure is the xtask cancellation fixture's ten-second setup
allowance, reproduced locally. Instrumented runner hashing alone takes 13.794 s
for a 32,375,608-byte local binary. An explicit minimal Git/Docker fixture removes
checkout-growth and Python startup from the control; a finite sixty-second setup
allowance covers provenance, while the fifteen-second cancellation/cleanup bound
and production deadlines stay intact. All five supervisor integration controls
pass with nightly TSan and instrumented std in 18.65 s. No product TSan exclusion
or race waiver is added; details are in the supervisor report.

## Complete xtask conversion in progress (2026-11-15)

The user's [complete conversion scope](xtask-conversion.md) includes all maintained
Python controllers, independent validators and tests before the roadmap resumes.
Packaging, policy, attribution, raw Odin generation, dynamic C-ABI smoke and
delivered Rust-source validation now run directly in Rust. Clean `06d0a15` packages
qualify on native Mac and Docker Linux, including relocation and delivered-source
consumers. Hosted Windows at `e3ff5ad` passes after a CRLF-checkout regression is
fixed without weakening declaration checks. `065dbdb` also passes hosted TSan;
its setup correction preserves the separate cancellation deadline.

The next verified tooling batch replaces workspace sanitizers, shared-runtime
C/Rust ASan, atomic models and fuzz orchestration with bounded Rust campaigns.
Local Mac workspace ASan, all 22 fuzz targets (21,391 actual executions), Mac/Linux
C/Rust calibration plus real consumers, model baselines and both fail-required
mutants pass. Runner controls pass debug/release on Mac and debug on Docker Linux,
with strict native/MSVC cross-target Clippy. The remaining Mac helper registry
passes 314 checks plus four registered skips across 44 workers. Frozen legacy
controls remain accounted for: 20/179 map to Rust tests, with 159 still pending;
56 maintained Python files remain. Coverage/executable attribution, mutations,
the probe, independent delivery/fault oracles and the remaining qualifications are
explicitly open. Detailed source IDs, hashes, failed Apple-runtime calibration
and platform limitations remain in the conversion ledger. No crate is published.

Clean `cfa08d1` subsequently passes all hosted engine/fuzz jobs, including native
Windows and TSan. The next local batch ports both coverage drivers and preserves
18 more legacy controls, taking the mapping to 38/179 and leaving 52 Python files.
Mac old/new line totals match exactly; corrected Docker Linux line, calibration
and independent parent reports pass after replacing assumptions about `.cargo`
and `.rustup` installation paths with exact configured/selected paths. Outside
sources, LLVM warnings, empty metrics and unsupported MC/DC still reject. Mac
debug/release controls and Linux debug pass; 278 remaining helper checks plus four
registered skips pass. Exact counts, source scopes and proof hashes are in the
[conversion ledger](xtask-conversion.md#coverage-conversion-checkpoint).

The Rust [mutation runner](mutations.md) then preserves all 56 reviewed changes
and passes all 13 baselines/56 detections on both native Mac and offline Docker
Linux. All 680 copied inputs are restored, root inputs stay stable, and owned
resources are retired. The final predicate rejects compiler errors, quoted
markers, empty tests and supervision failures. No separate Python suite is
removed in this step: 38/179 legacy mappings remain, with 51 Python files left.

The Mac packaging experiment is also Rust-only: `cargo xtask probe` passes all 29
original cases, including the two expected static-Rust/wgpu linkage failures and
both successful shared-Rust/wgpu profiles. Debug/release runner controls pass on
Mac/Linux; the experiment itself remains Mac-only. The remaining conversion is
50 Python files for independent delivery/fault/state oracles and distributed,
workload, quota and helper qualification. Clean `60f03c0` passes hosted engine and
fuzz runs, including Rust coverage, both sanitizers and native private packaging.

Fault qualification then becomes Rust-only, including the independent delivered
package/phase oracle. Real six-mode C exercise/recovery, disabled-injector control,
native permission/ENOSPC maintenance/retry and owned-resource checks pass. Separate
phase receipts remain mandatory. The ledger records exact old-package/new-runner
identities; 41/179 controls now map to Rust, 46 Python files remain, and the
remaining helper registry passes 272 checks plus four registered skips.

The POSIX delivered-artifact trace is now Rust-only, including its independent
model and offline Docker worker. Both immutable trace formats/transcripts remain
byte-identical. Real optimized Mac Rust/C/Odin and isolated Linux/ext4 Rust/C
consumers match all 134 lines against exact `06d0a15` packages. Cancellation stays
latched between commands while explicit retirement remains available; stream,
file, deadline, package, source, copied-evidence and owned-resource gates remain.
Mac debug/release runner controls and native/MSVC cross-target Clippy pass. The
conversion now accounts for 55/179 legacy controls, with 43 Python files remaining;
the residual helper registry passes 244 checks plus four registered skips. The
Windows trace port and remaining state/distributed/workload/quota/helper tools
remain open. Exact provenance and proof hashes are in the
[conversion ledger](xtask-conversion.md#independent-posix-delivered-trace-conversion).

Hosted `fec3bcf` then passed the Mac/Linux native and helper jobs, address gates,
quota and coverage; Windows caught CRLF-converted oracle fixtures. Explicit LF
attributes and a real `core.autocrlf=true` checkout regression preserve the exact
frozen hashes. All nine focused model controls pass locally; the Windows CI
rerun remains pending rather than being counted as a native pass.

The Windows fixture rerun at `cad7154` passes native validation, full checks,
C/C++ consumers and private packaging. The next Rust Windows trace port is locally
verified by portable controls and strict MSVC cross-compilation; the workflow now
requires 20 actual C/C++ executions with exact DLL attestations. Native process
ownership and private MSVC-discovery controls still require that hosted Windows
run. Legacy Windows tooling remains until it passes; no retirement count or
production qualification is advanced ahead of execution.

The Rust Windows trace passed all 20 exact-DLL C/C++ executions at `b0e0d73`'s
native PR job. The [Windows report](windows-artifact-trace.md#rust-runner-and-native-ci-2026-11-15)
records the actual merge-checkout package source, manifest/DLL/proof hashes and
workflow evidence. Twelve controls move to Rust; the old Windows controller,
model, suite and compiler-environment transport are retired. The conversion
now maps 67/179 controls, with 39 maintained Python files remaining. Crates
remain unpublished.

The release benchmark and paired serialization experiments now have Rust entry
points. Three Mac release samples with compaction pass. Mac breadth/history and
Linux/ext4 history pass against frozen `0f46c2a`; a Linux/ext4 breadth replay
reproduces all original `032dadf` linear comparison counts and image sizes. No
performance guarantee is inferred from the tooling check. Seven more controls
map to Rust (74/179; 37 Python files remain). The archived serialization Python
source remains an exact dependency of the pending compound/resilience conversion.
See the [benchmark and serialization checkpoint](xtask-conversion.md#benchmark-and-paired-serialization-conversion).

The `885f347` hosted Windows run exited during coordinator receipt-capacity
qualification after 512/1,024 commits, with socket error 10060 in the CLI client.
The test now uses an authenticated loopback client with a 30-second absolute
reply deadline, a 128-byte cap, and no retries for failed observations. The
product's three-second network deadlines remain unchanged. macOS debug/release
passes all six writer tests, including 1,024 receipts, eight lost replies and
restarts, three full replays, and revision 1,026. Native and MSVC cross-target
Clippy pass; the new native Windows CI run is pending.

The hosted Windows job for `7d45f48` passed the receipt-capacity test and all
20 exact-DLL traces. The engine and fuzz workflows are green at that commit.

The Rust quota controller and its shared maintenance oracle now run the Docker
ENOSPC drill. All three partial-copy errors used errno 28 and passed reopen and
retry with 64 retained roots. The native EDQUOT job now uses the Rust entry point.
Legacy quota files remain until the native job verifies the replacement.
[Quota migration evidence](xtask-conversion.md#linux-quota-controller-and-maintenance-enospc)

Hosted Linux verified both Rust quota profiles at `d4c8fff`. The append test
observed errno 122 and reopened revisions 3 and 4. Near-cap backup, restore and
compaction each reported errno 122 after 8,392,704 bytes of partial output.
Both profiles verified cleanup. All 16 legacy quota controls map to Linux Rust
tests. The migration now accounts for 90/179 frozen controls, with 31 Python
files remaining. [Native quota evidence](xtask-conversion.md#linux-quota-controller-and-maintenance-enospc)

The Rust resource controller passed the standalone envelope on macOS/APFS and
Docker Linux/overlayfs, the combined workload on macOS/APFS, and the full
interruption matrix on Docker Linux/ext4. It verified 52 maintenance kills and
108 repeated recovery cases, with the source image unchanged. The growth and
cache probes reproduced the macOS clean state and byte observations. Eleven
Python files were retired, bringing the conversion to 112/179 frozen controls
and 20 maintained Python files. [Resource evidence](xtask-conversion.md#resource-workloads-and-instrumentation)

The Rust SQLite comparator passed three alternating rounds on macOS and Docker
Linux against historical engine source `2490631`. Both engines matched the
original digest across current and retained states through reopen and
maintenance. Five legacy controls map to Rust tests, bringing the conversion
to 117/179 and 18 maintained Python files.
[SQLite verification](xtask-conversion.md#sqlite-retained-history-comparison)

The Rust storage and wire-v1 controller passed both directions on macOS and
Docker Linux against `738e924`, using the original endpoint lockfiles. Storage
read and unsupported-rejection images stayed byte-identical. Snapshot durable
revision 4 and retained revision 2 survived reopen and duplicate shipment
while the primary advanced to 5. The migration now accounts for 124/179
controls and 17 Python files.
[Compatibility verification](xtask-conversion.md#frozen-native-and-wire-compatibility)

`cargo xtask soak` passed a 30-second macOS/APFS run and the 12-round cap on
Docker Linux/ext4 against frozen engine `7a9e661`. The controller validated
every round, verified process cleanup and bounded RSS telemetry to the peak
and sample count. The conversion now covers 132/179 controls and 15 Python
files. [Native lifecycle verification](xtask-conversion.md#native-lifecycle-soak)

The Rust follower backup and reseed controller passed on macOS/APFS and Docker
Linux/ext4 at `65d142e`. The new enrollment reopened at durable revision 4 with
retained revision 2. Wrong-stream upload preserved the old durable receipt
and all original files. Both runs verified process retirement and removed
their private keys. Fourteen Python files remain.
[Reseed verification](xtask-conversion.md#authenticated-follower-backup-and-reseed)

The Rust mixed-version snapshot CLI qualification passed on macOS and Docker
Linux/ext4 with durable receipts at 3, 4 and 5. Wrong-pin failure left the
follower at 3 while the local capture was 4. Retry advanced follower
durability and repeat polls at 5 preserved exact files. The conversion now
covers 139/179 controls and 12 maintained Python files.
[Snapshot upgrade verification](xtask-conversion.md#mixed-version-authenticated-snapshot-cli)

The Rust replica progress observer passed native TLS response-loss and restart
checks on macOS and Docker Linux/ext4. Fresh polling verified durable revision
3 after a lost response. The final source and follower reopened at 4 with
retained revision 2. The conversion now covers 153/179 legacy controls and
10 maintained Python files.
[Progress observer verification](xtask-conversion.md#replica-progress-observations)

The Rust accelerated month runner passed the full 30-day schedule with a
native macOS client and Docker Linux/ext4 server using the 16 MiB core budget
profile. It also passed the prebuilt local pair with an explicit server
argv. Eight interrupted receipts resumed, every repeat sync stayed at zero
commits, and each restored database verified 30 retained roots. Eight Python
files remain. [Month workload verification](xtask-conversion.md#accelerated-month-workload)

The Rust StudyProgress upgrade controller passed the historical old/new
release pair on macOS and Docker Linux/ext4. Mixed-version ALPN rejection
preserved local commits with zero replies. Coordinated upgrade converged
with both retained roots, and repeat sync and restart kept both revisions.
The migration covers 160/179 controls with six Python files remaining.
[Study CLI upgrade verification](xtask-conversion.md#coordinated-studyprogress-cli-upgrade)

The Rust StudyProgress peer soak verified all 30 rounds and six paired SIGKILL
restarts between macOS/APFS and Docker Linux/ext4, using frozen source
`ed8f9f9`. Both peers finished at revision 63 and repeat covering exchanges
stayed stable. The migration covers 162/179 controls with four remaining
Python files. [StudyProgress peer soak verification](study-peer-soak.md#rust-controller-result)

The final Rust helper controller passed debug and release on macOS/APFS
(184 tests per profile) and Docker Linux/ext4 (201 per profile), with one
explicit separately qualified TLS skip per profile. All 179 frozen controls
now map to Rust tests and zero maintained Python files remain. CI uses the
same Rust helper command. Crates stay private.
[Final xtask retirement](xtask-conversion.md#final-helper-retirement)

Hosted macOS ThreadSanitizer runs `43700106330` and `43700707072` failed
the replica-progress failed-ship fixture. Both retained reports show that
the fixture returned `Timeout` rather than the expected `CliFailure` with
the former three-second aggregate test budget. The test now gives its real
subprocesses 90 seconds. The separate timeout control still uses 1.5 seconds,
and both tests pass on macOS debug, release and with instrumented std on
nightly `2026-11-12`. This evidence concerns the fixture. Hosted rerun
results are tracked separately.

The typed release-binary rollout passed all 12 phases on macOS/APFS and
Docker Linux/ext4. A precommit interruption left the exact file unchanged.
The historical binary preserved fields and indexes on a compatible edit,
and the pre-upgrade backup restored an independently writable v1 database
with its retained checkpoint. The existing storage and snapshot compatibility
profiles also passed on macOS after extending the controller.
[Typed rollout evidence](typed-schema-rollout.md)

## Rust-only exact-package qualification

Clean `bc5608447a1830587b7fcd32902e1fc075e2425c` passed the private package
profiles on macOS/APFS and Docker Linux/ext4. Both manifests bind the same 666
source inputs and report verified relocation and complete attribution. macOS
ran exact C/C++/Odin consumers plus the copied Rust source consumer and its
isolated Linux rebuild. The Docker Linux package ran exact C/C++ consumers and
an ext4 copied-source Rust build.

| Proof | SHA-256 |
|---|---|
| macOS package manifest | `f8d47cecec4ade56027a99a2fc8f352154391a4e8d2c2addfb78ff4f714aa5f5` |
| Linux package manifest | `0bb683cc87929403a7fd9ab4217d75aa651f8ef4570f5bc2e75aaf6597de798f` |
| macOS 134-cell trace | `3426415a60fb88e48f4cfd9f379ec6969a50cc0ab05c070943c1d6d4cc503584` |
| Linux 134-cell trace | `7362e6c77d43f5285a2c9c398ff36322c090706b001d51a8b52fdc4cee07ac09` |
| Linux delivered C fault sweep | `98e88fd90fe003f75b7d0730caf9d39a89dc881ff65f1e5da349722ac67aa57c` |

All five optimized Rust/C/Odin transcripts matched the independent 134-cell
oracle. The exact Linux shared library also passed all six delivered C fault
modes. Fresh recovery selected revisions 4/3/4/4/3/3 in mode order and every
case finished at revision 4 with retained revision 2. Kernel ENOSPC was errno
28 on private tmpfs. The disabled injector failed the required C status
assertion. An independent rehash verified both manifests' files, both trace
inventories and the delivered fault worker inventory. All owned Docker
containers and volumes were confirmed absent. These are packaging and
exact-artifact checks on the named profiles.

A separate clean macOS run of `cargo xtask check --skip-odin` at `6cc8ef3`
passed the full debug/release checks and native Rust/C consumers. Its log
SHA-256 is `15132f5bfece2b4bf6d6287ac0dfe80dd95186b8ea39a58b7dff10e33e198c07`.
The whole xtask test suite at that checkpoint also passed locally under
ThreadSanitizer with instrumented std, with 180 passes and one registered
fixture skip. Its log SHA-256 is
`2ccee77ba8c6f2422329ab045c21cc3d30d1f56e3d891921be5cd7b40dd9e4e9`.

The [native macOS delivered C profile](delivered-c-faults.md#native-macos-delivered-c-faults)
passes five cases against the exact `bc56084` dylib, including append, root and
witness full-sync injection and root-write rejection. Fresh process recovery
selects 4/3/4/4/3, then reaches 4 with retained revision 2 in all five cases.
The disabled injector fails the required assertion. The shared Linux runner
was requalified on the exact `bc56084` shared library across all six cases.

The [portable follower backup and reseed regression](follower-backup-restore.md#portable-native-regression)
passed debug and release on macOS/APFS and Docker Linux/ext4. The old follower
rejects the new stream without changing any files. The fresh follower reopens
the restored revision 4 and retained revision 2 with its own durable receipt.
The Windows-native result is pending.

The hosted `6cc8ef3` matrix passed all ten engine jobs and bounded fuzzing.
The macOS ThreadSanitizer artifact confirms that the failed-ship fixture and
its separate timeout control passed with instrumented std. The Rust-only
helper artifacts verify debug/release controls on both hosted POSIX platforms.
The workflow checked out PR merge `8cdb0df862c4a641d5746a1e0989feda6cdf983a`.
[Engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43703164759)
[Bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43703164764)

Downloaded Windows proof from the same run contains all 20 successful
C/C++ case dispositions and the 134-cell trace. Independent review verified
all listed package and trace file hashes and byte-matched the packaged DLL
to the relocated and both consumer DLL copies. The DLL SHA-256 is
`3a84afa47ce45bf772161f0f8e5f9ccfb09762efb62b1e61dd232b9eb8739f62`.
The Windows trace proof SHA-256 is
`5f2fc9543bac32f316917262e5de216c843531a64308d212d9424e83dd899608`.

The [supervision ownership regression](xtask-supervision.md#descendant-discovery-after-reaping)
covers new detached descendants below known parents and ignores reuse of a
reaped worker's PID. The macOS debug/release suites, Docker Linux helper
registry and native macOS delivered fault cases passed. The original
intermittent hosted Linux cleanup report remains separately recorded.

The [snapshot credential cutover regression](snapshot-credential-cutover.md#portable-digest-verification)
now computes the export digest portably and is enabled in the Windows-native
suite. Debug/release passed on macOS/APFS and Docker Linux/ext4. The Windows
result is pending.

The [CRDT record law helper](crdt-operations.md#check-an-applications-record-laws)
checks all pairs and triples of seven reachable StudyProgress states, including
two offline writers, an observed removal, two policy resolutions and a later
edit. A left-biased record fails the helper. All 13 integration tests passed
in debug and release on macOS and Docker Linux.

Native Windows passed the follower backup and reseed case in debug and
release at `5be73db`. The separate Windows cutover test initially invoked the
Unix-only `keygen` command. Its fixture now shares credential provisioning with
the Windows CLI tests. The revised CLI and cutover suites pass on macOS and
Docker Linux, with hosted Windows rerunning.
[Windows follower job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43705255065/job/132784834134)

The [repeated near-cap workload](compound-resource-envelope.md#repeated-near-cap-maintenance)
passed 24 cycles per platform on macOS and Docker Linux. All 768 contended
commits per run, repeated image-limit and backup-budget failures, verified
backup/restore/compaction and 64 retained roots passed through revision 980.
Both runs held the same 57,794,708-byte recorded core peak. Sampled worker RSS
reached 1,548,256 KiB on macOS and 192,216 KiB on Linux. The higher macOS RSS
remains a resource investigation.

Windows also passed the portable stopped-endpoint credential cutover and
follower backup/reseed in both profiles at PR head `af91f05`. All 20 exact
DLL cases passed against merge `fc31b9a3e0eafbf3c4387f37f1fde8b6cb432d4f`.
[Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43706610324/job/132788972396)

The repeated near-cap workload passed a second time on both platforms.
The macOS sampled RSS reached 3.51 GiB with the same recorded core peak and
final physical file size. The repeat Linux RSS stayed about 187 MiB.

The [macOS allocator diagnostic](compound-resource-envelope.md#macos-allocator-diagnosis-and-bounded-verification-buffers)
found 706.9 MiB resident in empty large-allocation regions in a 997.0 MiB
VM-map snapshot. The opened allocator's in-use count stayed near 49 MB at
phase boundaries. The workload now compares exact failed-backup bytes with
two 64 KiB buffers. The full profile passed again on both platforms, and
the macOS RSS peak persisted at 3,499,504 KiB.

The [Linux process inventory](xtask-supervision.md#linux-process-inventory-under-churn)
now reads bounded procfs rows and handles a process reaped during inspection.
Mac xtask passed 183 tests per profile. Docker Linux passed 206 tests per
profile, rehashed all 70 helper artifacts, and passed 120 focused repetitions
while two shell loops launched short-lived children. The earlier Ubuntu log
records a parse overflow without preserving the offending process row.
[Hosted Ubuntu helper at `d43f544`](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43709335373/job/132797279967)

The [offline copy lifetime change](compound-resource-envelope.md#offline-copy-graph-lifetime)
releases the source graph and destination caches before independently
verifying the destination with both leases held. Frozen release binaries
produce the same bytes from a shared near-cap input. All 24 repeated cycles
passed on macOS and Docker Linux, retaining all 64 roots through revision
980. Sampled process RSS was 1,413,968 KiB and 127,044 KiB respectively.
The measured core peak of the opened database was unchanged.

## Private qualification checkpoint `025b87f`

Clean macOS arm64 and Docker Linux arm64 packages each bind the same 668
tracked source files. Both passed notice, unwind, ABI, C/C++ relocation and
copied-source Rust consumer checks. macOS also passed Odin relocation and an
isolated Linux build of its copied source. Independent hash checks covered
every file listed by both package manifests. The optimized artifact oracle
matched all 134 cells for Rust/C/Odin on macOS and Rust/C on Linux. All five
macOS and six Linux delivered C fault cases passed, preserving retained
revision 2 and reopening the selected revisions. Each retry reopened at 4.

The bounded [30-day Linux server/macOS client workload](monthly-workload.md)
passed all 432 phase records, eight interruptions and 120 sync sessions.
Both restored databases verified all 30 retained roots. The separate
[authenticated CLI soak](study-peer-soak.md) passed 30 offline-edit/sync
rounds and six paired process interruptions. Both peers reached revision 62
with 1,395 practice minutes, weekly goal 230, session limit 10 and lessons
2–61. Repeat covering syncs stabilized without another local commit.

The authenticated [replica observer](replica-progress.md) and all 23 release
`weekend-replicate` tests passed on both platforms. When the response was
dropped, the observer reported the follower as unconfirmed. After restart
a fresh poll verified durable revision 3 and the exact export digest. A later
shipment advanced the follower to 4. Local capture and the follower's durable
receipt remain separate.

The [near-cap resilience profile](near-cap-interruption-recovery.md) passed
52 native maintenance interruptions and 108 composed recovery cases per
platform. The current and all 64 retained roots matched the oracle through
fresh-process retries. Both workers retired cleanly and each proof's 50 listed
artifacts rehashed successfully.

Native Windows x86_64 on fixed NTFS checked PR merge
`4de0880b575fe2941e2d38cf83ab09adf8cd02ec`.
Its Git tree matches `025b87f`. The native job passed StudyProgress credential
cutover and coordinator capacity in debug and release. All 20 C/C++ cases
passed the delivered-artifact trace. Independent verification rehashed all
52 package and 170 trace entries and byte-matched the package DLL to the
relocated, C and C++ copies. DLL SHA-256
`fcc830646ce57fbd4b7b51f734db04edf77f76fbf9741ae178e51691fead60ce`.
[Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43710316144/job/132800236604)

Local macOS AddressSanitizer and ThreadSanitizer rebuilt the standard library
with nightly `2026-11-12`. Each passed 621 workspace cases with three registered
ignores. The passing cases included xtask supervision and the StudyProgress
cutover. Documentation edits marked the AddressSanitizer checkout dirty.
Independent verification matched all 285 recorded source hashes for both runs
to `025b87f`.
The hosted Ubuntu native, quota, helper and C AddressSanitizer jobs passed,
as did the bounded fuzz workflow.
[Engine job matrix](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43710316144)
[Bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43710316153)

| Checkpoint proof | SHA-256 |
|---|---|
| macOS package manifest | `f2bfa18b511dd626d0011347fd2ff4b96c0dfcfab53f61e352331315d579b0a6` |
| Linux package manifest | `41b7dae70b7dd1cd6f5e427c04bdbec305659a0c391f565920dc5d70ed69d4ec` |
| macOS trace evidence | `24e84b62e5f1569976a5218d65c20eb5d584bc526eb7061c340a12cc8dbdf8ad` |
| Linux trace evidence | `0deaaa4e9082d3ebccf532db791cb038635a2c02cc718ace68c5b4bf7e76e90f` |
| macOS delivered fault evidence | `cfbd8f82c6ffee0ac31aa610462bc6b3f920604ccb538b8a91daabd114b09e0e` |
| Linux delivered fault evidence | `96622427bebabe6c55fe45959de5e356edddaa48a4d3a1ca2de0f34ca3b67793` |
| macOS near-cap resilience worker | `2d039eeb20d661231fe4a81354f2139323ac3fd8581b1562170988212b6142ba` |
| Linux near-cap resilience worker | `59dacf65cb6839d82794117db775cfaa7e5faae2919095e6cf102e4864aa7111` |
| Windows package manifest | `988f3e54fc83f2aca3ad1f775b0cdb16b21e996a47f5c9237945f5b950521585` |
| Windows trace evidence | `9392437074ab2be196fb7ed8caee428abb1a5bea41a48da67dd50f4e2e7fb347` |
| macOS workspace AddressSanitizer evidence | `f40a4cb3ba9c0dcf276bc89e69413a408285fbfa0d5d86d2c1c90dc13497ef47` |
| macOS workspace ThreadSanitizer evidence | `0e49f8d0f8cc49fde66aa11860a42eb0e33fc8153e248654a61b86dfe95922b5` |
| Accelerated month evidence | `44381a3ce8bb9bc4fdacee43dd40a11754dd03d16996175aa27913ad82425271` |
| Authenticated StudyProgress soak evidence | `6dabd65147e87dd86f6d3810eee6e1514abc3c04f569291ed0e895787001b843` |
| Native macOS replica observer log | `296663fbb22f9e498269fd636263db3d3efa3db28539325890b0aa1191f50f99` |
| Native Linux replica observer and app log | `3d468f43dd64dea3957c8da8f6d86ca3fb4f1529c3b1378d3b5b00e335475a60` |

## Torn metadata prefix qualification

[PUB-V2](../DESIGN.md#pub-v2-persisted-prefixes-in-reused-root-and-witness-regions)
adds 280 publication cases covering every distinct persisted prefix of each
chosen reused root or witness region, and expands the compound recovery test
to 156 cases. Both slot parities, exact durable bytes, read-only witness
status, the reopened revision and both retained snapshots are checked.
The existing near-cap qualification retains its separate 108 recovery cases
per platform with 64 retained roots.

Run `cargo test --offline --locked -p weekend-db --all-features --test durability -- --nocapture --test-threads=4`
in debug and with `--release` for the optimized profile. Each passed 16 tests
on macOS arm64 and Docker Linux arm64. Linux used immutable image
`sha256:c9f225b68fc1af1c121c0473d91bca23f81a3171fd3ae0a063a1daf8bfabec08`.
macOS ASan and TSan rebuilt std and passed all 16 tests. Each of two
single-change mutations failed the new test on its intended assertion.

| Evidence on base `af29db7` | SHA-256 |
|---|---|
| Durability test source | `f8a3aabef596062eb8c9a8f9ce93fd6325409c2b2d1771c62eaf82407913e109` |
| macOS debug | `cde0bc95ae23a76d025f5ba19b904f75b491ab53e1151347c39ddab31aa17e56` |
| macOS release | `d081ad36d6b866f37c71aeac0e71e03a8df4048ee91a6433573df41e63d5bae5` |
| Linux debug, release and Clippy | `947ed81f427514f7df94f60335a098a8c8d4cb95dc5626c9f4604791ff32161d` |
| macOS ASan | `46da9b939bf7ec403023d3c37c30c5b6c03743ed08263f2e7697e8963fb6cecb` |
| macOS TSan | `4618f511d71a3f3fb48c80bd581f29d4edbc297575e24d1ca13701d35322af80` |
| Witness-report mutation | `2d2d52d3b1f83d4056fdc516e1dce3e3f8ea4a0d3bf5b68a5d31c045d388024d` |
| Checksum-rejection mutation | `d0bfc1439315a057252f2dd66120a5eac84ed2606a46ba056cfdc4a2dcc26586` |

## Package feature identity qualification

At `025b87f`, a clean `--features crdt` build with
`RUSTFLAGS='--cfg feature="fault-injection"'` produced a manifest marked
verified and candidate-eligible. An independent C process linked against that
packaged dylib returned `6` from `wdb_features`, while the Cargo profile was
CRDT only. The original manifest SHA-256 is
`d46a498b0f7c45b5edb5653a00bb948a231fe4d7364ad8e856158b2c0990f8e3`.

`2e7ca9a` now checks the mask reported by the delivered and relocated library
against the features Cargo selected for its engine library artifact. The
packager passes the expectation to `abi-smoke` alongside the source ID.
On macOS and Docker Linux, the injected feature build now rejects with
`actual 6, expected 2` and retains an ineligible, unverified manifest.
Requesting both features from a CRDT-only artifact also rejects with
`actual 2, expected 3`. [Package contract](release-contract.md)

Both platforms built from a clean `2e7ca9a` checkout with Rust 1.99.1 and
locked cached dependencies. Each package passed the C/C++ consumers,
relocation and exact mask checks below. The CRDT-only check used the
qualified Cargo spelling `weekend-db/crdt`. Independent verification
matched every listed file hash and confirmed Docker resource retirement.
Strict macOS and Windows MSVC cross-target Clippy passed. The fresh native
Windows combined package subsequently verified Cargo and runtime mask `3`.
Its published CI artifact was rehashed and byte-matched to the DLL used by
all 20 C/C++ cases. The trace checked 134 cells. The checks used merge
`a57dae6d287bb142dacfff8183a699359ea1df81` at PR head `5142906`.
[Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43713372642/job/132809582790)

| Build | Runtime mask | macOS manifest SHA-256 | Linux manifest SHA-256 |
|---|---:|---|---|
| Default | 0 | `13b8d2119b6c5b38b3206ddf031a99dbb9b2c1ab6c7a367842cb578e5035b2eb` | `eddfe2fa59c667f35b1df609d0a912c61b21ad70516394ee0746d51afcb93042` |
| Replication | 1 | `6647b4c294066b85aebb1b60c70105a768ad0d90de889855f7c855ef2eb7534f` | `077ba1cc0b73e2816113fc2592168c4d6921e3da5a7c00a5739c6b26a869e50e` |
| CRDT | 2 | `a7e938497f8304e37921ed3a31e1ee15d5a217c8c0dab47e8f1d77f7897a45a2` | `48556087f5c1e2c7dfb58c3671a507abeb1405dbbb4a8938caf07229819e51f2` |
| CRDT and replication | 3 | `747f0ba36eeac6855f322b094f406adb71b8fdf0f523b209cebeae2251e4004e` | `312669d0fd36a1f73ef464729e9ddbdc705cc93570024f74ebce75619c74c7e7` |
| Explicit fault-injection profile | 4 | `9f0db490bd11d3de16d0243b254e495a1d262d1769c4714e8eab2e1f27e40b4a` | `1041d74e09e8bb38b670959a9ca20132cede4b4a89290d8d987eb6161a85f368` |
| Rejected extra feature | 6 | `fb7d9d73782f36652f239b334f05b282e7c9379b9221aa55a98a50ca4154700c` | `9e4b4c164bb870ac7b9344331cf924df5a8e2a316a9df630ebb5dfd8281bfa1c` |

Windows manifest `1c42306aea5c7e81f4d7993b07d9c71f560ee1cf7be7d29d790be0dae5a10103`,
DLL `bec84ae64df14dd925ccff68dab923210513abbf3445bea6622a783ca3dd84b6`,
and trace evidence `26ed1b182f68c4a334f560944bcf3f0872b729657deb89131aa39ba2d6d992bc`.

## Sequenced coordinator receipt retirement

The [opt-in local profile](../apps/write-coordinator/README.md#sequenced-requests-for-long-running-writers)
accepts contiguous sequences in 1,024 explicitly assigned slots. A successful
write replaces the latest receipt atomically with its effect. A client must
journal the latest acknowledgment before advancing its slot. Older sequence
numbers report the retirement watermark. The existing permanent-ID profile
preserves original receipts and uses its own startup command.

The configured native process test covers a lost reply, server kill and
restart, two competing clients, an invalid replay, and resuming on a verified
restore. The added fault matrix reopens the old value and receipt or their
successors together for every I/O error in the retirement commit. The bounded
protocol fuzzer compares a four-slot model through 32 operations, including
reopens, and completed 2,000 ASan runs at seed 7. Four sequenced checks passed
under both macOS ASan and TSan with rebuilt std at nightly `2026-11-12`.
The app suite passed 15 tests in each debug and release profile on macOS and
Linux. The extended native maintenance workload ran separately. Two disposable
mutations failed as expected when they returned an acknowledgment for a retired
sequence or published the value without its receipt.

A native release workload passed 1,152 commits and nine verified copies on
macOS/APFS and Docker Linux/ext4. Both ended at revision 1,155 with two live
receipt rows. Each compact copy occupied 45,056 bytes. The first batch grew
to 2,158,592 bytes and each later batch to 2,142,208 bytes. The default native
Windows job for `bbf5b7c` passed the sequenced restart and restore test in
debug and release. The extended nine-copy workload remains scoped to macOS
and Linux. [Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43715144047/job/132814939237)

| Evidence | SHA-256 |
|---|---|
| Sequenced implementation | `b3d6e9790dc99f7e57a5c34a9203b507e9f24126fc0053456bbd4ed4c719a82f` |
| Native process test source | `ab507a3aa23b96dbfe36802a2f905eeaa98e66767c70542c6e922e201022b5f0` |
| Fuzz source | `2311ff37db87b250e977a20961e6ff1a6eee1bfe4a0b3234165def6af44dbc2f` |
| macOS default debug tests | `5448da85a9b8e88aaa382de9f7104e8a12c95097f67336de391f21c76064dd5c` |
| macOS default release tests | `83eb7df9b87e18df069f473d770261e84304d57e5bbcc1903b50388ae838996b` |
| Linux default tests and Clippy | `0dcf63e23036dcd0689f4cbafd18fbe4c209d2b8b938cfc39ffa3bbef5cbf035` |
| macOS native maintenance log | `ca7ea0ddd7c76ebee6db3d30ba9563d30d6b66bd118fd01326702a1f6c7d8b77` |
| Linux native maintenance log | `b2203c0820cf475b3141612d32d756f39c59880be27efa43cd539f81f205ef38` |
| Bounded native ASan fuzz log | `db284535f2eee4e4091c30daad448fed8670f8db45433ce356e98fffee25e5fe` |
| Retired receipt acknowledgment mutation | `5e8f2376cded9e2e5ccf94dd1ddfd717383d5ee63de895fac603028cf53eae00` |
| Missing receipt mutation | `9bb1d28b00f9444b7e81b18677b0aa270d1f75f7672fdd587e6165a51ee852c6` |
| Native Windows default profile job log | `357672e57193f728dcf15c13c041fd2f7dce0001108d0d0eff5f32f721b373f4` |

## Durable coordinator client journal

The [journal CLI](../apps/write-coordinator/README.md#durable-client-journal)
stages the exact intent before sending and saves the reply before returning a
successful exit or advancing the slot. The coordinator commits the effect
and its receipt together. Its identity identifies the database lineage, and
its last receipt guards fresh writes against a fork at the same revision.
The previous receipt and pending intent live in one fixed-size journal record.
The journal uses the native file lease and ordinary database publication path.

| Scenario | Result after reopen |
|---|---|
| I/O error during any traced operation staging the intent | Reopens idle or pending according to persistence of the root. Only the read-only preflight can have reached the coordinator. |
| I/O error saving the local acknowledgment after server revision 4 | Reopens pending or with receipt 4. A pending retry gets the exact original receipt, while an already saved reply is read locally. Both keep the server at revision 4. |
| Client process killed after the coordinator commits and before reply delivery, then coordinator restarted | Client reopens pending and recovers revision 4 twice. The server effect stays at revision 4. |
| Other lineage or a same-lineage copy with a divergent prior receipt | Client retains its pending request. An isolated incompatible endpoint retains its local data. Retrying on the correct history allows the next write at revision 5. |
| Confirmed newer precondition conflict after the predecessor check | Client clears pending and can reuse that sequence with a revised precondition. Malformed, retired and uncertain responses preserve pending. |

The simulator uses both `DropAll` and `PersistAll` at every traced operation
in each client commit. The native process oracle forwards the exact CLI
request and withholds its reply after observing the server's durable response.
The augmented protocol fuzz model covers correct, foreign and incompatible
guards and reopens periodically. It passed 2,000 ASan runs at seed 9.

macOS arm64/APFS and Docker Linux arm64/ext4 each passed 20 coordinator tests
in debug and release, with the extended workload excluded. The storage
decision suite passed nine tests on both, including lineage preserved through
a verified compact copy. Five journal checks passed under each of macOS ASan
and TSan with rebuilt std at `nightly-2026-11-12`. Strict Clippy passed on both
host profiles and for cross-target `x86_64-pc-windows-msvc`. The default
native jobs for `c6d6cf7` passed on hosted Ubuntu and Windows x64. Both job
logs show the client kill, lost reply and divergent-history test and the local
journal fault checks passing in debug and release. Deployment-specific
budgets, authoritative routing after a stale restore, and operator acceptance
of slot assignment and reconciliation remain open.
[Ubuntu job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43716518091/job/132819139859),
[Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43716518091/job/132819139976)

```sh
cargo test --offline --locked -p write-coordinator
cargo test --offline --locked --release -p write-coordinator
cargo test --offline --locked -p weekend-db --all-features --test storage_decisions
cargo test --offline --locked --manifest-path fuzz/Cargo.toml --lib replay_coordinator
```

| Evidence | SHA-256 |
|---|---|
| Client journal source | `d2999afd8a649577d9f5bfa4a2c656c7bf2e52b0a08b44cd1d5569847855117d` |
| Server protocol source | `ec13c699bf69bd4d0a67c3a788b05523e94fd45d65626e7c9df0db93cbbcbd73` |
| Native process test source | `2a6b76a38dd208d37a96558f48551e97b5ce20751421d4768e507f3eabfdbd8e` |
| Fuzz source | `c8ff43db3848b629ffe0fd02e2d09523c4894ce74e6e0962adadbe2951ad6480` |
| macOS debug log | `fff67b43f1ac97f1ea60c234e8fe9ce5e3d008eb2bf1eb9a02336b801809cf04` |
| macOS release log | `1f860d3af8103efe8da702884d14001abc258184233d9d3d642b0dbe87aee8c5` |
| macOS storage decisions log | `42458dfdfa1f4b5f7b23bf6de006b818e07300e71c60b018494a285ae098fc95` |
| macOS ASan journal log | `64e6d6ae6612afc5ebe1c0751ef108c8cbf2a73be7eb810d1b6da6b2bf491137` |
| macOS TSan journal log | `301c46035b5fd5cb99abb0d6a675c6f9468839d4cffba2e715af9cc859288d9e` |
| Docker Linux debug, release, storage decisions and Clippy log | `08ce1bd7970241233d914ca220d446447e3fd6592a572e7b70edf6ef2296fdd4` |
| Docker Linux ext4 mount record | `40ab1c448ee0a848b68e89ad6f74c25d07f36ec6932a602da9050e95743f05fb` |
| Windows cross-target Clippy log | `0c3cea29467528063362871133c41a5585265376542b7800b48cd2588f07d0ab` |
| Bounded ASan fuzz log | `29af6942d7a42404f8f1fe1cb1af90b734bb126e4d69828eb9a88e95dcde3d07` |
| Hosted Ubuntu journal job log | `26998d0d1996a7a02b55c3db6c065e8b2703050f965d3393a4256d9041f5ea05` |
| Hosted Windows journal job log | `c3f89ad609d12d3d322947408f79f63fedae4020075710597d18dbffda5d6c41` |

The macOS all-feature workspace run at `c6d6cf7` passed 633 tests, including
the explicit separation of local commit and follower durability over TCP.
Four extended checks were ignored by default. The workspace log SHA-256 is
`5bbac7696aab370a4c0c271da91e55e8315580e31bf0baa008d0151e79a8cd25`.

## Coordinator and journal lifecycle

The release workload alternates 1,152 writes between two actual journal
clients against the authenticated local coordinator. Every 128 writes it
stops the server, verifies and backs up the server file and both journals,
restores all three to fresh paths and compares each backup and restore byte
for byte. It preserves the original paths through verification. The oracle
reopens every file, checks the selected revision and live row counts, and
compares the server identity, counter, both receipts and both journals with
the workload's independent expected values. Repeating each journal's `resume`
preserves the server revision during all nine cutovers. Continued fresh writes
advance through the verified copies.

Both hosts finished at server revision 1,155 with counter 1,152 and two
sequence-576 receipts. Each journal finished at its local revision 1,154 with
one journal row and no pending intent. Each compact server image was 45,056
bytes and each compact journal was 32,768 bytes. The first batch grew to
2,158,592 server bytes and 1,622,016 per journal. Each later batch grew to
2,142,208 server bytes and 1,605,632 per journal.

| Rust 1.99.1 release runs | Write p50 / p95 / max | Inspect, copy, restore and verify all files | Stop to restored service and receipt validation |
|---|---|---|---|
| macOS 27.0.1 arm64, APFS | 35.91 / 40.29 / 46.32 ms | 55.67–96.75 ms | 102.93–166.34 ms |
| Docker Linux arm64, private ext4 volume | 5.89 / 9.87 / 16.46 ms | 6.93–15.19 ms | 13.38–23.21 ms |

Writes include CLI process startup, guarded reads, journal staging, server
publication and local receipt persistence. The table records finite samples
under the hosts' observed load and storage paths. Deployment latency and
restore objectives remain open. The workload uses coordinated, current backups.
The [operator guide](../apps/write-coordinator/README.md#back-up-and-restore-a-coordinator-with-active-journals)
covers stale-restore reconciliation separately.

```sh
cargo test --offline --locked --release -p write-coordinator --test writers \
  native_journal_workload_resumes_after_verified_restore -- --ignored --exact --nocapture
```

Docker used the offline `linux/arm64` image
`sha256:c9f225b68fc1af1c121c0473d91bca23f81a3171fd3ae0a063a1daf8bfabec08`
and ran both the toolchain build and native files on the private ext4 volume.

| Evidence | SHA-256 |
|---|---|
| Native workload source | `03f2083e19fea6cbddb913caab55fdc812a4d99dec3fca1dbbe17aa6ff2ccd4e` |
| macOS lifecycle log | `a1ebe07d706297e484798e766df12f74e529ab662964aa2c8865f540e91c7fb5` |
| Linux lifecycle and Clippy log | `143030575b646875c72a9f479dc177bfaae1d051755b10f2ff70a667600ae11a` |

The hosted Windows job for PR head `c6d6cf7` also ran all 20 exact-DLL
trace cases on x64 fixed NTFS. Its package identifies the actual merge
checkout `a2b25dcc4f8bbcd631253d566a091785b7d9600a` and feature mask 3.
The package and trace artifacts have matching manifest and DLL bytes, and
independent rehashing passed for all 52 package and 170 trace entries.
[Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43716518091/job/132819139976)

| Hosted Windows evidence | SHA-256 |
|---|---|
| Package manifest | `5d33f2af5d66309ef5b76f6f34d9e3a0be46ebdac6a2e52b9504c078b957c512` |
| Exact DLL | `7cc2cbf30f29e0380f6747834322469a7064e9b0669f2fc7ef5af31f4a2f0bb6` |
| Trace | `b0a5702caa1e0b07ef485e80f1a401792d17860fbc0f68e3a35ef002318bd81e` |

## Private artifact checkpoint f70e405

Clean source `f70e405174e419ca802b7fc8853d3c1db04e7b1b` produced native
macOS and Docker Linux packages and one relocatable Rust source package.
All three passed package verification with combined CRDT and replication
feature mask 3 from both the Cargo artifact and the loaded library. The
Rust source consumer passed on macOS and in Docker without the checkout.
Independent manifest rehashing checked all 849 listed files across the
three packages.

The [134-cell trace](artifact-trace-validation-modes.md) reproduced the full
oracle transcript on macOS arm64 with Rust, C and Odin, and in Docker Linux
arm64 with Rust and C. All five stdout files matched the expected transcript
byte for byte. The Linux trace used a private ext4 volume for the build and
runtime, verified the input seed and removed its owned resources. The trace
hash and expected transcript hash are unchanged from the original oracle.

The [delivered C failure checks](delivered-c-faults.md) used byte-identical
copies of the same two libraries as the traces. In mode order, macOS APFS
reopened revisions `4/3/4/4/3`. Docker Linux reopened `4/3/4/4/3/3`,
including real kernel ENOSPC on a private tmpfs in the last case. A fresh
process finished at revision 4 with retained revision 2 in every case. Both
disabled-injector controls failed as expected. Linux removed and checked
absence of its owned Docker container and volume.

Use `cargo xtask package --features crdt,replication` on each native host
with a fresh output path. Add `--odin` to the macOS package and use
`--rust-source --rust-source-isolated` to qualify the source package.
Pass those packages to `cargo xtask artifact-trace` and
`cargo xtask faults delivered`. The Linux runs used image
`sha256:c9f225b68fc1af1c121c0473d91bca23f81a3171fd3ae0a063a1daf8bfabec08`.
These are private source-bound results for the named consumers and fault
mechanisms. Final distribution approval and physical device qualification
remain open.

| Evidence in `target/qualification-f70e405` | SHA-256 |
|---|---|
| macOS Odin-enabled package manifest | `d7a7466c9e18d7ca6b45904db0da41e176641a7941747ad6509b3b4a5420360f` |
| macOS exact dylib | `a252a792fd0f95444c50b2f7de6fae418fd6cebcbd4e0cc86dfeebfdcf318ab4` |
| Linux package manifest | `1f2a0b44b0d1ffdecc56e09e2cecd83ab9fe3dd255b1ad824dd6dda3fd71837e` |
| Linux exact shared library | `629863a2bdf417633873ea5db0e22d236b99a4d3047e721e25cf55f0cc667598` |
| Relocatable Rust source package manifest | `e2f7c06c06a5bede8c98afeaa48215ef0c5dee3ffd76fe723e1b16ef22902993` |
| macOS trace | `4c693737b8aae214f85643f370daf5e80807b5cdcaf3f5afaadf60edf10e2259` |
| Linux trace controller | `6c2d59fbff288ba64fb0a03d48c9b6b207f2bda0d876df5184100d7a7c231c5b` |
| Linux trace worker | `0d056db2c6bb2b913ac739e3af36628828933a1108fe5e080441446510c6f74b` |
| macOS delivered faults | `caafc20b75c52936c76546610f946b202303f2d8704a027cd4cbcc5e37496061` |
| Linux delivered faults controller | `d180f762df945f3e8ee6b3291705f9db96d9b093cb131fe40eea9ce9a67027d0` |
| Linux delivered faults worker | `5e6594f96bd7ca82afc12564a9164bdf78a677cd3d09f0f79a6f678c361e79f7` |

## Near-cap native namespace failures

The [namespace error campaign](maintenance-space-exhaustion.md#injected-namespace-and-sync-errors)
passed seven syscall error cases per host on macOS/APFS and Docker
Linux/ext4. Every case returned `OutcomeUnknown` with the injected errno and
native operation. When exchange failed before invocation, the canonical path
held the exact original bytes. After a successful exchange, including the
case that returned EIO after the namespace changed, the canonical path held
the exact compacted bytes. Both paths reopened revision 212 with all 64
retained roots intact. Every retry produced the same compacted image and
preserved any preexisting scratch file byte for byte.

An uninjected calibration covered all six actual syscalls. The disabled
injector failed the expected native error check on each platform. All 15
fresh-image checks per host passed and the supervisors verified cleanup.
This adds post-copy native error handling to the existing SIGKILL,
simulated namespace and kernel copy-phase exhaustion evidence. Actual
namespace exhaustion and device power-loss qualification remain open.

## Restartable snapshot capture

The [capture workflow](replication-operations.md#restartable-captures)
commits a local descriptor only after the complete export is durable. A
later sender verifies the image's exact length, SHA-256, enrollment,
revision, witness and current and retained graphs under one lease. The
descriptor contains local capture state. The follower independently reports
its durable revision and digest through the existing authenticated protocol.

The native CLI test stopped the sender after it connected and while TLS
was waiting for the peer. It confirmed the follower was unchanged, advanced
the primary from revision 4 to 5, and sent the saved revision 4 from a new
process. The follower reopened revision 4 with current value 2 and retained
revision 2 with value 1. Replaying the same capture preserved every follower
file byte for byte. Once revision 5 was installed, resending revision 4
reported the newer receipt while preserving the saved pair and follower
files. Changed image bytes, an incomplete descriptor both before collection
creation and before row publication, and wrong enrollment all failed before
network I/O.

The native TLS fault test discards the terminal acknowledgment after
installation, then reopens the follower and reconstructs the sender from its
saved descriptor. Retry recovers the exact original digest without manifest
growth. The simulator verifies the lease, rejects a digest-matching image
with no witness, compares actual outbound bytes and permits only reads and
length queries on the reopened export.

macOS arm64/APFS and Docker Linux arm64/ext4 each passed 15 replication unit
checks and 24 application checks in both debug and release, plus six core
replication integration checks in debug. Strict Clippy passed for the app
on both hosts and for the all-feature core on macOS. macOS ASan and TSan at
`nightly-2026-11-12` each passed all 24 application checks with rebuilt std.
The MSVC cross-target core check passed. The native Windows job for
`6155aa1` also passed the saved-image verifier, lost-terminal-reply and
sender interruption checks in debug and release.
[Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43719561073/job/132828376063)

```sh
cargo test --offline --locked -p weekend-db --features replication --lib replication
cargo test --offline --locked -p weekend-db --features replication --test replication
cargo test --offline --locked -p weekend-replicate --all-targets
```

| Evidence | SHA-256 |
|---|---|
| Descriptor source | `f377522e6acb1a7009532677c1f65acf6755f3421d2c935b79cb05ad199cca22` |
| Core replication source | `915114528fe5b410933d522848e84c7870f66676c25fa8598e40428347a0c365` |
| Native CLI test source | `6352e13de67e6d2f83073b320b9e248e75c337c405c50caa98013e2db52f43cc` |
| macOS application debug log | `78d75abe82e47da11c90c11230a4c9a625627c94372de86bd435effcce34835c` |
| macOS application release log | `bd2b04073763710d9f71e1a410334328f77b04bd9d6cc42ffa1a1b88a3167b68` |
| macOS ASan application log | `de3812036fd902102967fbd30dc13d92f8785fde0053425df33c5da8d127d3d4` |
| macOS TSan application log | `3a7648a7e447119ee03c5103377bd24efd910e93e23567d35cf0622d7126402a` |
| Docker Linux checks and Clippy | `e4a22ec4e785698b1396a24c6a67bd523b93c47bba8135f4b7b7a08acace751e` |
| Docker Linux core release replication log | `c83585697fc9c7c5824bdb2b8f73f761e7f82da0a617e1660780804a9228faf3` |
| MSVC cross-target core check | `db7de6234672b0169b84aad4d7e6befddcb3dc2d48bfc8046b68f74882f2fd3f` |
| Native Windows job log | `519c55d41dc922af64bd3d604691470a6c1125af2bb7b425376912c703db9c2b` |

## Native StudyProgress roster cutover

The [staged cutover](crdt-operations.md#staged-roster-cutover) adds explicit
versioned policy files, `stage-roster`, `run-policy`, and
`verify-roster`. Existing default enrollment still uses the original
commands. The staged migration requires matching old causal payloads
under both native leases. It seeds the visible state on new actor A only.
New actor B obtains that state over the authenticated staging link while
application edits are disabled. The verification command reopens both
files and checks exact new causal payload equality.

| Native process case | Verified result |
|---|---|
| Divergent old histories, active lease, or reused collection/generation/actor ID | Rejects before creating either destination. |
| Second destination already exists | Reports `AlreadyExists`, preserves that file, and leaves the first destination empty at revision 0. A fresh target pair stages successfully. |
| Fresh pair before authenticated staging sync | The verifier reports `Conflict`. |
| Old actor and fresh actor deliberately exchanged using working TLS pins | Both receivers reported `ForeignStore`. Both senders recorded zero covering acknowledgments, and both revisions stayed fixed. |
| Fresh TLS pins and new roster, then one staging peer killed | The reopened pair verified revision 3 on both files with 12 practice minutes, completed topics 1 and 2, planned topic 4, goal 40 and limit 50. |
| New independent edits after verification | Both actors converged to 19 minutes, completed topics 1, 2, 3 and 5, planned topic 4, goal 50 and limit 40. Repeated covering exchanges advanced neither revision. |

The tests compare both archived old files byte for byte, including the
retained roots. They also verify a removed planned topic stays absent after
conversion. macOS arm64/APFS and Docker Linux arm64/ext4 passed all 17
`study-peer` tests per debug and release profile, including the existing
credential interruption test. Strict Clippy passed on both hosts. The
roster process test passed on macOS ASan and TSan with rebuilt std at
`nightly-2026-11-12`. Routing authority and stopping copies on remote hosts
remain operator responsibilities.

The table below records the initial `9aab470` implementation. That head
also cross-linked both apps' seven Windows MSVC test executables in debug
and release with `cargo-xwin 0.23.1`. The hosted Ubuntu qualification caught
the roster scenario entering the historical upgrade helper extraction.
The follow-up keeps both scenarios outside the shared helper prefix and
isolates explicit policy parsing from the frozen legacy protocol source.
The existing upgrade seam tests catch omissions or extra executable seams.

```sh
cargo test --offline --locked -p study-peer --test credential_rotation native_roster_cutover
cargo test --offline --locked --release -p study-peer --all-targets
```

| Evidence | SHA-256 |
|---|---|
| Roster command source | `37016be4a18fccec6655046bfa69d8074be99bf90a5e55ffcd8d7879489ff649` |
| Native process test source | `2d56b6980f9c39f49517f90ecb00509fea63f70e098911a4ca02b58c6101ce0a` |
| macOS debug log | `a95e85be415f2b60f82da1353cd74cc4c3394126c5bf687f876cd2b61b826643` |
| macOS release log | `027b5a9206ec661d3252e9a3fa6d5fa0c9bddd4a801fe746ca7c6f68b1de3e8b` |
| macOS ASan log | `96cf2fdef71d59b59d1909bde8281cc2d00734ef14d56fe2e8d9427024b44e62` |
| macOS TSan log | `b92bb332f370275c2115da1fba94bdf0ab8ab48fec72b79a8d1f0bd46d6a580a` |
| Docker Linux debug, release and Clippy log | `3fea25135c6ffb70f5ce7fa15a21f6ff98dc0fbae77532859051fb3405d9e61d` |
| Docker Linux subprocess event archive | `643d597814c5f1024d1e67ccb3fe3c11c7204dc436e90a7267b40a7c1b5c29e7` |
| Windows application debug cross-link log | `709d46d9a3e44abc56886cb8ad9cb0a79fa74ae609e7b25538a1f459fadc25d1` |
| Windows application release cross-link log | `8348ea7078e4fbd39c5077662ca36c8c8549e84b26d4e5b20c5974b102983994` |

The Mac workspace rerun after the fixture boundary fix passed 637 tests
with five default ignores. A later parallel test exposed that the native
fixture's timestamp-based directory names could collide at one clock tick.
The fixture now adds a per-process sequence. A directed test creates two
directories at the exact same timestamp. The corrected macOS app suite
passed all 18 tests and strict Clippy.

The exact historical pair `fb80989d98bd977743168ee10418a434a67a0261` and
`ebc1eca779d7827e1a19a4a8742cd047ff856e49` passed the
[legacy upgrade scenario](study-cli-upgrade.md) on macOS/APFS and Docker
Linux/ext4. Both generated fixtures passed strict release Clippy. Mixed
endpoints reached each other and rejected at ALPN with zero covering
acknowledgments. The coordinated upgrade preserved both retained roots,
converged to 36 minutes and made no new commits during repeated sync and
restart. This exercises legacy routing on the new app build separately from
the explicit fresh-roster workflow.

| Additional evidence | SHA-256 |
|---|---|
| macOS workspace log after the boundary fix | `3e7d06bdc1d1f4c94dafae2d3b454cfb5b5c8f415759a9f3dc33944d57c0ed5e` |
| macOS legacy-upgrade controller | `353dddd738122d63cbbe853df09e3fa90ba9b69190b63afb4902b0c91257c77e` |
| macOS legacy-upgrade worker | `f466e899531b9ae4a5225b1fe90d684249add61436526282e249e6ad7e46b798` |
| Docker Linux legacy-upgrade controller | `333b570d031522d9a0ae4c75cc18116052ec4ddc785259d07813c8914bad5e03` |
| Docker Linux legacy-upgrade worker | `c41a73015ffa80fcb51be4e694f898291f4df696f6ca67ab283c154f1d9713cd` |

The [Windows job for `85853c7`](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43721267623/job/132833559162)
passed the roster cutover and the fixture-directory collision regression in
debug and release. A later coordinator journal case timed out while the
1,024-receipt workload was running. The two tests now run separately within
the suite and journal failures report the command. The CLI deadline stays at
three seconds. The Windows job log SHA-256 is
`0172854294e86a9b84193cd057deb1fcf8ba414aea0a306c8aad86a95ffcfbd1`.

The separated journal and capacity tests both passed in debug and release
in the [Windows job for `86ff6c6`](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43722762171/job/132838097838).
Its overall failure came from the new fault consumer's compiler check. The
20-case normal C/C++ DLL trace passed. The job log SHA-256 is
`7939197f9012c121519011f8a37fa2627008d06c2e8332a678a754180ce77bca`.

## Windows exact-DLL publication faults

`3efda17` adds the [six-case Windows exact-DLL gate](delivered-c-faults.md#native-windows-delivered-c-gate).
An optimized C11 consumer injects write and flush errors into the loaded
DLL. A fresh process verifies the reopened revision, reconciles request 42
and reads retained revision 2. The CI job saves this evidence before the
longer workspace suite and enforces the fault result at the end of the job.

The Windows C11 fault consumer, its disabled-injection control and the
normal C11/C++17 trace consumers all cross-linked against the Windows import
library. The xtask Windows test binary also cross-linked, and strict Clippy
passed on the host and Windows targets. Native MSVC caught shadowed fixture
variables in the first run. `47915ea` corrected them and passed all six native
Windows cases against DLL source `e4be226`. The independent archive check
verified the DLL, compiler and consumer evidence. The Windows job passed
the normal 20-case DLL trace using the same artifact. The coordinator journal
and capacity tests passed in debug and release. The shared fault consumer
also passed all five macOS/APFS and all six Docker Linux/ext4 cases against
the exact `f70e405` packages, including the Linux tmpfs exhaustion case.
[Windows results and evidence](delivered-c-faults.md#native-windows-delivered-c-gate)

| Evidence | SHA-256 |
|---|---|
| macOS delivered C regression report | `6038e0eb0106496759ad83f193b26298ce98489bfe0831f7865e1e63f6ffb8ff` |
| Linux delivered C regression report | `221691fe548a9eb27b1908a31741fe5089ec8e0deaa440d636d95111d18b0656` |
| Native Windows delivered C report | `ba515c5b949a3013771c05f1cf9f9a61d123d40dd6210e35f5019e949628f26b` |
| macOS coordinator debug and release | `baa44b2d3d292b885d502dddbdafdca8c3674762f01379fbf2134c8ea256c4e7`, `7d164cda671a4dfeb23667d6943c2d1da1ead9fb03c1c73269ba9195f149a7ee` |
| Docker Linux/ext4 coordinator release | `67d72baea332f29b6ab2a93f87cc9651956d685be15f9dddf0c2cdadf7d111ac` |

## Windows NTFS append exhaustion

The [native exhaustion gate](delivered-c-faults.md#actual-ntfs-disk-exhaustion)
passed at `ebfd099` against the manifest-pinned DLL from PR merge `ac1bc1a`.
The disposable fixed 64 MiB VHD reached zero free bytes. The DLL observed
Windows error 112 on append with no injected failure, and a fresh process
reopened current revision 3 and retained revision 2 while the volume was
still full. After freeing space, a third process retried request 42 and
reopened revisions 4 and 2. The verified volume and file cleanup passed.

Strict host and Windows-target xtask Clippy passed. Windows cross-linking
and the native MSVC consumers passed. The macOS and Docker Linux exact
`f70e405` package regressions passed five and six cases respectively with
the updated shared C fixture. The scope of the new evidence is append
exhaustion. NTFS maintenance copies were tested separately below. NTFS
quota remains open.

| Evidence | SHA-256 |
|---|---|
| Native Windows NTFS exhaustion report | `eb4f24e9e0b11c4c2499e3c1be593548088c72d738bddfe788dc9ad50325a11e` |
| macOS delivered C regression report | `b154ef1230cfa872540edef877793f79226d14264f2cb58c7b4da7c38af47358` |
| Linux delivered C regression report | `3d1279e974e17fbc0a7c38743394f9734831f19f0a056c759c9909c0874d3241` |

## Windows near-cap maintenance exhaustion

The [Windows maintenance gate](maintenance-space-exhaustion.md#native-windows-near-cap-copy-profile)
passed at `cd3d14a` with PR merge source `3572572`. Backup, restore and
`compact_to` each encountered native write error 112 at an 8 MiB partial
copy. Fresh processes reopened revision 212 and all 64 retained roots in
both the source and verified backup at zero free bytes. Retrying at fresh
paths preserved each partial destination and produced copies identical to
the verified backup. A later source commit reopened at 213. The isolated
256 MiB VHD detached and was removed. The macOS seed and Linux maintenance
regressions passed with the same fixture. NTFS maintenance quota, namespace
faults and physical recovery remain separate gates.

## macOS near-cap maintenance exhaustion

The [APFS disk-image gate](maintenance-space-exhaustion.md#native-macos-near-cap-copy-profile)
passed locally on arm64 at `df61d55`. Backup, restore and in-place compaction
all returned actual `ENOSPC` after an 8 MiB partial copy. The source and
good backup reopened at revision 212 with all 64 retained roots while
4 KiB writes still failed with `ENOSPC`. APFS reported 5,849,088 bytes
available at that boundary. All three retries matched the verified backup.
The source subsequently reopened at revision 213, and the bounded 256 MiB
disk image was detached and removed. The hosted macOS job now includes the
same gate. Actual namespace exhaustion and physical power loss remain open.

## macOS APFS append exhaustion against the delivered dylib

The [C ABI append gate](delivered-c-faults.md#actual-apfs-append-exhaustion-against-the-dylib)
passed all six cases against the clean release dylib at `6053e8c`. The
actual append received kernel `ENOSPC` and returned `IO` before any root
write, witness write or publication flush. A fresh process reopened revision
3 and verified retained revision 2 while the image still rejected writes.
The failed commit and full-space reopen preserved the seeded image hash.
After freeing space, retry of request 42 reopened revision 4 with retained
revision 2. The disk image detached and was removed. The shared C fixture
also passed the Linux regression against `f70e405`. The macOS workflow
archives the combined package fault results.

## Windows NTFS owner quota and append recovery

At `fbb114e` the [hosted NTFS owner-quota gate](native-quota.md#native-windows-ntfs-owner-quota)
observed real error 112 with 52,576,256 bytes globally free under a 1 MiB
hard quota. The database and ballast both belonged to the verified Local
Service SID on the owned VHD. A fresh process reopened current revision 3
and retained revision 2 with identical bytes. Raising the quota to 4 MiB
with the ballast still present allowed retry to revision 4 and retained
revision 2. The archive, five process records and volume cleanup were
verified. Strict host and Windows-target Clippy passed, and Docker Linux
passed 18 quota controls and built the same fixture.

## Windows NTFS typed schema rollout

At `5818ba5` the [frozen typed rollout](typed-schema-rollout.md#windows-result-on-2026-11-15)
passed all 12 phases on native Windows x64/NTFS with the original lockfile
bytes. Exit 70 after staging a migration left current and retained state
unchanged on fresh reopen. The historical application preserved the new
score and opaque field 99 during its edit. It reopened a new indexed v1
insert after restoring the pre-upgrade backup. All 75 downloaded artifact
hashes and 32 child cleanup records were verified. The macOS rerun passed
all 12 phases with Git's checkout conversion enabled in the environment.
This records T03 for the pinned schema pair on all three platforms.

## Windows NTFS frozen storage and core wire compatibility

At `91b7519` the [storage pair](storage-compatibility-21e5d26.md#windows-ntfs-result)
passed two writes, four reads and four unsupported-version rejections. Each
read and rejection preserved the image bytes. The [core wire pair](snapshot-compatibility.md#windows-ntfs-result)
reopened durable revision 4 and retained revision 2 in both directions while
the primary locally reached revision 5. Duplicate shipment returned the same
receipt, and wire version 255 poll rejection left the follower files unchanged.
The two reports bind 144 verified artifacts and 54 command and job-cleanup
records. Both profiles reran on macOS with identical frozen archives and
original lockfiles. This advances F14 and the core wire part of R05.

## Windows NTFS authenticated snapshot CLI upgrade

At `44b492d` the [frozen authenticated CLI upgrade](snapshot-cli-upgrade.md#native-windows-ntfs-result)
passed with the exact old and new release binaries on native Windows x64/NTFS.
A wrong server certificate left the local capture at 4 and the reopened
follower receipt at 3 with unchanged files. Correct credentials installed
revision 4. The reverse CLI pairing installed revision 5 and preserved retained
revision 2. Repeat polling preserved the final receipt and files. All 153
artifact hashes and 66 command records were verified. This records the
authenticated loopback profile for the pinned pair under F14 and R05.

## Windows NTFS StudyProgress CLI upgrade

At `6a72f49`, the [pinned pre-ALPN upgrade](study-cli-upgrade.md#native-windows-ntfs-result)
passed with the original release CLIs on native Windows x64/NTFS. Reachable
mixed-version rejection left both locally acknowledged revision-6 commits
intact with zero acknowledgments. The coordinated upgrade converged at
`[7, 7]` with both pre-upgrade retained roots preserved. Repeat exchanges
and process restart added no commits. The macOS/APFS and Docker Linux/ext4
reruns passed. This records the Windows upgrade profile under F14 and C03.

## Declared minimum compiler on Windows

At `ec08f39`, [native Windows x64/NTFS](windows-private-package.md#recorded-rust-1990-qualification)
passed Rust 1.99.0 debug/release checks, a combined-feature private package
and the copied-source Rust consumer. The exact packaged DLL passed all 20
C/C++ cases against the existing 134-cell oracle. All 13 locks matched their
Git blobs, and all 1,734 downloaded payload hashes and 37 command records
were verified. macOS also passed the minimum-compiler workspace checks and
its private package with C/C++/Odin and the copied-source Rust consumer.
This advances F15 and F16 for the named platforms and artifacts.

## Native Windows replica progress after response loss

At `da04423`, the [Windows JSON progress helper](replica-progress.md#recorded-native-windows-result)
timed out after loss of a TLS response with unknown follower progress.
After restart, a fresh poll matched durable revision 3 to its exact export.
The follower ended at revision 4 with retained revision 2. The run rejected
changed export bytes and foreign saved state, and kept the prior receipt
historical-only when the follower was unavailable. The audit matched 62
artifact hashes and 24 cleanup records. macOS and Docker Linux/ext4 regressions
passed. This advances R04 for the Windows x64/NTFS loopback profile.

## Native follower manifest ceiling and rotation

At `61efe2d`, the [native follower rotation](replication-operations.md#recorded-native-rotation-result)
passed on Windows/NTFS, macOS/APFS and Docker Linux/ext4. After 81 installs
the 1,044,480-byte manifest preserved durable revision 84 through an exact
duplicate and a rejected revision-85 offer. Cleanup removed only the inactive
slot. A fresh directory accepted the same initial receipt and reopened at
revision 85 with retained revision 2. The old selected image and manifest
survived byte-identically. The Windows CLI test passed its capped-manifest
compaction refusal. This records the native R03 rotation profile.

## Native inode quota during maintenance creation

The [Linux ext4 inode-quota profile](maintenance-space-exhaustion.md#recorded-native-inode-quota-result)
at `f3d42b8` returned kernel `EDQUOT` during backup, restore and compaction
file creation while global inodes and data blocks remained available. Both
images reopened at revision 212 with all 64 retained roots and unchanged
bytes. Releasing one inode permitted retry. The source later reopened at 213
with history intact. The original block-quota profiles also passed in the
same job. Later namespace operations and physical device failures remain
separate gates.

## Native NTFS owner quota during maintenance copies

The [Windows NTFS owner-quota profile](maintenance-space-exhaustion.md#recorded-native-ntfs-owner-quota-result)
at `b5988c7` observed Win32 112 after 8 MiB of backup, restore and compact-copy
with over 100 MiB physically free. Raising the verified owner's limit with
each partial present made retry succeed. The good backup stayed at 212 and
the advanced source reopened at 213, both with all 64 retained roots.
The audit verified the exact fixture, inputs, process identities and
VHD cleanup. Linux quota and macOS disk exhaustion regressions also passed.

## Global ext4 inode exhaustion during maintenance creation

At `6a8bd8e`, the [global inode profile](maintenance-space-exhaustion.md#recorded-native-global-inode-exhaustion-result)
passed on hosted Ubuntu x64 and Docker Linux arm64. Backup, restore and
in-place compaction returned `ENOSPC` at creation while zero inodes and
352,387,072 data bytes were available. No partial output appeared.
Both images reopened at revision 212 with all 64 retained roots.
Freeing one inode permitted byte-identical retries. The source later
reopened at 213 with the same retained roots. The audit checked the exact
fixture, source archive, final images and cleanup. This extends F10 to
real global inode exhaustion at creation on ext4.

## Kernel permission denial during compaction publication

At `73bc3b6`, [macOS/APFS and Docker Linux/ext4](maintenance-space-exhaustion.md#kernel-permission-denial-at-exchange-and-cleanup)
both returned kernel `EACCES` at exchange and unlink. The original image
remained canonical after exchange denial. The compacted image remained
canonical after unlink denial, and the old file survived at the scratch
name. Each reopened at revision 212 with all 64 retained roots before the
directory regained write permission. Both retries matched the compacted
control byte for byte. Actual namespace space exhaustion and delayed
writeback remain open in F10.

## Native append writeback failure and recovery

At `fdb3ff2`, the [ext4 writeback profile](native-writeback.md) passed on
Docker Linux arm64 and hosted Ubuntu x64. An isolated block-device fault
returned kernel `EIO` during the append `fsync`. The live writer
required recovery. Fresh processes reopened current revision 3 after
remount and revision 4 after retry and a second remount, both with
retained revision 2. The acknowledged file prefix remained byte-identical.
The audit verified the exact fixture, both remounts and resource cleanup.
This extends F03 to real pre-publication writeback failure. Native failures
at slot, witness and maintenance barriers remain open.

## Native writeback failures at root and witness publication

At `2b9f00f`, the [three-barrier ext4 profile](native-writeback.md#root-slot-and-witness-results)
passed on Docker Linux arm64 and hosted Ubuntu x64. Both root-slot and
witness `fsync` failures returned `OutcomeUnknown` and poisoned the live
writer. The root-slot fault reopened revision 3 and retried to 4. The
witness fault reopened revision 4 without its witness. A writable
reopen repaired just the witness, and the second remount verified
revision 4 with no repeated mutation. Retained revision 2 survived all
cases. The independent checks confirmed the raw images, exact source,
fixture and resource cleanup. Native maintenance writeback and physical
interruption remain open.

## Native near-cap maintenance copy writeback

At `e21d081`, the [maintenance ext4 writeback profile](maintenance-space-exhaustion.md#kernel-writeback-eio-during-near-cap-maintenance)
passed on Docker Linux arm64 and hosted Ubuntu x64. Backup, restore and
in-place compaction returned kernel `EIO` at the first copy-data `fsync`.
The failed destinations had full length with invalid header, slot and
witness regions. Both input images reopened at revision 212 after
remount, with all 64 retained roots. Retrying produced the exact verified
backup bytes and preserved the failed outputs. A final remount verified
source revision 213 and backup revision 212, each with retained history.
The audit checked the exact input source, fixture, preload library and
output images. Later maintenance sync errors, namespace space exhaustion
and physical power interruption remain open.

## Native maintenance root-slot and witness writeback

At `c902334`, the [maintenance metadata writeback profile](maintenance-space-exhaustion.md#kernel-eio-at-maintenance-root-slot-and-witness-flushes)
passed on Docker Linux arm64 and hosted Ubuntu x64. Kernel `EIO` at the
slot and witness flushes returned `OutcomeUnknown` for backup and restore
and `Io` for in-place compaction. The slot outputs failed root selection.
The witness outputs verified revision 212 and all 64 retained roots with
the witness absent. Explicit admin backup and restore from an inspected
unwitnessed output created byte-identical witnessed copies. The canonical
source and good backup stayed valid, and all retries matched the good backup.
Subsequent metadata sync, replacement and cleanup faults, namespace space
exhaustion, and physical power interruption remain open.

## In-place compaction graph lifetime

At `438d9b2`, [in-place compaction](compound-resource-envelope.md#in-place-compaction-graph-lifetime)
releases the source graph and both sets of serialization caches before
verifying the compacted target. A native regression checks both leases
through the two verification reads. Twelve compactions of identical inputs
produced byte-identical outputs. Both 24-cycle workloads passed all state
oracles. The isolated macOS run used about 48 MiB less peak RSS, and the
mixed candidate run peaked about 77 MiB higher. That leaves the deployment
RSS gate open. Hosted ext4 passed all three copy writeback barriers on
the updated engine.

## Short-lived offline maintenance

At `b377d37`, the [admin CLI](operations.md) exposes in-place compaction on
macOS and Linux. A subprocess regression verifies the source lease, exact
same-input bytes and all retained roots. The [paired isolation workload](compound-resource-envelope.md#short-lived-maintenance-processes)
reuses the existing near-cap oracle and budgets. On macOS, the main worker
sampled 73,216 KiB peak RSS with short-lived helpers and 1,446,816 KiB with
in-process maintenance. The largest helper high-water mark was 115.0 MiB.
The two 24-cycle runs took 106.86 s and 105.56 s respectively and ended at
revision 980 with all 64 retained roots. On Docker Linux/ext4, the main
worker sampled 69,300 KiB versus 127,032 KiB. The largest helper high-water
mark was 112.0 MiB. The Linux runs ended at the same revision and root
count within 0.35 s of each other. Aggregate memory and deployment budgets
remain open.

## Ext4 compaction file metadata writeback

At `47f674c`, the [ext4 journal fault](maintenance-space-exhaustion.md#kernel-eio-at-compaction-file-metadata-sync)
returns kernel EIO at the file metadata sync before in-place exchange
on Docker arm64 and hosted Ubuntu x64.
The canonical file and backup keep their bytes, and the scratch reopens
witnessed at revision 212 with all 64 retained roots. After remount the
scratch has its previous mode `0600`. The exact retry preserves the
canonical mode `0640` and the failed scratch. The final source reopens
at revision 213 and the backup at 212. Namespace replacement, cleanup
and physical device faults remain outside this result.

## Ext4 compaction directory writeback

At `bcbae97`, the [ext4 directory fault tests](maintenance-space-exhaustion.md#kernel-eio-at-compaction-directory-syncs)
return `OutcomeUnknown` for kernel EIO after both a successful exchange
and a successful unlink on Docker arm64 and hosted Ubuntu x64. After
remount, the exchange case has the original
file at the canonical path and the compacted file under the scratch name.
The cleanup case keeps the compacted file canonical and restores the old
scratch entry. Both open every root at revision 212 and retry to the exact
compacted image. The final source reaches revision 213 with all 64 retained
roots. This closes two directory sync cases. Namespace space exhaustion,
remaining file sync faults and physical device tests remain open.

## Ext4 compaction publication at block and inode exhaustion

The [ext4 namespace exhaustion profile](maintenance-space-exhaustion.md#ext4-compaction-with-no-remaining-user-blocks-or-inodes)
at `3acc7f8` fills a private volume after the compacted replacement is
durable on Docker arm64 and hosted Ubuntu x64. Unprivileged writes and
an exclusive create return kernel ENOSPC.
The real exchange and unlink have zero available blocks and inodes.
Compaction succeeds and remount verifies the exact compacted bytes,
mode `0640`, no scratch, and all 64 retained roots at revision 212.
The next commit survives remount at revision 213, and the backup remains
at 212. This is scoped to ext4 and to an already-durable replacement.

A preliminary macOS APFS probe on a private 256 MiB image received kernel
`ENOSPC` from the real exchange syscall. The near-cap engine case still
needs to verify both images after the refusal, release space and retry.

## APFS kernel ENOSPC during compaction exchange

The [near-cap APFS profile](maintenance-space-exhaustion.md#apfs-enospc-at-compaction-exchange)
at `9fe5035` receives `OutcomeUnknown / Exchange / DiskFull / 28` after
the replacement is durable. The canonical inode and the scratch retain
their exact bytes. The full-volume reopens verify all 64 retained roots.
After releasing ballast, retry publishes the exact compacted bytes in a
fresh canonical inode. The scratch and canonical image verify again after
reattach. A fresh commit reaches revision 213. The native arm64 check passed
and hosted macOS was queued. A separate small APFS pilot completed unlink
and directory sync after filling the volume after exchange. Near-cap APFS
cleanup remains open.

## APFS compaction cleanup at allocation exhaustion

At `e9cd705`, the [near-cap cleanup profile](maintenance-space-exhaustion.md#apfs-compaction-cleanup-after-allocation-reaches-enospc)
fills a private APFS volume after durable exchange. The allocator returns
kernel ENOSPC before unlink. Unlink and the final syncs succeed. After
remount the compacted image is canonical, matches the backup byte for
byte, and has no old scratch entry. The volume gains 66,121,728 available
bytes with the ballast still in place. The next commit reaches revision
213 with all 64 retained roots. The native arm64 run and the exchange
refusal regression passed. Hosted macOS was queued.

## Paired process-group RSS during near-cap maintenance

At `9b234a7`, the [paired workload](compound-resource-envelope.md#paired-process-group-rss-during-maintenance)
samples the leader and other processes in its group together. On macOS
arm64/APFS, sampled aggregate peak RSS was 3,600,880 KiB in-process and
181,552 KiB with helpers. On Docker Linux arm64/ext4 it was 126,232 KiB
in-process and 176,532 KiB with helpers. Each run completed all 24 cycles
and reopened revision 980 with 64 retained roots. Both raw image
comparisons allow only the eight last-write stamps and the resulting
DATA checksum differences. Physical footprint and owner deployment
budgets remain open.

## Near-cap width, depth and write count

At `c4e437b`, the [breadth workload](compound-resource-envelope.md#default-width-depth-and-write-count-near-the-image-cap)
combines 4,096 records, a shared depth-64 value with a 4,096-entry map,
1,024-write transactions and 64 distinct retained DATA roots. On macOS
arm64/APFS and Docker Linux arm64/ext4, the 63,574,016-byte source rejects
another full batch without changing any byte. Backup, restore and in-place
compaction agree byte for byte at 58,523,648 bytes. The same batch fits there.
In the simulator, loss of the slot write reopens revision 133 and loss of the
witness write reopens and stabilizes revision 134. Every case checks the
current view and all 64 retained views.

## Concurrent full-width drafts and interrupted publication

At `791164f`, the [concurrent breadth workload](compound-resource-envelope.md#full-width-drafts-during-a-native-commit)
keeps three 1,024-write drafts and 65 pinned views live through a native
append sync. The first draft acknowledges revision 134. The overlapping
draft conflicts. The disjoint draft hits the image cap and leaves the
same bytes. A new full-width draft using a shared scalar acknowledges
revision 135, and reopening verifies all 64 retained roots. macOS/APFS
and Docker Linux/ext4 agree on every observed revision and state digest.
Five additional simulated tears cover a partial append and the prefixes
immediately before and through the slot and witness checksums.

Both hosted Windows jobs at `85f6d78` failed strict Clippy because the
new breadth oracle was compiled into a binary that never uses it.
The oracle now compiles on Unix alongside its caller and tests.
The warning failure was reproduced locally. Workspace Clippy with all
features and targets passes for the MSVC target with Rust 1.99.0.
The hosted minimum-Rust rerun passed at `b131f84`.

## Snapshot acquisition during durable publication

At `17f7c47`, the writer mutex remains held through durable installation.
Snapshot acquisition, retained lookups and new draft acquisition use the
acknowledged-state lock in shared mode during I/O. The regression first
reproduced the old reader timeout, then verifies the old visible state
while the writer is paused and the reopened state after an adapter unwind.
The native near-cap fixture acquires all 65 views after pausing the writer
and verifies them before resuming it. It still reopens revision 135 with
all 64 retained roots. The 17 fixed-identity images match the earlier
revision byte for byte. [Measurements and reproduced cases](compound-resource-envelope.md#fresh-snapshots-during-durable-publication)

The macOS workspace passed 653 tests with six registered ignores.
The macOS ThreadSanitizer concurrency run passed all eight tests with
nightly-2026-11-12 and an instrumented standard library. Docker Linux
passed 57 targeted tests with one registered ignore, including the
separate follower durable acknowledgment case. Strict Clippy passed
locally and for the Rust 1.99.0 MSVC cross-target.

The hosted Windows x64 minimum-Rust job passed at merge commit `44d64b5`,
which includes the branch at `59010be`. The engine and concurrency test
blobs match that branch. Debug and release both pass the paused-sync
regression and the serialization image controls. The job also verifies its
exact delivered DLL through the 134-cell trace. Its evidence SHA-256 is
`45c00654d8cada3cd30b8565371e56b0a3135ca4dc0ac6a7339441e7890e88cf`.
[Hosted Windows minimum-Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43771782032/job/132989065859)

The native Windows job also passed its NTFS compatibility, exact-DLL
publication fault, exhaustion and workspace checks for that branch.
[Hosted native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43771782032/job/132989065899)

## Sustained snapshot acquisition under full-width writes

At `48e2e6d`, both platforms run the same eight-cycle workload against
`b131f84` and the lock split. Each run acknowledges 384 full-width commits
and reopens revision 517 with all 64 retained roots. Snapshot acquisition
p99 falls from 33.924 ms to 0.417 µs on macOS/APFS and from 65.972 ms to
1.292 µs on Docker Linux/ext4. The candidate completes more reads and
verification scans. Durable commit p99 increases from 37.422 to 47.008 ms
on macOS and from 73.725 to 91.139 ms on Linux. The independently replayed
reader state and all cycle checkpoints pass. The 17 resource controls
and strict Clippy pass on both platforms.
[Paired results and raw samples](compound-resource-envelope.md#sustained-fresh-snapshot-acquisition)

## Fixed-arrival snapshot queueing

At `ece552a`, the paired workload completes all 49,152 scheduled
reads per run at a nominal 8,000 arrivals per second, while preserving
the three-writer, 384-commit schedule. Full response p99 falls from
134.004 to 5.590 ms on macOS/APFS and from 18.914 to 9.399 ms on Docker
Linux/ext4. Acquisition p99 falls to 0.584 µs and 1.292 µs, respectively.
The full responses include queue wait, dispatch and read checks. Durable
commit p99 moves from 37.825 to 35.940 ms on macOS and from 28.911 to
32.565 ms on Linux. All four runs reopen revision 517 with the same
current and retained state and the same checkpoint lengths.
[Schedule, measurements and preserved traces](compound-resource-envelope.md#fixed-arrival-snapshot-queueing)

## Sampled follower progress and catch-up observations

At `444b0eb`, sampled authenticated polling reports the revision gap,
monotonic age of the last accepted durable receipt and time between
observing an outstanding revision and seeing it reached. A failed sample
leaves the last accepted receipt available as history and keeps the
enrollment, revision and digest checks for future polls.

macOS/APFS and Docker Linux/ext4 pass the ten progress controls and the
real TLS scenario. The follower reopens at revision 3 after the lost
ship reply. After the primary advances to 4, both sampled polls report
a gap of one, and a later authenticated poll confirms catch-up to 4.
Final verification preserves retained revision 2. Windows x64 strict
cross-Clippy passes. The native x64/NTFS rerun at PR head `80433c4` passes
the sampled scenario, with both scheduled polls reporting a gap of one
before catch-up to revision 4. Deployment catch-up targets remain open.
[Operator contract and evidence](replica-progress.md#sampled-polling)

## Embedded live primary capture and progress

At `d5fdbb5`, `Primary` can capture and poll using the application's open
`Database`. The live copy pins one acknowledged revision and retention catalog
before releasing the source locks. A native test advances the primary from
revision 4 to 8 during a paused destination sync. The revision-4 image remains
byte-identical to the offline copy, including retained revision 2. The follower
reports durable revision 4 independently, then reopens at revision 8 after
receiving the second image. Copy budget and destination sync failures leave the
source unchanged and allow a successful retry.

Native macOS all-feature workspace tests and Clippy pass, including 16 tests
under ThreadSanitizer in the replication and concurrency suites. Exact-source
Docker Linux/ext4 passes 191 tests and strict core Clippy. Windows x64 strict
cross-Clippy passes. The native Windows minimum-Rust job passes the embedded
scenario in debug and release at PR head `c9746c1`. Deployment-scale lag and
resource qualification remain open.
[Embedded API and verification](replication-operations.md#live-export-and-polling-from-an-embedded-primary)

## Authenticated live replication over an accelerated month

At `8539e7e`, a native macOS primary ships 31 snapshots over pinned mutual TLS
to the regular Docker Linux/ext4 follower. The writer retains one daily root
and commits a heartbeat during each of the 30 in-flight offers. Fresh polls
recover all four dropped ship replies. Before the last shipment the primary
and follower report revisions 93 and 92. Both reopen at 93 with all 31 retained
roots, and the final selected image matches the 36,851,712-byte export.

Across 30 daily samples, the p95 verified capture takes 315.796 ms and the p95
shipment takes 279.809 ms. The p95 wait from upload flush to the first reply
byte takes 176.276 ms. The sender peaks at about 663 MiB RSS with
default limits. Follower memory, disk-only installation timing, WAN behavior
and deployment budgets remain open.
[Workload, reproduction and evidence](live-replication-month.md)

## Segmented staging for fresh images

At `a39de6c`, 64 KiB append segments replace the large contiguous staging buffer
for fresh images. They preserve exact object bytes, protected-region write
boundaries and all three durability syncs. The fixed revision-93/31-root copy
has identical bytes on macOS/APFS and Docker Linux/ext4. The same 64 MiB copy
budget rejected the baseline and admits the candidate. Sixteen repeated
macOS exports peak at about 103 MiB RSS, compared with 630 MiB in the paired
baseline. The Linux phase RSS samples are nearly equal.

The authenticated month replay checks each durable receipt, all 31 retained
roots and the exact selected image after reopen. Its macOS sender peaks at
about 106 MiB RSS, compared with 663 MiB previously. The macOS workspace and
targeted Docker Linux tests and strict Windows cross-Clippy pass. The native
Windows x64/NTFS run at `d2ed354` confirms the staged-budget and byte controls,
both golden histories and the live-overlap test in debug and release.
[Staging protocol, regression controls and results](fresh-image-staging.md)

## Absolute deadlines on authenticated application streams

At `d1dec60` the shared TLS stream checks the existing socket deadline
after handshake and before buffered application I/O. The preceding build
accepted an expired read, flush and write in the pinned loopback control.
A real stalled revision 5 upload preserves the exact revision 4 receipt and
retained revision 2 until the same capture is retried. Both apps pass 45
tests in each of debug and release on macOS and Docker Linux, with strict
Clippy on both. Windows MSVC cross-links all seven test programs. Native
Windows execution and sustained adversarial admission remain open.
[Deadline regression, transfer results and reproduction](shared-app-tls.md#deadline-checks-on-buffered-tls-io)

## Bounded snapshot follower admission

At `8127de3`, four TLS handshakes and four queued authenticated channels
feed a single follower worker. The process test polls a durable receipt
while an earlier raw connection stalls. Separate tests saturate each
limit and verify cancellation after a worker error. The accelerated
macOS-to-Linux month completes 31 installs and 32 polls with the stalled
socket still open. Reopening verifies revision 93, all 31 retained views
and the exact selected export.
[Admission replay and platform results](live-replication-month.md#bounded-admission-with-a-stalled-tls-handshake)

At `7293df9`, a full stderr pipe no longer pins the follower's network
workers. The native Linux run closes 19,320 excess connections across
two handshake-saturation cycles and one authenticated queue cycle. The
process returns to its baseline descriptor and thread counts. Revision 4
and retained revision 2 survive until retry installs revision 5. After
the Windows CI cancellation timeout at `9859b73`, the listener switches to
checking cancellation between bounded socket waits. Both Windows compiler
profiles cross-link the change. Native Windows execution, WAN behavior and
deployment fairness remain open.
[Repeated overload, Windows diagnosis and reproduction](follower-overload.md)

## Linux follower installation and large-snapshot interruption

The authenticated month replay at `a6393e0` measures 68,120 KiB follower RSS
high-water through the last installation. Across the 30 daily installs, p95
image sync is 9.549 ms, hash readback 80.764 ms, graph verification 81.922 ms
and manifest selection 0.925 ms. At peak, the two decoded image graphs
account for 66,041,884 requested core bytes.

Two native Linux `SIGKILL` cases use the same saved revision-94 export and
descriptor. Image-sync interruption reopens the byte-identical revision-93
selection. Interruption after the manifest commit reopens revision 94. Both
validate all 31 retained roots. A fresh TLS poll and a duplicate shipment
recover the same revision-94 receipt, with no manifest or selected-byte change.
The fresh-image allocation sweep covers 39 failure allowances before any
destination write and verifies exact live-charge rollback.
[Method, durable outcomes and raw evidence](follower-installation-profile.md)

## Linux follower writeback and recovery

The `af2b457` release CLI passed four native ext4 writeback fault cases on
each manifest parity over pinned mutual TLS. Image, append and root-slot
errors reopen follower revision 4. Witness errors leave an unwitnessed
manifest root for follower revision 5. A second witness `EIO` prevents the
server from listening. After recovery succeeds, the first authenticated
poll returns revision 5. Each case preserves retained revision 2, the
exact selected bytes and the separation between local and follower
acknowledgments. Retries and duplicate transfers reconcile the same saved
capture. The Linux run passed 42 focused release tests. Other platforms
and device power loss retain separate gates.
[Fault boundaries, receipts and reproduction](follower-installation-profile.md#kernel-writeback-eio-during-follower-installation-and-recovery)

At `9ede235`, eight ext4 journal faults cover both staged-file syncs and
the parent-directory sync with a previously empty or reused inactive
filename. Each case keeps follower revision 4 selected and retained
revision 2 intact, even when the complete new file survives remount.
Retry returns the exact revision 5 receipt and another remount preserves
both image files.
[Journal fault matrix and reproduction](follower-installation-profile.md#ext4-journal-errors-during-follower-staging)

At `f5d3650`, 11 ext4 sync faults and three process interruptions during
enrollment produced no receipt. An old directory could start only if
the enrollment row survived. Its authenticated poll then reported an
empty follower after witness repair. Every fresh-directory enrollment
accepted the same saved revision 5 export, preserved retained revision 2
and returned the exact receipt after another remount.
[Enrollment fault matrix and reproduction](follower-installation-profile.md#interrupted-follower-enrollment-on-ext4)

At `0be5d61` a follower with 81 authenticated installs reaches its
manifest admission threshold at 1,044,480 bytes. Eight ext4 writeback errors during
compaction preserve the exact revision 84 receipt and retained revision 2.
The manifest remains at the old size before durable exchange and
at 32,768 bytes after the later failures. Repeating compaction enables
revision 85, whose exact receipt survives remount. Inactive cleanup survives
a permission denial and can safely repeat after an ext4 journal fault
restores the inactive filename. Other platform pairs and physical
device faults retain separate gates.
[Maintenance fault matrix and reproduction](follower-installation-profile.md#ext4-writeback-errors-during-follower-maintenance)

## CRC-64 word verification and authenticated recovery replay

At `e1fd1db`, the checksum processes eight-byte words with tables derived from
the original polynomial. The paired 16-inspection probe runs in 0.529–0.540 s
on macOS and 0.551–0.638 s on Docker Linux after the change. All fixed-input
exports still have the same bytes. The authenticated Linux replay reduces graph
verification p95 from 81.922 to 31.854 ms. Its sync observations are higher.
Both interruption boundaries recover the same revisions and exact receipts
with every retained root verified. The native Windows minimum-Rust job at
`bf246aa` passed the CRC, golden byte and staged-budget controls in debug and
release. Deployment latency targets remain open.
[Compatibility evidence, benchmarks and checks](crc64-performance.md)

## Bounded coordinator admission and dispatch

At `6849ef6`, the loopback coordinator admits eight sockets and eight queued
commands. A single database worker applies complete commands in queue order.
A native regression commits revision 4 while an unfinished request holds a
connection. At saturation the ninth connection receives Busy, and reopening
preserves revision 3 and the empty slots. Queued expiry and dropped admission
receivers skip database work. A journal resumes its exact staged intent after
Busy and acknowledges one commit. macOS and Linux rerun the native receipt
capacity tests and both 1,152-write maintenance workloads.
[Admission protocol, restart controls and evidence](coordinator-admission.md)

## Coordinator graceful stop at a native publication boundary

The native Windows minimum-Rust run at `e1065dd` passes the earlier admission,
deadline and journal retry controls in debug and release. At `56b8f2e`, the
macOS/Linux coordinator handles `SIGTERM` and `SIGINT` and releases its file
lease after its workers finish. The ext4 overlay pauses after append sync and
keeps revision 3 selected while a second complete command queues. SIGTERM
closes the listener with the lease held. Releasing the pause produces the
revision-4 receipt, and restart replays it with the queued slot empty.

macOS and Linux pass both extended maintenance cases, and macOS
ThreadSanitizer passes the service and operator controls. Windows cross-Clippy
passes. The later native Windows Ctrl+Break and dispatched-versus-queued
tests pass in debug and release at tested merge `5b0254c`. Service-manager
shutdown retains its own gate.
[Stop behavior, phase checks and reproduction](coordinator-shutdown.md)

## Segmented append retry at the exact image cap

The `d2cc402` full-width workload passes on macOS/APFS and Docker
Linux/ext4. Prefixes at and one byte below the alignment cutoff allow
the 1,024-key retry to fill the 64 MiB image. An interrupted witness
leaves revision 134 unwitnessed, and reopening repairs it while
preserving all 64 retained roots. One byte above the cutoff rejects
the retry with `Limit` before a write. A verified compact copy
preserves the source and lets the same transaction acknowledge revision
134. A mutation that ignores the physical tail fails the new offset
assertion.
[Cutoffs, outcomes and reproduction](compound-resource-envelope.md#retry-after-a-segmented-append-tears-near-the-image-cap)

## Client journal exhaustion and exact receipt recovery

At `f239320`, Linux tmpfs with zero available bytes rejects the
journal's staging write and leaves coordinator revision 3 untouched.
An interrupted client then leaves an exact pending intent. Once the
coordinator commits revision 4, the full journal can reopen and verify
that receipt but cannot save it locally. A second full-space retry
preserves both images. Freeing space lets the journal save that same
receipt while the coordinator remains at revision 4. The full-space
case passes in debug and release. The authenticated follower's two
existing full-space cases also pass with the shared fixture.
[Journal states, proof and reproduction](coordinator-journal-check.md#client-journal-exhaustion-on-linux)

## Exact metadata and repeated recovery fuzzing

At `8acf944`, the crash oracle predicts exact root and witness bytes,
checks both selected revisions and runs up to three failed recovery
attempts after publication interruption. After a failed open it verifies
the whole image and the read-only revision and witness result. Both
deliberate engine mutations fail the new deterministic replay. macOS
and Docker Linux pass 29 stable replay tests each. The macOS ASan
campaign completes 96,962 executions with no reported finding.
[Boundaries, mutation results and reproduction](fuzz-repeated-recovery.md)

## Private-delivery benchmark binding and APFS counters

The `0fe8ff7` delivery verifier can bind retained microbenchmark
samples to the same immutable source as the four package lanes.
It recomputes the summary and rejects a changed summary even when its
enclosing checksum is updated. The historical matrix output stays
compatible when the optional benchmark is omitted.
[Source and measurement verification](private-delivery.md#retained-benchmark-evidence)

The `487a786` APFS controller bases full-space checks on an actual
refused 4 KiB allocation and exact ballast accounting. It repeats the
allocation after fresh opens. The reported free-byte counter remains
an observation. This corrects a hosted failure with 11,735,040 bytes
reported free after kernel `ENOSPC`. An explicit counter-offset
control reproduces the old failure, and the updated controller passes
that control plus exact-source copy, exchange and cleanup profiles
with ordinary counters.
[Counter control, results and evidence](maintenance-space-exhaustion.md#reported-apfs-availability-after-a-refused-allocation)

## Mixed-version macOS-to-Linux upgrade and simulator checks

The optional `snapshot-cli-upgrade --docker-image` flow passes both
supported version directions with native Mac clients and a persisted
Linux ext4 follower. It reopens the exact selected images with both
versions' fixtures and repeats a successful shipment without changing
the receipt or follower bytes.
[Execution and source-bound artifacts](snapshot-cli-upgrade.md#recorded-mixed-os-result-2026-11-16)

The simulator's sparse durable-tear allocation regression exercises the
durable-image reservation failure while checking both images, pending
writes and lease. Updating the follower's empty-prefix byte oracle
restores agreement with the corrected zero-byte crash semantics.
Full workspace debug runs pass on Mac and Docker Linux, with their
separate platform counts and source records.
[Decision pair and validation](decisions/simulator.md#executed-validation)

## Four-platform delivery checkpoint and retained benchmark/fuzz binding

The strict delivery matrix passes at tested merge
`7e0e44f98809b5a82a223604f05425dae3c9ab2b`, whose branch parent is
`8ddf502b906befe2ad0364ec2246a309d06752bf`. Its source archive SHA-256 is
`c9b156fd4025a00d38351151e53a71358fac1ffcf682aa6c3c8b1e5325fc7d07`.
Rust and Cargo 1.99.0 pass debug and release workspace tests on macOS
arm64/APFS (698 passes and six skips per profile), Docker Linux arm64/ext4
(734 and eight), hosted Linux x64/ext4 (734 and eight) and hosted Windows
x64/NTFS (562 and six).

All 16 packages pass feature masks 0, 1, 2 and 3, C11/C++17/Odin consumers
and relocation checks. The combined packages also pass fresh Rust source
consumers and exact 134-cell traces. Hosted archive digests, payload hashes,
compiler identities and filesystem details are retained with the
[source-bound checkpoint](private-delivery.md#four-platform-checkpoint-at-7e0e44f).

The `6eb5f1a` verifier binds three retained macOS compaction microbenchmark
samples and an all-22-target ASan smoke to this same source. The benchmark
uses Rust 1.99.1. The smoke records 275 actual executions with requested
1-run/1-second bounds, including seed initialization. The combined report
SHA-256 is
`a38adfb4e29130319bd2adfffe10b81929d604d0b9c2c85c2ae0584412a5bb23`.
The optional `--benchmark` recomputes summaries from raw measurements;
`--fuzz` checks the complete source/lock/seed and target inventories,
successful ASan commands and process cleanup, empty artifact directories,
and completed counts from matching retained logs. Changed counts and
missing targets reject. Omission preserves the existing report fields.

The later [extended campaign](fuzz-qualification-7e0e44f.md) passes all 22
targets with 1,442,896 actual executions and a separate 29-test stable replay.
Its integrated strict report SHA-256 is
`a70f827e3e846aa7de73767f7258d01db3ab250a1fb4aabf08cd0de749c77cbc`.
All 13 Engine jobs at this tested merge also pass, including macOS workspace
ASan/TSan (698 passes, six skips each), calibrated Linux x64 C/Rust ASan and
the scoped macOS library coverage job. The retained campaign sets no
minimum-duration policy. Deployment performance
budgets, supported profiles and versions, device assumptions, final-candidate
reconciliation and distribution approval remain separate gates.

## Administrative recovery and service output rehearsal

Tool checkpoint `615f880b1d25176bef3122d98463889c7a0e0a95` adds
`cargo xtask incident-recovery` and two shared-fixture service diagnostic
regressions. Engine, typed, macro and service runtime source is unchanged.
The [incident rehearsal](incident-recovery-drill.md) passes on macOS/APFS
and Docker Linux arm64/ext4 with the retained exact-`7e0e44f` CLI binaries.
Each run has 38 shared-supervised command/service records and 129 verified
payloads. Original and backup bytes stay unchanged; restore preserves current
21 at revision 4 and retained 11 at revision 2. An older coordinator head
rejects journal reconciliation; the selected coordinated restore verifies the
exact receipt before a subsequent acknowledged edit. Reading a completed
journal's local acknowledgment is distinguished from remote duplicate replay.

Independent review corrected the backup oracle to capture every backup before
its first restore. Adapter controls also reject a wrong exit, wrong category,
unexpected success output and output overflow. Root verification passes 207
xtask unit tests, seven integration tests and one explicit ignore, plus native
and Windows MSVC cross-target strict Clippy. The Windows check executes no code.

The [service canary regressions](service-diagnostics.md) pass on native macOS
with Rust 1.99.1 and owned Docker Linux/ext4 with Rust 1.99.0. Both inspect
complete stdout/stderr, useful categories/counters and authoritative file bytes.
The Linux tests use exact `6eb5f1a` plus three pinned test/helper files; the
incident follow-up uses the separately pinned six-input overlay. Their evidence
retains those actual source identities. Owned containers and volumes are
removed and authoritative inventories verify absence.

The [candidate release notes](release-notes-candidate.md) record boundaries,
named compatibility transitions, operational limits and remaining release
gates. Uniform structured service diagnostics, operator handoff, other deployed
profiles, pending/uncertain outcomes, physical durability, support commitments
and final-candidate approval retain their separate requirements. Crates remain
unpublished.

The local archive
`target/archived-proof/operational-qualification-615f880.tar.zst`
restores all 1,951 indexed files with matching checksums. SHA-256:
`03a5c88b1bb998bb0dab42863e421acc2f21435d6351ff3778b22a3ff5474dab`.
It retains both incident reports, source archives/overlays, actual CLI/runner
and consumer binaries, Mac test/Clippy logs, and Docker test/cleanup evidence.

After verifying both restored archives, cleanup retired 17 owned temporary
trees/logs and three completed worktrees. It checked archive digests, ownership,
devices and symlinks before moving any tree into an isolated retirement
directory. Both retained archive digests still match after cleanup. Available
disk space increased from about 53 to 63 GiB. Recorded `/private/tmp` run paths
are historical locations; recover those payloads from the indexed archives.

## Generated validation and migration admission follow-up

The [T7/T8 controls](decisions/typed-runtime.md#t7-emitted-field-validation-and-migration-version-admission)
reuse the typed runtime suite to verify generated nested-nullability validation,
both old-model migration admission guards, newer raw-row rejection and the
current-version conversion skip. The suite passes 19 tests in debug/release
with Rust 1.99.1 and targeted strict Clippy. Rejected writes preserve preceding
staged work's rollback, current and retained catalog/schema/index/primary state,
and durable bytes. Callbacks and exact errors distinguish the version paths.

Five isolated omissions compile and fail their intended runtime assertions in
both profiles after passing baselines. Each case uses a distinct Cargo target
with incremental compilation disabled; the contaminated initial shared-target
attempt is retained and excluded. Generated validation is qualified as emitted
call propagation and omission sensitivity, without a same-generated-function
MC/DC claim. The two migration API/callback instantiations keep separate scope;
the skip-guard mutant stops in the all-row instantiation first.

No runtime source or new test boilerplate was needed for the skip follow-up.
Four typed guard records move from E to P; the unchanged 315-record ledger now
has 49 E and 48 P records. This is a scoped manual ledger update, not compiler
MC/DC or whole-module completion. Root independently restored and checked the
50-payload T7 and eight-payload T8 archives under `target/archived-proof`.

## Hosted verification of the operational checkpoint

Both [Engine](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43857550408)
and [bounded fuzz](https://github.com/qxuken/miniature-octo-happiness/actions/runs/43857550556)
workflows pass all 14 jobs for head
`bbcf68dcfbb1246e24ed2a2cb80b1d12da12c21c`, tested as merge
`6d638b3db5931032e9b743d3c7d56ce06cdea281`. The pre-structured diagnostic
canaries pass debug/release on macOS, Linux and Windows, including the minimum
compiler and relevant sanitizer jobs. Linux minimum passes 739 tests with eight
skips per profile; Windows minimum passes 567 with six. The bounded campaign
records 20,739 actual executions across all 22 targets and 244 seeds, with all
26 process cleanup checks passing. No rerun, cancellation or fix was needed.

`target/archived-proof/hosted-ci-bbcf68d.tar.zst` retains all 14 terminal logs,
five digest-verified artifact ZIPs and exact source/job metadata. Root restoration
checks all 54 indexed files. Archive SHA-256:
`58a036ad3235b8b48e96995c947acbe27ec5e643efe36398f7e20948e1ced2db`.
This checkpoint predates the opt-in structured API and the T7/T8 additions;
it supplies no qualification claim for those later changes.

## Opt-in structured service diagnostics

Code checkpoint `e195e068f38025374203ae2eba60975bd1857789` adds leading
`--diagnostics=json` to both TLS CLIs. The [closed-field API](service-diagnostics.md)
caps records at 1 KiB, captures actual storage context and defers Study incoming
diagnostics without worker output. Default text, original error/downcast and
retry behavior, wire protocol and acknowledgment contracts remain unchanged.

A lost terminal reply followed by connection refusal now has an explicit
regression: the diagnostic remains unconfirmed, while independent reopen/poll
finds the exact durable revision-4 receipt and retained revision 2. Reusing the
same export returns that receipt without another manifest publication.
Root review also found and fixed a fuzz build integration regression by restoring
the pure protocol module; no diagnostic shim or TLS dependency entered fuzzing.
Parallel process fixtures exposed a coarse-clock root collision, fixed with a
per-process atomic serial. The reproduction failures lived in tool output;
the retained final reports record the passing corrected profiles.

Clean-`e195e06` macOS debug/release each pass 68 app tests and strict Clippy.
Final Docker Linux arm64/ext4 passes 69 with one registered tmpfs-only skip per
profile, plus strict Clippy. The Linux profile freezes `bbcf68d` plus 14 exact
runtime/test inputs; those hashes match the committed implementation. Both
platforms pass locked/offline fuzz library checks, 29 deterministic replays and
100-execution `peer_transport` ASan smokes with unchanged inputs and cleanup.
These smokes establish integration, without a sustained campaign claim.

`target/archived-proof/structured-diagnostics-e195e06.tar.zst` retains final
Mac/Linux proof, the explicitly pre-fix Linux profile, selected app executables,
source/overlay inputs, smoke evidence and cleanup records. Fresh restoration
verifies all 2,074 indexed files. Archive SHA-256:
`1b026cb1db389771b457e205149e3df27bf75afff196e5d9b6bb216c034b58fe`.
Snapshot live peer-error retrieval, original worker native context, deployed
sinks, native Windows and final-candidate qualification remain explicit gates.

## Typed ownership, primary-ID and stored-kind admission

The [T9 controls](decisions/typed-runtime.md#t9-typed-ownership-primary-ids-and-stored-field-kinds)
reuse the typed runtime suite to distinguish foreign-table admission from a
later missing-catalog lookup, directly exercise zero primary-ID rejection, and
separate the stored-kind guard from a later scalar decoder rejection. Exact
errors expose omissions that a category-only assertion would mask. Rejected
drafts discard preceding edits and preserve current/retained catalog, schema,
index and primary state plus durable bytes. Accepted controls commit their edits.

Each of three isolated guard omissions compiles and fails its intended runtime
assertion in debug and release after passing baselines. Root independently
restored and checked all 32 proof payloads and twelve baseline/mutant outcomes;
the protected archive is `target/archived-proof/typed-admission-703948c.tar.gz`,
SHA-256 `f1cd04f901b124d84fef6ed7b8b157f1e16d20d2ecbe1b4907e8767b316b1cd0`.
The complete suite also passes all 22 tests in both profiles with Rust 1.99.1.
Production runtime, macros, formats and the 315-record denominator are unchanged.
The ledger now has 47 E and 50 P records; this is scoped manual assurance,
without a compiler MC/DC or whole-module completion claim. The foreign-table
negative execution reaches the snapshot-backed instantiation first, and the
stored-kind case qualifies defensive helper compatibility rather than a
supported published descriptor-kind change.

## Outer typed write admission after a caught panic

The [T10 follow-up](decisions/typed-runtime.md#t10-outer-write-poison-admission-after-a-caught-callback-panic)
reuses the existing callback-panic test without adding test or runtime code.
Ordinary caught errors already abort the underlying transaction and would mask
omission of `Store::write`'s outer poison check. The caught panic leaves staged
work active, so suppressing only that outer guard changes exact `Closed` to
`Ok(())`; isolated debug and release runs detect it after passing baselines.
The test verifies current and retained typed rows, unique claims and current
index consistency. Its memory store supplies no durable-byte oracle, and its
accepted/terminal outer closure types differ.

Root restored all 14 proof payloads, checked four command outcomes and bound
the archived inputs to clean `f751c5a`. The protected archive is
`target/archived-proof/typed-outer-poison-f751c5a.tar.gz`, SHA-256
`cd108b695f12ac2b8207c707d280552c54383a506a43020fae3b0551615530d3`.
The unchanged 315-record ledger now has 46 E and 51 P records. The result is
functional omission sensitivity with explicit instantiation limits, not a
compiler MC/DC measurement or whole-module completion.

## Initial structured-API hosted checks and worker context

All 14 hosted jobs pass at head `703948c`, tested merge
`656a25d90c41ca12cd812967eda9ad170c642065`, with no rerun or cancellation.
Both CLIs' default/JSON canaries and lost-reply/refused-reconnect regression
execute on native Mac, Linux and Windows. Minimum compiler profiles pass
756/8 (Linux) and 584/6 (Windows) tests/skips per debug/release profile.
ASan and calibrated TSan each pass 720/6; bounded fuzzing completes 20,849
executions across 22 targets and 244 seeds. The retained 53-payload CI archive
and [source limitations](service-diagnostics.md#hosted-initial-api-qualification-at-703948c)
keep this checkpoint separate from the later worker and typed assurance work.

The snapshot worker now hands safe terminal context across its existing join,
preserving panic/admission/worker error precedence and the original error value.
Each serve/progress exchange starts a fresh scope; nonfatal session failures
remain suppressed without worker output. Current and retained receipt state,
wire errors and the distinction between local commit and follower durability
remain unchanged. Full Mac debug/release app suites each pass 71 tests and
strict Clippy. Linux minimum debug/release each pass six admission controls and
four actual tmpfs ENOSPC scenarios, including reopen at 4/retained 2 while full
and exact retry/replay at 5 after freeing space. The server alone reports its
local `write/disk_full/28`; the sender keeps wire `Io` and unconfirmed outcome.

Root restores all 983 indexed worker-proof files and checks source/lock
stability, 34 bounded process reports, native fault outcomes and retained tested
app binaries. Archive `target/archived-proof/snapshot-worker-context-703948c.tar.zst`
SHA-256: `94e72b0d9585a0f5c620dcb0e2465f88eee3cf6f6ac4533c0e73f6f07b197a6a`.
The CI archive `target/archived-proof/hosted-ci-703948c.tar.zst` SHA-256 is
`3e8fa8db1c8e3fdea8744c309a4c646733448067c7ce0f2955a7fb309632ee4c`.
Live snapshot peer-error retrieval stays explicitly deferred; current poll/status
promise durability observations, not suppressed peer-error history. No extra
thread, queue or protocol request is introduced. Windows worker, deployment
sinks and immutable candidate qualification retain separate gates.

## Finite typed admission-guard follow-up

The [T11 controls](decisions/typed-runtime.md#t11-stored-record-identity-and-old-model-insert-admission)
add two tests using existing models and snapshot helpers. A permissive manual
decoder exposes stored-record type admission before generated validation could
mask its omission. Exact `TypeMismatch` also distinguishes that guard from a
later schema incompatibility. The second test keeps an old model handle while
advancing the catalog and verifies fresh insertion rejects before publishing
either the new row or a preceding edit. Current/retained raw collections and
durable bytes stay exact on rejection; accepted controls commit their work.

All six isolated positive baselines pass and six single-guard mutants compile
and fail the intended assertions across debug/release. Complete typed profiles
each pass 60 tests, with one ignored doctest, and strict Clippy passes. Root
restores all 63 proof payloads, verifies fifteen command outcomes and binds the
source archive and three exact mutations. Protected archive:
`target/archived-proof/typed-admission-followup-4039360.tar.gz`, SHA-256
`ffb01a4b6266c1617656bd995fa3c06033590534572df0a8d9b45159a1b3c011`.

This completes the named feasible admission-guard batch for the pinned typed
source, with 54 P and 43 E records out of 315. The remaining 24 loops, thirteen
matches, five already controlled guards and one structural guard retain their
explicit narrower evidence. Boolean/integer/unsigned unique-key dispatch,
individual delegated failures, further generic instantiations, compiler MC/DC
and final-platform qualification remain separate. Production runtime and wire
formats are unchanged; no whole-module completion is claimed.

## Scalar unique-key dispatch

[T12](decisions/typed-runtime.md#t12-boolean-integer-and-unsigned-unique-key-dispatch)
extends the existing Scalars model/test to qualify Boolean, Integer and Unsigned
unique-key paths. Exactly ten independently encoded raw keys and owner IDs
check the writer/lookup pair against the private byte layout. Isolated collisions
for each added field roll back preceding work, and current/retained rows,
lookups and index reports survive MemoryStore reopen. Existing NaN payload and
positive/negative-zero distinctions remain covered.

Focused debug/release and complete typed profiles pass; each full profile has
60 passing tests and one ignored doctest. Strict Clippy passes. Root restores
all 27 indexed payloads and verifies five command outcomes plus clean base and
test-overlay identities. Protected archive:
`target/archived-proof/typed-scalar-index-3db5bcd.tar.gz`, SHA-256
`3ee3b0c59fe2018b08466f97c91e257c7875cf36046709de8a351d10747143f3`.
This closes the named finite scalar dispatch matrix without changing runtime,
dependencies, formats or E/P dispositions. It supplies no native-filesystem,
crash, mutation or compiler MC/DC qualification.

## Current service source attribution and locked dependencies

The [bounded service delta](service-runtime-decisions.md) pins the shared
diagnostic observer, callers and admission code at `3db5bcd`, retaining original
machine IDs and byte ranges. Its two-binary scope has 320 records: 173 scoped
execution mappings and 147 delegated propagations. Eight production and ten
test/evidence inputs match the retained worker qualification. Root restores
all twenty proof payloads and checks 674 source ranges. This supplies current
source attribution without extending historical MC/DC or full-workspace claims;
85 macro/derive blind spots and twelve test exclusions remain explicit.

The [fresh dependency database review](locked-dependency-review-3db5bcd.md)
passes all fourteen exact locks with pinned cargo-audit 0.22.2 against immutable
RustSec `02e2517f`, parsing 1,509 advisories. All reports have zero reported
vulnerabilities/warnings and no ignored/platform/severity filters. Root restores
1,604 proof payloads, and independent review confirms exact lock, database, tool
and report identity. An initial derived count aggregation is corrected from
unchanged raw results and excluded as preliminary. Attribution/license approval,
registry metadata, undisclosed defects and final package review retain their
separate scope. The next coherent step is one immutable candidate bundle;
additional generic E-label sweeps are not a substitute for that qualification.

## Historical 6859 checkpoint and supervisor correction

The immutable source `6859d412405a242f65928a4873bd2e4e0af7c5a1`, tested merge
of branch `d05a056`, passes all sixteen minimum-Rust packages across Mac arm64,
Linux arm64/x64 and Windows x64. Combined/isolated consumers, relocation,
attribution and exact traces pass. Debug/release workspace counts are 728/6
passes/skips on Mac, 764/8 on Linux and 592/6 on Windows. Three seventeen-case
benchmark samples and an all-22-target ASan campaign bind to that same source:
1,448,892 actual executions, 244 unchanged seeds and 29 stable replay tests.
Fresh Mac/Linux administrative and coordinator-local recovery rehearsals each
pass 38 expected outcomes; follower durability remains a separate contract.

The checkpoint is **not all CI green**: thirteen jobs pass, while TSan stops
with 712 passes, one supervisor-control failure and five skips, before later
doctests. The existing detached-session cleanup control reports native `EPERM`.
Its intermediate kernel observations were not logged. All nine newly selected
worker/typed/scalar tests pass; this does not convert the failed job to a pass.

The [supervisor correction](xtask-supervision.md#macos-group-retirement-observation-control-2026-11-16)
first reproduces a feasible delayed-observation failure and an independently
swallowed `EIO` at the existing `Inspect` seam. Only macOS native `EPERM` can
now wait for bounded positive exit and fresh no-live-group proof while the PID
remains reserved. Probe, live-group, late-exit and other error cases fail closed.
Mac debug/release pass 217 xtask tests plus one existing skip; strict Clippy
passes. Linux executes the portable five-reason control, including raw `EPERM`.
Source review and restored 228-payload proof checks pass. No product runtime,
durability barrier, wire format or acknowledgment contract changes.

The historical product archive
`target/archived-proof/private-delivery-6859d41-checkpoint.tar.zst`, SHA-256
`f26329ecae71c2845feb74d9bb44335b3ce2235e2318452eee0396d8dceae7a8`,
restores all 27,256 indexed files. Public strict verification of the restored
sixteen packages, benchmarks and extended fuzz campaign reproduces report
`8872dcadb462ebe256d70009a2de0623d487c3f38fe70419e1a4d799e0fbc90d`
byte for byte. The archive retains the failed CI, actual binaries, source,
corpora, notices, independent reviews and recovery evidence. This source is a
historical checkpoint; the corrected qualification tool needs a new immutable
same-source matrix and full TSan run. Crates remain unpublished.

## Immutable corrected candidate at 7ec2cb5

The [candidate report](candidate-qualification-7ec2cb5.md) binds all sixteen
minimum-Rust combined/isolated packages across four platforms to tested merge
`7ec2cb59b8bba2c9d1dda915f8ee880304fd730c`, tree
`d7cc0023644c2da2fd5526346fa379b9ab3074f0`. Workspace debug/release pass
731/6 on Mac, 765/8 on Linux and 592/6 on Windows (passes/ignored per profile).
Same-source rebuilt-std workspace ASan/TSan and calibrated Linux C/Rust ASan
pass. All fourteen required CI job types pass after one targeted retry of an
unacquired coverage job. Twelve prior successful Engine results are reused,
not reexecuted; the original cancellation and historical failed TSan remain
recorded separately. Hosted and supplemental local library coverage both
measure 90.62% lines, 88.90% regions and zero MC/DC conditions.

Three seventeen-case benchmark samples, all 22 extended ASan fuzz targets
(1,442,916 actual executions, 244 unchanged seeds), and 29 stable replays bind
to the same source. Strict verification and independent replay agree byte for
byte. Fresh Mac/Linux incident rehearsals each pass 38 expected outcomes.
Thirty Study offline/sync rounds, sixty edits and six paired SIGKILL/restarts
converge at revision 62 with repeat sync adding no commits. The authenticated
Mac/APFS-to-Docker-Linux/ext4 snapshot calendar passes 31 installations and 32
polls, reconciles four discarded replies, reopens all 31 retained views and
finishes at revision 93/gap zero with exact selected-image bytes. Local commits
and follower durable acknowledgments remain separate.

Native Windows now executes all three worker carrier controls in both
profiles. Linux-only tmpfs ENOSPC does not become a Windows disk-full/writeback
claim. The latest report distinguishes complete Git identity from each
controller's narrower file inventory, and exact-lock carry-forward from a new
dependency scan. These are finite same-source qualification results, not
global MC/DC, a continuous month, physical power-loss or release approval.

The full private checkpoint archive
`target/archived-proof/private-delivery-7ec2cb5-checkpoint.tar.zst`, SHA-256
`a2d1b077acc3098f59a043da78a73457859f38f0b2033db98938c004ec860d82`,
freshly restores and verifies all 28,824 indexed payloads. The restored original
verifier reproduces its strict report byte for byte. A separately rebuilt
exact-source verifier agrees except for its explicitly verified own-binary
hash. Independent reviews find no unresolved issue in the named product,
incident, benchmark, snapshot or documentation scope. This closes immutable
retention/restoration for this finite candidate, while broader feasible
decision/error/version profiles, deployment budgets, notices/support acceptance
and native/device promises retain their distinct gates. Nothing is published.

## Caller failures before publication

Two test-only follow-ups on base `1685fea` cover concrete promises that were
previously supported only by separate callee tests and broader failure sweeps.
No runtime code or byte/wire format changes.

- [Cold-open cache preparation](decisions/storage-core.md#k6-cold-open-cache-preparation-before-stabilization):
  a valid unwitnessed revision 4 with retained revision 2 reaches all four
  VALUE/DATA index/header core allocation failures. Exact `OutOfMemory` leaves
  every visible/durable byte unchanged, performs no stabilization I/O, reclaims
  live charge and releases the simulator lease. The success control restores
  the exact original witness/image. Allocation counts identify the failure
  sites; literal graph/bytes/trace/lease observations supply the behavior oracle.
- [Automatic resolution failure](decisions/crdt.md#c4-automatic-resolution-failure-publishes-nothing):
  a lawful StudyProgress boundary lets weekly-goal resolution succeed in the
  private draft before session-limit resolution exhausts its sequence. Serving
  publishes nothing and sends no reply; current/retained bytes and revision
  survive crash/reopen. The adjacent accepted boundary commits both fields
  once, and replay after reaching `MAX` returns the same covering reply without
  another commit.

Each focused debug/release positive passes. Three isolated production-copy
mutations fail in both profiles at the intended assertions: ignored resolver
error, premature open stabilization and remapped cache error. Root independently
restores and rehashes all 64 CRDT and 61 cold-open proof payloads, checks the
exact source/patch/mutation identities and native process outcomes, and verifies
that the main production Storage prefix and CRDT runtime are unchanged.
Combined macOS arm64 Rust 1.99.1 debug/release each pass 146 library, 14 CRDT
and eight replication tests, with one existing ignored replication test.
Strict all-test-target Clippy passes; all 620 tracked non-Markdown inputs remain
unchanged across those runs.

Protected local archives and SHA-256:

| Proof | Archive | SHA-256 |
|---|---|---|
| Resolver caller | `target/archived-proof/crdt-resolution-1685fea.tar.zst` | `1bc304123473b493b90ddbd579c4791dc23c90e131dba0ff11bb375a4d023301` |
| Cold-open caller | `target/archived-proof/cold-open-cache-1685fea.tar.zst` | `0729a1d691d0b4cfbf914ef63cb7b8900f89baec3fa5f9f0fe1fc52a24fb3671` |
| Combined root checks | `target/archived-proof/caller-failures-1685fea-root.tar.zst` | `325fc54ae8c8c4b612a43d7880d204df6588a02545d48f85eac723f8c5e2099a` |

These are scoped caller/error/order controls, not compiler MC/DC, native
filesystem failure injection or a new delivered-artifact/fuzz qualification.
The `7ec2cb5` artifacts keep their original source identity. The next named local
obligation is native identity admission/error handling, currently delegated in
the [native ledger](decisions/native-storage.md); a private deterministic seam
can test retry/progress/status rules without changing the public API or entropy
source. Actual kernel/CSP failures and unsupported targets retain separate scope.
Crates remain unpublished.

## Native identity admission and creation order

The preceding caller-test commit `c56993c` has fourteen successful hosted jobs
on their first attempt. Its tested merge `2bfb2ef` has the same tree as that
commit; both new caller tests execute on macOS, Linux and Windows. Independently
verified CI evidence retains 41 indexed files. Those results qualify the
committed caller tests, and do not qualify the following native extraction.

The [native identity tranche](native-identity-assurance.md) factors the existing
OS calls through private callback cores and the existing engine creation body
through a private provider parameter. Native CSPRNGs, ABI arguments, supported
targets, public APIs, error categories, retry policy and operation order are
preserved. This is internal factoring, not a new public hook, dependency or
byte/wire format. No code-generation identity is claimed.

Mac/Linux controls exercise first/third nonzero success and complete-zero
exhaustion. Linux additionally qualifies signed-negative errno capture, short
progress, interruption, initial/partial zero or oversized counts, and exact
native operation/category/raw context. The private creation-body test uses one
path/provider instantiation to prove validation before entropy and identity
error before pathname conversion; fixed identity survives real file reopen.
Thirty isolated debug/release mutant outcomes detect the stated omissions,
reorderings and category/identity substitutions. Independent review finds no
actionable code or proof issue, and root restores/rehashes all 384 component
proof payloads plus 34 Windows-refinement payloads.

The combined overlay passes 330 core library/integration tests per macOS
debug/release profile with two existing ignores, plus strict Clippy. Linux
arm64 Rust 1.99.0 passes its five focused controls per profile and sixteen red
outcomes in the bounded ext4/read-only-cache profile, followed by owned cleanup.
Final Windows status 0/1/negative controls share one callback type and terminal
bytes. Real Windows cfg compilation passes, including separately compiled guard
variants; native execution and runtime mutant detection remain pending.

The source inventory remains 8,047 records, 131 files and 3,383 blind spots with
zero parse failures. Only four source hashes change; 228 records lie in those
files and sixteen in the focused identity/creation boundaries. Equal totals
are not coverage credit. The [report](native-identity-assurance.md) records exact
source/proof identities, callback-instantiation limits and native/kernel gates.
The next concrete assurance step is native Windows execution of both guard
mutants through maintained bounded Rust tooling. Crates remain unpublished.

## Maintained Windows identity mutation path

Native Windows CI for `721cbdb` tests merge `f386b4b`, whose tree equals the
committed head. All three new identity controls and the creation-body test pass
in debug and release (146 library tests per profile). This closes the baseline
execution gate. The other workflow jobs were still running when this result was
captured; no complete-workflow result or native mutant detection is inferred.

The [new Windows controller](windows-identity-mutations.md) provides the missing
bounded execution path for the two production mutations. It preserves the Unix
56-case fixture and campaign behavior, uses existing suspended-child Job Object
ownership, pins original/copied source and gives every baseline/mutant/profile
a fresh Cargo target. Genuine selected-test failure, exact result counts,
intended panic, owned artifact, restoration and process retirement are required.
Review found and fixed loose result parsing and the preflight-to-copy pin gap.

Local Rust 1.99.1 checks pass eleven controller tests per debug/release profile,
two portable process controls and strict native/Windows-target Clippy. A derived
loose-parser control fails at its intended malformed-footer assertion. The
compile-only artifact probe records Cargo's actual libtest shape. Independent
source/docs review has no remaining findings; root restores and checks all
113 indexed payloads and four actual executables in the protected proof archive
recorded in the report. At that checkpoint Windows still had to run all eight
baseline/mutant commands and preserve their evidence before that gate closes.

The next feasible caller control is the snapshot sender's flush after uploading
the image and before reading/observing the follower receipt. Its failure must
preserve the sender's previous progress, while allowing that the follower may
already be durable. Engine/wire bytes and both acknowledgment contracts are
unchanged. Crates remain unpublished.

## Snapshot upload flush propagation

The preceding native-identity commit `721cbdb` has fourteen successful hosted
jobs on their first attempt, including ASan, TSan and bounded fuzzing. Its tested
merge `f386b4b` has the exact committed head tree. Compact CI evidence preserves
36 indexed files, with the named new native controls passing both profiles on
macOS, Linux and Windows. This status excludes later `4dc6fd8` tooling and the
following uncommitted-at-test-time regression.

The [R4 regression](decisions/replication.md#r4-upload-flush-failure-precedes-receipt-observation)
directly controls the sender's flush after a complete upload. The same wrapper
and shipping callsite produce accepted or failed flush outcomes with identical
Ready/exact-receipt bytes. An independent 89-byte header and every image byte
verify the upload. Exact `Io` leaves the 57-byte terminal receipt unread and
preserves previous progress; the accepted control observes it. Both preserve
source health, revision, durable bytes and immutable export contents. A fresh
healthy exchange reconciles the exact receipt without inferring that a local
flush error prevented follower durability.

Rust 1.99.1 focused debug/release and strict package test-target Clippy pass.
One isolated caller-only error-propagation omission fails in both profiles at
the intended `Ok(DurableAck)` versus `Err(Io)` assertion. The proof freezes base
`721cbdb` plus only the test overlay; later tooling changes are excluded. Root restores
and checks all 53 indexed payloads, actual binaries, source/patch identities and
five raw process outcomes; the ledger records the protected archive hash.
This closes that named delegated channel error, without claiming every I/O
failure, actual follower/TLS/kernel fault or compiler MC/DC. Crates stay private.

## Native Windows identity mutation gate closed

The [recorded Windows result](windows-identity-mutations.md#recorded-native-windows-result)
binds artifact `14267427327` to exact head `4dc6fd8` and merge `4807a49`, with
equal trees. Four one-test baselines and four intended mutant failures pass in
debug/release, through seventeen clean bounded Job reports. All eight actual
x64 PE binaries, unique production-only mutations and preserved test bytes are
verified. The 751 input hashes reconstruct as 248 exact Git blobs and 503 valid
CRLF checkout forms. Shallow raw parents are supplemented by retained Git API
metadata; the runner executable is not uploaded, and its digest is recorded.

Root independently restores 65 proof payloads, extracts the original 47-file
ZIP and verifies source/results/executables. Separate review checks the complete
source closure. The report records the protected archive and ZIP hashes. This
closes both named runtime mutation gates; it is separate from native baseline
CI at `721cbdb`, actual CSP failures and other job/workflow checks still running
at capture. No reruns, cancellations, publication or runtime changes are involved.

## Snapshot request and partial-upload caller errors

The [R5 controls](decisions/replication.md#r5-request-and-upload-errors-stop-at-their-caller)
force header flush failure after all 89 header bytes, and an upload that accepts
one image byte before `BrokenPipe`. Both return exact `Io` before forbidden
later I/O, preserve prior progress and leave terminal receipts unread. Accepted
controls upload exact bytes and observe the new receipt. Source revision,
health, durable image, export descriptor and export bytes stay unchanged.

Three distinct propagation omissions fail debug/release at read, flush and write
sentinels. The image spans multiple regions so an ignored inner write error
reaches another write; later EOF cannot supply misleading detection. One shared
helper/channel/callsite varies only acceptance versus failure at each fixed
stage. Queued replies remain synthetic, with no remote-nonpublication claim.

Rust 1.99.1 full replication-feature library runs pass 144 tests in each profile
with two test threads, plus strict Clippy. R4 and all prior tests remain intact.
The frozen proof is base `6338f93` plus only the test overlay. Root restores all
85 indexed payloads (65,330,373 bytes), checks three unique mutations and nine
raw bounded outcomes; independent review has no findings. Eight actual test
binaries and the supervisor are retained in the protected archive named in the
ledger. Runtime, dependencies, formats and both acknowledgment contracts are
unchanged. Crates remain unpublished.

## Poll request caller error

The [R6 control](decisions/replication.md#r6-poll-request-errors-precede-progress-reads)
forces `Primary::poll`'s distinct `None` request caller. One wrapper/callsite
contrasts a full 41-byte query followed by flush failure against acceptance.
Exact `Io` leaves all 57 receipt bytes unread, makes no reads and preserves old
progress. Acceptance observes the new receipt; fresh healthy polling reconciles
a potentially already durable follower. Source and export bytes stay unchanged.

Rust 1.99.1 full replication-feature library runs pass 145 tests per profile,
including unchanged R4/R5, plus strict Clippy. One isolated caller-only omission
fails its intended read sentinel in both profiles. Base `882b089` plus only the
test overlay is frozen. Root restores 53 indexed payloads (49,541,787 bytes),
checks source/patch identities and five bounded outcomes; separate review has
no findings. The ledger records the protected archive hash and retained actual
binaries. This qualifies one generic poll caller, without actual follower,
TLS/kernel, remote-nonpublication or compiler MC/DC claims. Crates stay private.

The preceding tooling commit `4dc6fd8` also completes all fourteen required CI
jobs on their first attempt. Its full-workflow status is retained separately
from the original mutation artifact and later native-job terminal supplement;
the original artifact remains scoped to its earlier capture time. Root checks
the 23 status payloads and exact-head job metadata. This does not rebind later
R4/R5/R6 tests or the immutable `7ec2cb5` delivered packages.
