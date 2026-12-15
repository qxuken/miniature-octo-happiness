# Bounded native soak

This private, unpublished driver exercises a real native database in one
long-lived process. It is an opt-in qualification tool, not a default test:

```sh
cargo xtask soak --output /absolute/path/to/NEW-output-directory --seconds 600
```

Git and the pinned Rust toolchain are required. The driver exercises native
file compaction on macOS and Linux.
The output directory must not exist and its parent must exist. The runner writes
only into that directory, builds offline with a lockfile and incremental builds
disabled, and never deletes caller files. Cargo's existing dependency cache is an
input. No registry publication occurs.

The runner archives committed HEAD by default. Use `--revision COMMIT` for
another frozen engine. It copies the driver's Cargo.toml, Cargo.lock and main.rs
into the archive and hashes the overlay separately. `evidence.json` identifies
the engine commit, archived files, fixture, executable, OS, architecture,
filesystem, toolchain and commands. The archive and build stay in the output.
The controller checks source and binary hashes again after execution.

Use `--pairs-per-writer N` to vary the working set from 1 to 256 pairs
per writer. The default remains one pair per writer, or four records.
The new driver uses a three-byte key (writer, side, slot) at every
width. Earlier four-key evidence with two-byte keys can still be
replayed. A new run binds its width to the command and requires
`4 * N` records in every round and the completion line.

Add `--nested` to store a map whose keys `a` and `b` reference one
128-byte value. Both sides of the transaction receive the same map.
The first eight bytes encode the counter in little-endian order.
The rest encode a deterministic sequence ending with writer and slot.
Every read checks the exact map size, both keys, every payload byte
and agreement between the counters. This checks content across shared
paths. It makes no claim about object identity after reloading.

For nested runs with 256 pairs per writer, round nine exercises the
first eviction. After releasing the oldest bookmark, the driver opens
and verifies the current and eight retained roots under 4,224 KiB. It
copies the original to a new file, requires compaction at that cap to
return `Limit`, compares the entire canonical file byte for byte and
reopens all nine roots at 4,224 KiB. Normal 16 MiB compaction follows.
The additional work contributes to the full round time. The compact
phase timer covers the normal attempt alone. The refusal is a measured
point for this workload. Revisit the threshold if memory use changes.
A run ending before round nine provides no evidence for the refusal.

Replay binds the nested setting to the command and checks
`nested_bytes` on every row including completion. It requires
`refused_compaction_bytes` equal to 4,325,376 only on that ninth
round. The previous driver at b079946a expected 8,388,608 bytes.
Replay selects that threshold from the verified source hash of the
archived driver. Older scalar evidence omits these fields.

Each round performs:

1. Open with a 16 MiB live core allocation limit. Two synchronized writer threads
   each commit 32 paired changes. Write number `n` starts at one and stores
   `n` on both sides of slot `(n - 1) % N`. Rotation continues across rounds.
   Two concurrent readers cycle through slots, checking both writers on
   one snapshot per iteration. Each pair must agree, be within that slot's
   old and new bounds, and contain zero or a write number for that slot.
2. Verify a snapshot pinned before writes still has the old counters. Retain the
   new root, keep the newest eight roots, and release the oldest while a reader
   still holds it. That reader must continue to observe its original values.
3. Verify every current/retained counter, revision and retained ID, then drop all
   database handles and snapshots. Compact, reopen, and repeat the complete oracle.
4. Create a verified backup and restore it to another new file. Open both and
   repeat the same full oracle, then remove only those two harness-owned files.

The full check counts the keys and reads both sides of every slot for
each writer. After `w` writes, slot `s` must still be zero if `w <= s`.
Otherwise its latest write is `w - ((w - s - 1) % N)`. A unit test
compares this calculation with a sequential update model across seven
widths. Another repairs the current head after retaining an incorrect
pair and checks that the retained snapshot still fails verification
for both a torn update and two matching stale values.

The process survives across rounds. Database handles deliberately close for
maintenance. Fixed keys and eight retained roots bound logical history. Each round
compacts rather than letting append history grow for the full run. The driver
asserts that compaction does not grow the file and pre-compaction length remains
below 32 MiB. It logs both lengths and live/peak core bytes each round. A successful
run reports consecutive round records and a final `complete` record. The
launcher independently checks each expected revision (`2 + 65*r + max(0,r-8)`),
retained count, strictly increasing read progress, monotonic elapsed time, core
accounting and file bounds, and matching final counts. A completion flag alone
is insufficient. A nonzero exit, malformed/inconsistent output or timeout fails
and preserves `verified: false` with terminal status and failure context. A lower round bound may finish before the requested
wall duration. When the child finishes below that round bound, the controller
requires both the final child clock and its own observed runtime to reach the
requested duration. Round duration may overshoot the deadline; the runner enforces a
120-second grace and kills a stuck child. Defaults allow at most 100,000 rounds.
Accepted wall duration is 1–86,400 seconds. The workload measures a
bounded lifecycle with concurrent access.

The driver now records durations per round for the concurrent writer/reader
group, compaction, reopening and verifying the compacted file, backup and
restore. It also records the full round duration, which includes retention
and verification of the backup and restored files. The launcher checks
that stage durations fit within their round and that round durations fit
within the driver clock. Evidence includes sample count, zero-clock ticks,
p50, p95, p99 and maximum nanoseconds for each stage using nearest rank.
The concurrent duration describes a batch of 64 commits with readers
running. Individual commit and queue times are outside this measurement.

`sampled_peak_rss_kib` is the maximum child RSS observed at approximately 200 ms
intervals through native process telemetry. The controller retains the peak
and sample count. It can miss intermediate
peaks, excludes build/launcher memory, and is a measurement, not a cap. The 16 MiB
cap applies to requested core allocation layouts, excluding backend/application
allocations, allocator overhead, foreign handles and the budget control block.
Core peak accounting resets when the database is reopened; process RSS continues
across all rounds and can expose cross-lifecycle growth. Neither a small finite
run nor flat samples prove the absence of leaks.

This exercises normal filesystem completion and concurrent in-process use. It
makes no process-interruption, device power-loss, simulated-month, multiple-process
writer, network replication, large-dataset, total-RSS-bound or production-lifetime
claim. Separate crash/fault, native interruption and platform qualification remain
necessary. Evidence stays in caller-selected output directories rather than being
committed as bulky artifacts.

## Recheck extracted timed evidence

Preserve the output directory, including its archived source and
`build/release/weekend-native-soak`. After a fresh extraction, run:

```sh
cargo xtask soak-verify /absolute/path/to/extracted-evidence
```

The verifier checks the extracted files, executable, allowed process
outcome and both completion clocks. It recomputes the timing percentiles
from the raw JSONL records and compares both the timing and completion
summaries to the evidence. Proofs produced before per-round timing do
not have the fields required by this command. Check the archive's
recorded SHA-256 before extraction to bind it to its original evidence.

## Recorded qualification

On macOS 27.0.1 arm64, rustc 1.99.1 / LLVM 23.1.1, frozen engine
`4203e0aab9b48ed371165adaca694400f38f84cc` passed a 600-second requested run.
The process completed 924 rounds in 600.402 seconds, 59,136 paired-key writer
commits, 448,149 reader iterations, and ended at revision 60,978. Every round
checked current and all retained roots after native compaction, backup and restore;
916 rounds also released a retained root while a pinned reader survived.
The runner exited zero with `verified: true`, and stderr was empty.

After reaching eight retained roots, measured post-round live core bytes stayed
at 22,720; per-open peaks ranged from 50,288 to 51,248 bytes (concurrent allocation
interleavings vary). The pre-compaction file stayed at 917,504 bytes and compacted
file at 122,880 bytes. Sampled process peak RSS was 4,096 KiB. These are observed
bounds for this finite workload, not general capacity or leak guarantees.

The driver source SHA-256 was
`566cd6367494efaec1c81955f5c0d1ca8ecc7f5dd0088895f32a493cdf7efb12`;
the exact tested binary SHA-256 was
`80310d24bdaa22def45f56455a4471cba8760b38403589c48e6283c6b6496e63`.
Local full evidence: `/tmp/weekend-soak-600s-4203e0a/evidence.json` and adjacent
`rounds.jsonl`, `stderr.log`, `build.log` and archived source. The earlier final
12-round smoke passed in 11.376 seconds with 19,920 reader iterations. Driver
Clippy passed with warnings denied; launcher existing-directory and invalid-duration
guards preserved the existing sentinel and did not create invalid output.


## Launcher corrections and short control at 032dadf

Independent review reproduced three weaknesses in the original launcher:
a dangling output symlink redirected creation, a zero-exit child printing only
a completion marker was accepted, and malformed output lost terminal failure
metadata. The corrected launcher rejects existing final components before
resolving parents, persists failure metadata from setup onward, and checks the
independently predictable sequence above. These corrections do not alter the
Rust workload or database implementation.

The launcher reuses the reviewed compatibility helper for exclusive private
output creation, bounded commands and process-group cleanup. Setup/probes wait
at most 30 seconds, the build 300 seconds, and RSS probes five seconds. Runtime
retains its requested duration plus 120-second grace. Failure terminates the
live child process group and reaps the direct child with a bounded wait. Known
ambient build overrides are removed; compiler/Cargo configuration remain trusted
inputs. Builds are locked/offline. The retained archive, all five overlay hashes,
source snapshot, binary and output-log hashes bind successful evidence. There
is no hosted CI or publication action.

Eight controls pass normally and under Python -O: valid short/retention-release
summaries, inconsistent/type-invalid records, existing/dangling outputs, setup
failure metadata, a real complete child, real malformed/incomplete/failed
children, RSS failure and RSS timeout cleanup. Independent whole-main controls
also reject the original two zero-exit cases, admit a valid sequence and reject
a changed archived source. These use harmless temporary fixtures, not production
runtime changes.

A real 12-round macOS control against frozen runtime
`032dadf591b0a0ded4894898e8208283c50425fb` plus explicit launcher overlays passed:
768 paired-key writer commits, 9,445 reader iterations, verified revision 786,
and all current/retained/backup/restore oracles. Wall time was 7.406 seconds,
sampled RSS peak 3,664 KiB. Evidence: `target/soak-harness-032dadf-smoke/evidence.json`
and adjacent logs/source. These observations qualify the corrected launcher
for this short case, not a long-duration or different-platform soak.

The maintained equivalents run with `cargo test --offline --locked -p xtask
--bin xtask soak` and the shared supervisor's sampler-failure controls.


## Extended macOS and Linux controls at 7a9e661

The corrected committed launcher and unchanged Rust workload also passed a full
1,800-second requested macOS/APFS run at exact
`7a9e6611eaee911ae7477149cbcafaada8a65e47`. It completed 1,941 rounds,
124,224 paired-key writer commits and 1,982,416 reader observations in
1,800.433 seconds of Rust time (1,800.872 seconds observed). Final revision was
128,100, with eight retained roots. Every round performed the complete native
current/retained, compact/reopen and backup/restore oracle.

Independent post-run review checked every round, exact publication arithmetic,
all 583 archived source hashes and complete log hashes. Maximum recorded live
core bytes were 22,720 and core peak 51,248. Sampled process RSS peaked at
4,032 KiB. Pre-compaction/compacted lengths stayed within 917,504/122,880 bytes.
These are finite tiny-record workload observations, not generic resource caps,
throughput comparisons or absence-of-leak proof. Concurrent development work
also used the same host.

Evidence: `target/soak-7a9e661-mac-1800/evidence.json`, SHA-256
`fb48cbcab5be8660e8372d8282cacc02389df14508e9f01d6c3acf436dc31f7b`;
full JSONL SHA-256
`8cfd669174ddcf61786a987b710f2ac670a201814eb129d0df6ff66345479f83`.
The adjacent independent-verification.json records all observed maxima and
counter/source checks. Source/tool stability and terminal exit zero passed;
stderr was empty. Mise Rust 1.99.1 and Python 3.14.8 were used on macOS 27.0.1
arm64. This run was not shortened by the 100,000-round limit.

A separate [Linux ext4 1,800-second run](soak-linux-7a9e661.md) used the same
unchanged archived Rust driver and shared observer, completing 10,578 rounds,
676,992 writer commits and 5,813,826 reader observations. Its build, temporary
files and native databases were on a private Docker ext4 volume. The Linux
profile explicitly uses host-safe extraction rather than running the top-level
archive launcher under the container's older Python. Both records preserve
their own tool, filesystem and resource boundaries. Neither qualifies Windows,
physical-device power loss, network replication, larger cardinality or a month
of wall-clock production operation.

## Workload checkpoint at 5f49a59

Two 600-second runs used Rust 1.100.0 and the same committed controller,
driver and engine (`5f49a590bd7048e5ba6dea79c5544eb7e7264b70`). They ran
concurrently on one development host. Each round checked the current and
retained views after compaction, reopen, backup and restore.

| Observation | macOS arm64 | Docker Linux aarch64, ext4 volume |
| --- | ---: | ---: |
| Driver / observer elapsed seconds | 600.738 / 601.054 | 600.007 / 600.023 |
| Completed rounds | 701 | 3,202 |
| Paired-key writer commits | 44,864 | 204,928 |
| Reader observations | 1,788,323,587 | 2,131,891,361 |
| Final revision / retained roots | 46,260 / 8 | 211,326 / 8 |
| Maximum live / peak core bytes | 32,504 / 73,616 | 32,504 / 73,424 |
| Sampled peak RSS (KiB) | 3,264 | 2,880 |
| Maximum before / after compaction (bytes) | 917,504 / 122,880 | 917,504 / 122,880 |

Independent review of each freshly extracted local proof checked both clocks,
the full sequence of revisions, retention and resource bounds, all 858 source
hashes, 38 output hashes and the separately saved executable. The SHA-256 of
`soak-macos-5f49a59.tar.gz` is
`d67c154dbf28b1ce1c4884ae977c474bfd9ef3d28f7e4700fe089e0e22fac733`.
For `soak-linux-5f49a59.tar.gz` it is
`7896913439fa829d7438771198eee592966b8ea8bd8e590f26ba01c78175ea86`.

The controller now applies the two-clock duration check on future runs.
A short zero-exit child with consistent round records and a child claiming
60 seconds of work both failed the new controls. A real two-second macOS
run passed below the round limit. The deployment-device soak and agreed
operating budgets remain open.

## Same-source one-hour runs at 4474f27

The native workload completed a requested hour on each platform at frozen
engine and driver `4474f271f633caac176923f12fbe7bc003ee2dfb`, using Rust
1.100.0. The launcher tests passed eight cases per platform and profile.
Each run crossed the deadline on both the child and launcher clocks,
exited zero, and reaped the child. Each round verified the current and
retained data after compaction, backup and restore. Both campaigns ran
on the same development host and overlapped other qualification work.

| Platform | Wall time (s) | Rounds | Writer commits | Reader iterations | Final revision | Retained roots | Peak RSS (KiB) | Peak core bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS arm64 / APFS | 3600.838 | 3696 | 236544 | 11244670141 | 243930 | 8 | 3568 | 74368 |
| Docker Linux arm64 / ext4 | 3600.015 | 10700 | 684800 | 12885737600 | 706194 | 8 | 2880 | 74080 |

| Stage | macOS p50 / p95 / p99 (ms) | Docker Linux p50 / p95 / p99 (ms) |
| --- | ---: | ---: |
| Whole round | 951.079 / 1229.864 / 1669.686 | 308.600 / 563.713 / 1084.850 |
| 64 commits with readers | 802.575 / 1047.029 / 1471.100 | 279.782 / 511.535 / 1015.307 |
| Compact | 48.950 / 63.246 / 92.035 | 4.879 / 10.968 / 32.972 |
| Reopen and verify | 7.980 / 12.008 / 18.293 | 3.569 / 9.951 / 19.453 |
| Backup | 21.174 / 28.116 / 43.099 | 4.231 / 8.229 / 18.018 |
| Restore | 21.002 / 28.005 / 43.131 | 3.854 / 6.760 / 15.909 |

On both runs, the pre-compaction image was at most 917,504 bytes and the
compacted image was 122,880 bytes. Maximum live core bytes were 32,504 on
each platform. The concurrent timing covers a group of 64 commits with
readers running. These measurements describe the four-key lifecycle
workload and the host's observed latency during the runs. Production
service limits still require the agreed deployment hardware, queue and
per-commit measurements, heavier histories, and the matched release
workload.

Verify the [archive manifest](decisions/hour-soak-4474f27.sha256), extract
each platform archive, and copy its recorded `weekend-native-soak` binary
to `build/release/weekend-native-soak` inside the extraction. Both the
Rust verifier and the independent JSONL parser checked the 923 archived
sources, the terminal report and every timing percentile. A separate
reader linked to the frozen macOS engine reopened each extracted final
`data/live.db`. It checked all four key values and revisions in the
current root and each of the eight retained roots, rejected a one-round
offset in the expected revision, and checked that both images retained
their original SHA-256 digests. The archives retain the binary, reports,
raw rounds, original logs, reader and source bundle. Local custody is under
`target/archived-proof/hour-soak-4474f27`.

## Invocation and clock replay at d4e1c9b3

The [controller](../xtask/src/soak.rs) reconstructs the offline locked
release build from the original working directory, then checks the
recorded driver path, data directory, seconds, round limit, per-stream
64 MiB cap and 120-second timeout grace. These checks compare recorded
strings. Verification reads the extracted files without running commands
or opening paths from the original machine.

The controller's supervision record must match the separately written
`observe.process.json` and its artifact digest. A positive process ID and
bounded output sizes are required. Even when the round limit is reached,
the child's elapsed milliseconds cannot exceed the supervisor's observed
runtime. Setup and cleanup can make the supervisor interval longer.

Before this change, standalone replay at `fcd4bcd7` accepted 13 altered
copies of the archived 74-round `ab15359e` soak. The changes covered
the two declared bounds, timeout, output cap, each driver argument, an
extra argument, process ID, elapsed time, build directory and build
flags. The new verifier rejected all 13 and reproduced the untouched
summary byte for byte on both arm64 hosts. The altered copies were
tested through standalone replay on macOS. An independent controller
digest remains necessary for provenance.

Fresh runs at `d4e1c9b352b443593ec0687302929f58cdea35e4` exercised
both stopping conditions. Times below are the child's clock.

| Host | Stop condition | Rounds | Elapsed ms | Reader iterations |
|---|---|---:|---:|---:|
| macOS arm64 | 9 rounds within 60 seconds | 9 | 5,689 | 14,383,841 |
| Docker Linux arm64 | 9 rounds within 60 seconds | 9 | 166 | 443,429 |
| macOS arm64 | 3 seconds within 100,000 rounds | 5 | 3,104 | 7,464,118 |
| Docker Linux arm64 | 3 seconds within 100,000 rounds | 174 | 3,007 | 7,699,644 |

These short runs check the stop conditions. The hosts use different
storage paths and the results establish no relative performance target.
The initial Docker script looked for the executable in the checkout
while Cargo used the image's default `/build`. The corrected runner
unsets that override and builds on the Linux volume.

Verify the [archive digest](decisions/soak-replay-d4e1c9b3.sha256) in
`qualification-d4e1c9b3` on the NAS. Extract into a fresh directory,
set `extracted` to its absolute path and run from the tested checkout.

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/readback"
```

Fresh NAS extraction reproduced all four new summaries, the earlier
summary and all 13 rejections. The archive includes the original Linux
runner failure log. The complete earlier candidate index remains in
its own [pinned archive](decisions/candidate-index-ab15359e.sha256).

## Rotating workload at e49628c5

The two arm64 runs at `e49628c574172591ae796423ddf22798ebed31f0`
used the same release driver and a 300-second ceiling per width. Each
stopped at its requested round count. The 33-pair schedule crosses a
rotation boundary within a round. At 256 pairs the initial transaction
uses all 1,024 default writes. Each writer visits every slot four times
over 32 rounds. Each host performed 2,048 paired commits, retained 32
roots and released 24 with a snapshot still pinned at that width.
The final revision was 2,106 with eight retained roots.

| Host | Keys | Rounds | Driver elapsed ms | Reader iterations | Peak engine bytes | Largest pre-compaction file bytes | Final file bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| macOS | 4 | 10 | 6,215 | 15,804,555 | 74,496 | 917,504 | 122,880 |
| macOS | 132 | 10 | 6,567 | 23,937,623 | 580,764 | 2,965,504 | 2,162,688 |
| macOS | 1,024 | 32 | 24,403 | 91,741,362 | 3,665,172 | 8,388,608 | 4,186,112 |
| Docker Linux | 4 | 10 | 436 | 1,020,048 | 74,384 | 917,504 | 122,880 |
| Docker Linux | 132 | 10 | 702 | 1,700,438 | 580,764 | 2,965,504 | 2,162,688 |
| Docker Linux | 1,024 | 32 | 8,383 | 21,639,492 | 3,663,084 | 8,388,608 | 4,186,112 |

Peak engine bytes are the maximum reported by the active writer database
across rounds. At 1,024 keys the separate sampled process peaks were
21,808 KiB on macOS and 14,196 KiB on Linux. Full-round p50/p99
durations were 761/794 ms and 307/449 ms respectively. With 32 rounds
nearest-rank p99 is the maximum. These short, host-specific measurements
leave long-running and deployment workload validation open.

To reproduce the widest schedule in a clean checkout, use a fresh output
directory and Rust 1.100.0.

```sh
cargo +1.100.0 xtask soak --output "$out" --seconds 300 --rounds 32 --pairs-per-writer 256
cargo +1.100.0 xtask soak-verify "$out"
```

Verify the [archive digest](decisions/rotating-soak-e49628c5.sha256) in
`qualification-e49628c5` on the NAS. Extract to an empty directory and
run these commands on macOS with jq from the tested checkout.

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/verify" > "$extracted/repeated.log"
cmp "$extracted/checked.log" "$extracted/repeated.log"
```

Fresh extraction reproduced the six summaries, the earlier four-key
receipt at `d4e1c9b3` and four rejections. Changing the width to 257,
changing the driver argument, and changing the recorded key count at
round nine or completion all failed. Both log edits preserved byte
length and updated the two recorded log hashes.

## Nested workload at b079946a

Both arm64 hosts used release drivers from
`b079946a69339582a11f3ed4cc6b6e5891b38908`. Each ran a scalar control
and two nested schedules with a 300-second ceiling. All reached their
round counts. The 10-round runs ended at revision 654. The 32-round
runs ended at revision 2,106 after 2,048 paired commits, 32 retentions
and 24 releases. All six ended with eight retained roots.

| Host | Shape | Keys | Rounds | Elapsed ms | Reader iterations | Peak writer bytes | Max pre-compaction bytes | Final bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| macOS | Scalar | 4 | 10 | 6,196 | 15,552,712 | 74,384 | 917,504 | 122,880 |
| macOS | Nested | 132 | 10 | 6,893 | 11,305,130 | 1,255,376 | 5,324,800 | 4,268,032 |
| macOS | Nested | 1,024 | 32 | 27,069 | 39,993,161 | 4,611,188 | 10,747,904 | 8,118,272 |
| Docker Linux | Scalar | 4 | 10 | 447 | 947,576 | 74,160 | 917,504 | 122,880 |
| Docker Linux | Nested | 132 | 10 | 1,188 | 839,222 | 1,255,376 | 5,324,800 | 4,268,032 |
| Docker Linux | Nested | 1,024 | 32 | 8,949 | 5,765,049 | 4,610,866 | 10,747,904 | 8,118,272 |

At 1,024 keys, full-round p50/p99 was 860/932 ms on macOS and
234/666 ms on Linux. The nearest-rank p99 is the maximum of 32 rounds.
Process RSS samples peaked at 23,296 and 17,692 KiB respectively.
Writer peaks exclude offline maintenance and harness buffers. At revision
588 each host verified the 8 MiB refusal, unchanged bytes, all roots and
successful retry at 16 MiB. Each retained an empty scratch file from
the failed attempt. The retry used a fresh name.

### Larger graphs and recovery

Exploratory macOS probes at 1,024 keys found two larger layouts that
exceeded the 16 MiB compaction budget. Adding a list between the map
and byte value failed at round eight. Adding a separate unsigned counter
to that list already hit `Limit` during the single seed commit. Splitting
the seed into two commits reached round six before compaction failed.
The archive preserves the two unmodified pre-retry database images,
probe sources and logs. On copies of each image, both hosts reproduced
`Limit` at 16 MiB, compared all original bytes, and verified the current
and retained roots before and after refusal. A separate 32 MiB compaction
then succeeded. Both hosts reopened and checked all roots again at 16 MiB.

| Layout | Revision | Retained | Original bytes | After 32 MiB retry |
|---|---:|---:|---:|---:|
| Map → list → bytes | 522 | 8 | 14,123,008 | 12,050,432 |
| Map → list → counter and bytes | 393 | 6 | 15,900,672 | 13,828,096 |

These are observed pass and refusal points. The minimum budgets and
the allocation responsible for each refusal remain unmeasured.

### Reproduction

Use a clean checkout at the tested revision with a new output path.

```sh
cargo +1.100.0 xtask soak --nested --pairs-per-writer 256 --seconds 300 --rounds 32 --output "$out"
cargo +1.100.0 xtask soak-verify "$out"
```

Check the [archive digest](decisions/nested-soak-b079946a.sha256) in
`qualification-b079946a` on the NAS and extract it to a new directory.
From the same checkout on macOS with jq and the offline Cargo cache, run

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/verify" > "$extracted/repeated.log"
cmp "$extracted/checked.log" "$extracted/repeated.log"
bash "$extracted/retry" > "$extracted/recovered.log"
cmp "$extracted/retry-mac.log" "$extracted/recovered.log"
```

Replay checked six runs and the previous scalar 1,024-key receipt.
Five controls changed the setting type, command argument, round payload
size, completion payload size and refusal budget. The three log edits
preserved length and refreshed both stored log hashes. All five failed
for the expected reasons.
