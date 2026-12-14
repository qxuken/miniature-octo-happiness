# Private matched durable-history baseline

On 2026-11-12, a bounded local comparison completed with both engines preserving
the same current map and four durable historical maps through reopen, backup,
restore and compaction. SQLite was faster and smaller on this small workload.
These observations establish a reproducible baseline, not representative-scale
qualification, a latency guarantee or an engine-wide performance ranking.

The private harness is [tools/sqlite-baseline](../tools/sqlite-baseline/README.md).
It extends the retained-history scenario in `tools/benchmark.rs` and the monthly
driver's full historical oracle with a matched SQLite application schema. It
does not reproduce the monthly driver's typed indexes, CRDTs or replication.
No repository, crate, result or artifact was published and no remote job ran.

## Matched application contract

Each round starts with two new durable local files on the same filesystem.
Both seed 32 binary eight-byte keys with 256-byte byte-string values. There are
64 data transactions, each replacing four keys `(epoch*4+j)%32`, followed by a
separate durable pin operation after data epochs 16, 32, 48 and 64. Setup/seed
commits are outside the timed data samples. Every pin is counted and timed;
there are 68 timed durable logical operations per engine per round, not 64.

The value contract is explicit: the first eight bytes encode the last-write
epoch, the next eight encode the key, both little-endian; remaining byte i is
`(epoch*17+key*31+i)%251`. Seed values use epoch zero. Retained IDs are exactly
1 through 4, with the four epoch mappings above. The current epoch is 64.
The end-of-run current map equals the last retained map, but the last pin remains
an independently persisted retention entry. All four entries survive maintenance.

SQLite uses a `WITHOUT ROWID` table keyed by `(binary_key, logical_epoch)` with
the same byte-string payloads, a current-epoch row and an explicit retained-root
table. A historical map selects the latest version of each key at or before its
epoch. It writes **every** replacement version; history is not represented by an
unpersisted open reader or omitted from file accounting. Before compaction there
are 288 version rows: 32 seed rows and 256 replacements. Current/retained states
require 128 distinct versions after garbage collection. Unpinned obsolete versions
remain reclaimable garbage until explicit compaction, like obsolete append records
remaining in the weekend-db file before its compactor runs.

Weekend-db uses its native collection, byte values and retained snapshots.
Collection creation and seeding establish revision 2; data commits and pins each
advance its physical revision. The retained revisions are 18, 35, 52 and 69;
current revision is 70. SQLite's logical epoch intentionally does not pretend to
be the same physical revision or storage format. The Rust driver checks these
weekend-db revisions as well as the retained-ID contract.

Both engines use a single writer with no concurrent clients. SQLite executes
`BEGIN IMMEDIATE`, version inserts, a head update and `COMMIT`; each retention
insert has its own transaction. Weekend-db begins a draft, replaces four records,
commits, and separately calls retain_snapshot on pin epochs. They implement the
same application result through different metadata/index/publication machinery.

SQLite settings are explicitly set, queried back and recorded: WAL,
`synchronous=FULL`, `fullfsync=ON`, `checkpoint_fullfsync=ON`, page size 4096,
cache size -2000, mmap size 0 and autocheckpoint 1000 pages. SQLite documents a
WAL sync per FULL commit; its fullfsync option selects F_FULLFSYNC on macOS.
The weekend-db native adapter uses its normal F_FULLFSYNC publication protocol.
These are durable configurations conditional on the OS/filesystem/device contracts,
not matched counts of sync calls or measured power-loss survival.
[SQLite PRAGMA documentation](https://www.sqlite.org/pragma.html#pragma_synchronous),
[fullfsync](https://www.sqlite.org/pragma.html#pragma_fullfsync).

## Measurements and oracle

Three fresh-file rounds alternate execution order: weekend/SQLite,
SQLite/weekend, weekend/SQLite. No OS cache eviction occurs. Reopen samples run
after a clean close with a warm OS cache; they are not crash recovery or cold
storage measurements. Process startup, Rust compilation and payload generation
are outside the transaction samples. The clocks measure elapsed wall time.

| Metric | Exact boundary |
| --- | --- |
| commit | Durable commit API/SQL COMMIT call to return; transaction preparation is outside this interval. |
| transaction | Begin, prepare/apply the pre-generated writes, and durable commit through return. Allocation/binding and API overhead are included. |
| pin | Full separate durable retention operation, including its preparation. |
| reopen | Open/configure the database and acquire current/retention metadata. Weekend-db's open eagerly recovers its graph; SQLite initializes its pager/schema and reads metadata through queries. |
| reopen + full oracle | Same start as reopen, ending after every current and retained key/value is checked. This also exposes SQLite's deferred read cost. Clean close occurs after the interval. |
| verified backup/restore | Source full logical verification, fresh-destination copy API, destination full logical verification; SQLite additionally runs integrity_check and explicit destination file/directory sync. |
| verified compact | Native offline compact plus full logical verification, versus SQLite latest-version-per-live-root GC transaction, VACUUM, truncate checkpoint, close, integrity_check/full oracle and explicit destination sync. |

Rust independently calculates each expected key's last write by backwards search;
Python replays updates forwards and saves complete expected maps. Every key and
payload byte, row count, retained ID/epoch and weekend-db physical revision is
checked after normal execution, on every reopen, and after backup, restore and
compaction. Complete-state FNV-1a digests must match across both engines and the
Python oracle: `14964336404429242912`. The digest summarizes the checked bytes;
the byte-for-byte oracle checks, rather than hash collision resistance, establish
the assertion. SQLite integrity_check additionally runs on copies and compacted
files. Checks fail the run; they are not silently excluded from the result.

File sizes are logical file lengths from stat, not physical allocated blocks,
write amplification or device traffic. SQLite main, WAL and SHM lengths are
captured while the writer is open, after an explicitly timed truncate checkpoint,
and after close. The checkpoint result must be `(0,0,0)`. WAL is a persistent
part of the database state while present, so main-file-only live sizes are not
used as total storage. SQLite also documents that checkpointing adds a distinct
operation to WAL use. [SQLite WAL documentation](https://www.sqlite.org/wal.html).

Backup/restore timings are API diagnostics, not strict speed comparisons:
weekend-db's copy API verifies and compacts reachable current/retained graphs;
SQLite's backup API copies the version table including obsolete rows, which are
only pruned during compact. The formats, checks and garbage handling differ.
Both backups and restored files must expose the same current and pinned states.
Copies are quiescent; online concurrency is not tested. SQLite uses its backup
API rather than copying a live WAL main file. VACUUM is used for in-place
compaction after explicit application-history GC.
Weekend-db's restore API preserves native database identity/revisions/retained
IDs for replacement of the source lineage. SQLite copies the application epoch
and retention catalog without an equivalent weekend-db native identity. This
workload tests retained IDs and readable states; it does not test replicated
fork identity or concurrent operation of restored copies.
[SQLite backup API](https://www.sqlite.org/backup.html),
[VACUUM](https://www.sqlite.org/lang_vacuum.html).

## Observed local results

Final evidence: `target/sqlite-baseline-2490631-reviewed/evidence.json`, SHA-256
`e3d318a8d4033555c557069d1f7fab9bc0c1d41172f4ef9ebbb0bcb3093bdd7c`.
It reports passed=true, raw samples and source/toolchain/options bindings.
Earlier smoke/exploratory runs are separate artifacts and are not pooled below.
Host: macOS 27.0.1 arm64, Mac15,7, 38,654,705,664 bytes RAM, 12 logical CPUs;
both engines ran on the same local APFS solid-state volume `/dev/disk3s5`.
Host hardware/filesystem observations were read separately with sysctl/diskutil;
platform/machine identifiers are also in the evidence. Other local work was not
excluded or CPU-isolated.

Quantiles use nearest rank on pooled raw samples. Times below are milliseconds.
The 12 pin observations and 96 reopen observations provide very limited tail
resolution: p99 is the maximum for those sample counts. There are no confidence
intervals or independence/stationarity claims.

| Metric | Samples/engine | Weekend p50 / p95 / p99 | SQLite p50 / p95 / p99 |
| --- | ---: | --- | --- |
| commit | 192 | 9.055 / 10.071 / 10.986 | 2.988 / 3.918 / 3.992 |
| transaction | 192 | 9.069 / 10.088 / 10.997 | 3.014 / 3.941 / 4.012 |
| separate pin | 12 | 8.928 / 9.485 / 9.485 | 3.000 / 3.740 / 3.740 |
| reopen | 96 | 5.803 / 7.503 / 10.712 | 0.324 / 0.723 / 1.314 |
| reopen + full oracle | 96 | 6.008 / 7.777 / 10.934 | 3.050 / 5.254 / 8.787 |

Per-round upper-middle commit samples for weekend-db were 9.002, 9.077 and
9.886 ms; SQLite's were 3.014, 3.067 and 2.866 ms. That variability is retained
in the evidence and prevents treating these results as stable service bounds.

Sizes were identical across the three rounds:

| Stage | Weekend bytes | SQLite main / WAL / SHM bytes |
| --- | ---: | --- |
| Writer open after writes/pins | 1,765,376 | 4,096 / 1,491,472 / 32,768 |
| After SQLite truncate checkpoint | not a separate weekend operation | 114,688 / 0 / 32,768 |
| Closed | 1,765,376 | 114,688 / 0 / 0 |
| Backup and restored file, each | 565,248 | 114,688 / 0 / 0 |
| Compacted, four retained entries | 565,248 | 53,248 / 0 / 0 |

SQLite's live main+WAL+SHM sum is 1,528,336 bytes. Every final file keeps four
retention entries; no history was released to produce the compact sizes.
SQLite checkpoint durations were 4.266, 3.377 and 3.022 ms, measured separately
from commit. They remain part of the workload's maintenance cost.

Single maintenance samples per round, in execution-round order:

| Operation | Weekend ms | SQLite ms |
| --- | --- | --- |
| Verified backup | 28.974 / 27.924 / 30.894 | 22.000 / 21.232 / 22.030 |
| Verified restore | 28.905 / 27.019 / 30.087 | 20.087 / 20.672 / 18.743 |
| Verified compact | 41.819 / 48.049 / 42.993 | 19.850 / 21.141 / 21.238 |

## Reproduction and binding

Use the [maintained Rust runbook](../tools/sqlite-baseline/README.md) with a new
output path. Existing files, directories and
dangling symlinks are rejected before any SQLite open. Invalid workload bounds
reject before creating output. Existing backup destinations are never overwritten.
Failed runs leave their newly created private output directory for inspection.
The original five Python tests exercised these rejection/no-write cases, a historical
GC/VACUUM/reopen/backup/restore oracle with uneven key cycles, and negative
controls for malformed short/extended keys, corrupted payloads and a wrong
retained epoch. All five passed both normally and under Python `-O`;
strict offline/locked Clippy passed for the isolated Rust harness. The current
xtask controller and SQLite worker tests preserve all five controls.

### Historical run provenance

Production checks use explicit failures, so optimization cannot remove either
the oracle checks or PRAGMA/checkpoint side effects. Independent review found
and closed the malformed-key normalization gap before the final run: the SQLite
oracle now requires eight-byte keys and unique decoded keys, matching Rust's
key-shape invariant. Exact live-version count is also checked after history GC.

The final engine is runtime `2490631dab43678279f8ba2c56458c8ea908c1b4`, compiled
offline from a Git archive with SHA-256
`8060e8e4178b2aa34459b05df8a722f7af977b7fb2d4f8d0d2649b8f7c4fba8d`.
The driver asserts runtime source ID equality and feature bits zero. It uses
Mise Rust 1.99.1 (`58cf8f9c3`, LLVM 23.1.1), release with overflow checks enabled
as in the engine's release profile, and an isolated Cargo.lock/target directory.
No Cargo registry dependencies are used by this base-feature harness. Ambient
Rust flags/wrappers/profile overrides are removed from the child build environment.
The current harness is copied into the archive and hashed separately; it is not
claimed to have existed in the older engine revision.

Python was Mise 3.14.8 with its actual linked SQLite 3.53.1, source ID
`2026-05-05 10:34:17 c88b22011a54b4f6fbd149e9f8e4de77658ce58143a1af0e3785e4e6475127e9`.
SQLite compile options and queried PRAGMAs are recorded per round. Python's
sqlite3 binding overhead and Rust's native API overhead are included at their
respective timing boundaries; this is not an equal-language microbenchmark.

| Bound artifact | SHA-256 |
| --- | --- |
| Harness Cargo.toml | `de3045b1ac4196655e790323c55f555e6b062fcb8d7c4089c7e70105b7e3af34` |
| Harness Cargo.lock | `45950780752628779054ec611b9aaa8797b5c3a8c223aef2579512f26053d48b` |
| Rust driver | `67c8d662b082aa11b5d34658f83c7bcc2f79c2477c1950e5480a86ff19225855` |
| Python coordinator | `0c3ee03fbc840ace8e5c6feecb0cff2ca54b366a5f01362d084461ce616efa87` |
| Python tests | `9130044f9e3dedf7a17203d7108e3ba92d018308e681ec755d2f57d14484e287` |
| Rust executable | `88ee8ab28238e9f6b6b312e7c310ad3e6ccbdde834df199e3a2dfc5aa18b7305` |

Independent root-agent comparability review accepted the application protocol
subject to exact epoch/ID checks, persisted obsolete-version cost, separate pin
operations, same-host sync settings, full independent oracle, WAL/SHM accounting
and the limitations above. A separate reviewing agent then inspected the actual
driver/coordinator, reproduced the malformed-key issue, reviewed its fix, ran all
five tests with Python `-O`, and completed an independent cross-engine `-O` smoke
with eight commits, five keys, batch three, three pins and two reopens per engine.
Its `target/sqlite-baseline-independent-review/evidence.json` reports passed=true
and digest `11366097594411976088`; the reviewer found no remaining actionable
finding. That independent smoke has its own workload/source bindings and is not
pooled into the performance samples. This report does not close larger-state/history,
concurrency, cold-cache, sustained throughput, long-duration, other-platform,
crash/power-loss, alternative SQLite-schema/tuning or actual storage-device gates.

## Comparison at 5f49a59

Three alternating-order rounds on macOS compared the same 32-key history
with four durable pins per round. Both engines verified the current and
four retained maps through reopen, backup, restore and compaction.

| Engine | Commit p50 | Commit p95 | Commit p99 | Durable pin p50 |
| --- | ---: | ---: | ---: | ---: |
| Weekend DB | 8.996 ms | 10.003 ms | 11.052 ms | 8.972 ms |
| SQLite | 0.435 ms | 0.818 ms | 0.927 ms | 0.403 ms |

Each row pools 192 data commits and 12 separately timed pins. These
observations cover the local single-writer fixture. The accelerated
two-peer workload and deployed service budgets have separate evidence.

## Sixty-four retained roots on macOS and Linux

On November 25 the private Rust comparator ran against clean checkpoint
`49ddab548fa60fced67f04d666d429cd49746492` with Rust 1.100.0 on arm64
macOS/APFS and in an offline arm64 Linux container on ext4. Each of three
fresh-file rounds performed 128 commits of eight updates among 128 keys,
pinned every second commit, and reopened eight times. Both engines passed
the complete current and 64-root byte oracle through backup, restore and
compaction in every round. The checked-state digest was
`414107962869247620` on both platforms.

| Platform and engine | Durable commit p50 / p95 / p99 (ms) | Warm reopen plus full verification p50 / p95 / p99 (ms) | Verified restore range (ms) |
| --- | --- | --- | --- |
| macOS, weekend-db | 8.98 / 9.98 / 10.08 | 16.64 / 23.45 / 26.08 | 64.94–83.11 |
| macOS, SQLite 3.54.0 | 0.25 / 0.75 / 1.14 | 7.87 / 9.00 / 9.30 | 20.07–21.92 |
| Docker Linux, weekend-db | 0.32 / 0.63 / 2.84 | 13.53 / 14.98 / 21.93 | 52.55–53.20 |
| Docker Linux, SQLite 3.40.1 | 0.18 / 0.25 / 0.38 | 9.53 / 10.75 / 10.76 | 19.87–21.41 |

Quantiles pool 384 commits and 24 reopens per engine and platform. With
24 observations, reopen p99 is the largest observed sample. The compacted
weekend-db file occupied 5,201,920 logical bytes in each round. SQLite
retained 1,136 of 1,152 version rows in a 352,256-byte compacted main file.
At the size observation the WAL was empty on both platforms and macOS
also reported a 32,768-byte shared-memory file. These single-writer,
warm-cache measurements leave deployment concurrency and hardware budgets open.

Reproduce from the checkpoint with Rust 1.100.0 first on PATH, the locked
dependencies cached and a fresh output directory on the tested filesystem.

```sh
cargo xtask sqlite-baseline --revision 49ddab548fa60fced67f04d666d429cd49746492 \
  --commits 128 --keys 128 --batch 8 --payload 256 --retain-every 2 \
  --reopens 8 --rounds 3 --output "$OUTPUT"
```

The retained raw reports have SHA-256
`52e26c8cccc2db9b549bf459f08f6559f765ae94bceb1bd616149bff24daf80b`
(macOS) and `7b75d886aa3300ae85b985a735258bba7f035bb368f3be13bd273df81b5b8dd0`
(Linux).

### Resident memory with four and 64 retained roots

Controller `7f74949` repeated the 128-key workload above against the
same archived engine. The four-root runs pinned every 32nd commit and
the 64-root runs pinned every second commit. Adding `--sample-rss` to
the command recorded each worker's RSS during the full round. All 24
workers passed the current/retained byte checks, including maintenance.
The four-root digest was `16897395541532850317` on both platforms.

| Platform and engine | Four roots, largest observed RSS by round (KiB) | 64 roots, largest observed RSS by round (KiB) |
| --- | --- | --- |
| macOS, weekend-db | 6,048 / 5,872 / 6,176 | 14,704 / 14,512 / 14,688 |
| macOS, SQLite | 3,200 / 4,080 / 3,360 | 6,320 / 6,752 / 6,368 |
| Docker Linux, weekend-db | 4,840 / 4,840 / 4,844 | 6,840 / 6,844 / 10,812 |
| Docker Linux, SQLite | 308 / 292 / 4,264 | 6,556 / 6,556 / 6,888 |

Two short Linux SQLite rounds supplied only one sample apiece. Their
308 and 292 KiB observations give little information about memory use
after startup. All sampled peaks are lower bounds on whole-process peak
RSS. The harness measures the worker and its verification code together.
Use the separate timing-only run above for latency.

The development proof directory `retained-baseline-49ddab5` holds all
four reports. Their SHA-256 digests in four-root, then 64-root order are
`7fac5020742be61299a79f726c97450dffc20d73e35f205257aab4e1060cf44f`
and `d34a4ef515ae40c4d60b853ef0d9d7a5bf415b9d9c6a15cefd30030a953d288c`
for macOS, and
`e1be1c98064aff2b335bd6428801a161c82cca0c64b8e45014c8cf59a6d32269`
and `2f063d82e1fe224beacdf0a6432134024a9d7da84ad6df4ee7254cc3754a2125`
for Linux.

### Fixed writer arrivals with 64 retained roots

Checkpoint `b07977a79292e18f4197e826e58f9523ee77ab34` repeated the
64-root workload with one writer offering 40 and 1,000 requests per second.
Each rate used three fresh-file rounds per engine and platform, alternating
engine order. Rust 1.100.0 built the locked fixtures on arm64 macOS/APFS and
offline arm64 Docker Linux/ext4 (two vCPUs and 2 GiB). The native SQLite
versions were 3.54.0 and 3.40.1, respectively. The comparator retained the
same WAL, FULL and fullfsync settings, with RSS sampling disabled.

Arrivals start immediately after seeding. Each deadline is its zero-based
request number times the selected interval. A request is ready at the later
of its deadline and the previous request's finish. Queue time covers the
deadline to the ready time. Dispatch covers ready time to worker start,
including timer and scheduler delay. Service covers start through payload
preparation, the durable transaction and any separately durable pin. Response
covers the deadline through service completion. The original commit and pin
measurements still time their own calls. The driver checks each request's
ordering and measured transaction and pin durations before accepting a round.

| Platform and engine | Offered writes/s | Queued / 384 | Response p50 / p95 / p99 (ms) | Queue p99 (ms) | Dispatch p99 (ms) | Commit / pin p99 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS, weekend-db | 40 | 46 | 15.968 / 26.011 / 26.975 | 1.975 | 8.072 | 10.181 / 15.831 |
| macOS, SQLite | 40 | 0 | 7.688 / 11.314 / 12.368 | 0.000 | 10.024 | 2.440 / 1.439 |
| macOS, weekend-db | 1,000 | 381 | 777.113 / 1491.031 / 1561.037 | 1543.053 | 0.001 | 10.098 / 9.998 |
| macOS, SQLite | 1,000 | 219 | 1.072 / 2.446 / 4.034 | 3.034 | 0.315 | 1.626 / 1.064 |
| Docker Linux, weekend-db | 40 | 0 | 7.896 / 13.607 / 14.690 | 0.000 | 10.201 | 4.162 / 1.886 |
| Docker Linux, SQLite | 40 | 0 | 8.015 / 12.281 / 13.526 | 0.000 | 10.242 | 3.207 / 1.304 |
| Docker Linux, weekend-db | 1,000 | 132 | 0.876 / 1.260 / 1.915 | 0.915 | 0.828 | 1.062 / 0.857 |
| Docker Linux, SQLite | 1,000 | 62 | 0.675 / 1.199 / 1.753 | 0.753 | 0.830 | 0.952 / 1.100 |

Quantiles pool 384 data writes and 192 pins per engine, platform and rate.
The macOS weekend-db worker completed about 75 requests per second while
draining the 1,000/s burst. Dispatch was the largest measured source of
delay in the 40/s SQLite runs on both platforms, with zero queued requests.
The Linux 1,000/s results cover a 128-request burst. Sustained service rates
and production-device budgets remain open.

```sh
for period in 25000 1000; do
  cargo +1.100.0 xtask sqlite-baseline \
    --revision b07977a79292e18f4197e826e58f9523ee77ab34 \
    --commits 128 --keys 128 --batch 8 --payload 256 --retain-every 2 \
    --reopens 8 --rounds 3 --write-period-us "$period" --output "$OUTPUT-$period"
done
```

Both platforms passed the four controller and four standalone SQLite tests
in debug and release, plus a small unpaced run. Fresh extraction reproduced
all 3,072 paced samples and their quantiles. A separate native verifier
opened 72 paced and 12 unpaced compacted, backup and restored images, and
compared every current and retained value against a forward replay of the
workload. It queried SQLite's integrity check and rechecked the Weekend DB
revision and retained IDs. The paced rounds all reported digest
`414107962869247620`. The [proof checksums](decisions/sqlite-arrivals-b07977a.sha256)
bind the local archive's exact sources, workers, raw logs and replay tools.

## Full-width edits at 100 offered writes per second

At `1277b6b`, each of 128 transactions replaced **all 32 keys** with new 512-byte values. Every second transaction added a separately durable bookmark. The two optimized workers ran twice on each platform, reversing their order in the second round. Each reopened four times and checked the current view and all 64 retained views through backup, restore and compaction. All eight runs reproduced digest `17443287787374792273`, also calculated independently from the expected epoch and key bytes.

| Platform and engine | Response p50 / p95 / p99 (ms) | Queue p99 (ms) | Commit p99 (ms) | Compacted bytes |
| --- | ---: | ---: | ---: | ---: |
| macOS arm64 APFS, Weekend DB | 323.052 / 707.030 / 791.973 | 771.107 | 15.711 | 8,675,328 |
| macOS arm64 APFS, SQLite | 6.914 / 20.285 / 28.746 | 18.746 | 10.910 | 1,257,472 |
| Docker Linux arm64 ext4, Weekend DB | 4.508 / 7.960 / 8.526 | 0.000 | 4.131 | 8,675,328 |
| Docker Linux arm64 ext4, SQLite | 4.198 / 9.324 / 12.055 | 2.055 | 8.559 | 1,224,704 |

The p99 queue delay shows that the macOS Weekend DB worker fell behind the 10 ms arrivals during these bursts. Docker Linux kept pace at p99 on the same workload. The 256 samples per engine and platform are pooled nearest-rank quantiles. Queue time measures how long a scheduled request waited for the preceding request to finish. Response includes dispatch, edit and any pin due on that request. The SQLite sizes include its observed WAL and shared-memory files. Timing covers these development machines and this short schedule.

The [evidence checksum](decisions/sqlite-fullwidth-1277b6b.sha256) binds the frozen source, four workers, raw samples and analysis script. The worker arguments after the fresh output path were `128 32 32 512 2 4 10000`. Fresh extraction reproduced the worker hashes and the table.

### Time inside macOS durability barriers

Two instrumented repeats of the full-width workload timed each successful `fcntl(F_FULLFSYNC)` in the native adapter. Each of the 256 data commits and 128 bookmark commits issued exactly three successful calls during its measured publication. The three barriers together consumed **74.1–75.4% of data commit time** and **92.2% of bookmark commit time**. No single barrier dominated. The six per-round means for the three data barriers ranged from 2.51 to 3.04 ms.

Across complete write requests, including staging the edit and performing every other bookmark, the barrier calls accounted for 77.4% and 78.6% of service time. Instrumented mean service times were 16.39 and 15.12 ms. Unmodified worker runs bracketing the probes measured 14.49 and 16.41 ms. Each exceeded the 10 ms arrival interval. This explains why that schedule accumulated queue delay even with a single writer. The measured syscall elapsed time includes any scheduling delay inside the call.

The probe added timestamps and stderr records in a scratch build. All four runs verified the current view and 64 retained views after reopen and maintenance. The [restored evidence](decisions/fullsync-attribution-1277b6b.sha256) includes the source archive, instrumentation patch, both executables, operation timings and verifier.

### Peak resident memory with one or 64 retained views

Each fresh worker replaced the same 32 keys in each of 128 paced transactions. One schedule retained the final revision. The other retained every second revision. A parent process used `wait4` to collect the child's lifetime peak RSS on exit, converting Linux KiB to bytes. The measurement includes the worker's verification data, four reopens, backup, restore and compaction. It cannot attribute the peak to an individual phase or allocator.

| Platform and worker | One retained view, MiB (runs 1 / 2) | 64 retained views, MiB (runs 1 / 2) |
| --- | ---: | ---: |
| macOS arm64 APFS, Weekend DB | 7.17 / 7.05 | 19.84 / 19.42 |
| macOS arm64 APFS, SQLite | 8.36 / 8.38 | 9.45 / 9.50 |
| Docker Linux arm64 ext4, Weekend DB | 5.79 / 5.79 | 13.39 / 13.39 |
| Docker Linux arm64 ext4, SQLite | 7.36 / 7.29 | 8.43 / 8.42 |

The second round reversed both history and engine order. All 16 processes exited successfully. An independent replay computed the expected digest for each history schedule and matched every report. The [RSS evidence](decisions/fullwidth-rss-1277b6b.sha256) contains the measurement wrapper, command script, raw observations and replay. Its worker hashes identify the binaries in the [full-width benchmark archive](decisions/sqlite-fullwidth-1277b6b.sha256).

### Full-width 256-key edits with packed pages at e53fbd5

The default format reached the 64 MiB image limit on macOS and Docker Linux during the first schedule, before its only bookmark. On macOS the 66,064,384-byte file reopened at revision 63. An independent reader checked all 256 values at edit 61 and confirmed the same file hash after close.

A scratch build changed only the Weekend DB fixture's creation call to `Database::create_file_with_options(&path, weekend_db::DatabaseOptions::default().with_packed_pages())`. Both formats have the same 64 MiB capacity. The release workers took arguments `128 256 256 64 128 4 25000` for one final bookmark and `128 256 256 64 2 4 25000` for 64 bookmarks. Each edit replaced every key. The second round reversed the engine and history order. Both hosts ran on the same development machine, with Docker Linux on ext4 and native macOS on APFS. The schedules overlapped, so the measurements include host contention.

| Host | Engine | Bookmarks | Response p50 / p95 / p99 (ms) | Queue p99 (ms) | Compacted bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| macOS | Packed | 1 | 15.986 / 20.039 / 21.947 | 0 | 57,344 |
| macOS | SQLite | 1 | 10.417 / 16.926 / 20.229 | 0 | 73,728 |
| Linux | Packed | 1 | 11.095 / 15.381 / 16.592 | 0 | 57,344 |
| Linux | SQLite | 1 | 8.947 / 15.355 / 19.027 | 0 | 40,960 |
| macOS | Packed | 64 | 18.052 / 27.897 / 35.945 | 10.945 | 2,121,728 |
| macOS | SQLite | 64 | 11.500 / 19.187 / 23.051 | 0 | 1,396,736 |
| Linux | Packed | 64 | 11.307 / 17.331 / 19.046 | 0 | 2,121,728 |
| Linux | SQLite | 64 | 10.022 / 16.502 / 18.334 | 0 | 1,363,968 |

Each row pools 256 requests using nearest ranks. Response includes any bookmark due on that request. SQLite sizes include observed sidecars. Packed files closed at 4,796,416 bytes with one bookmark and 5,054,464 with 64. The macOS packed worker accumulated queue delay in the heavier schedule at 40 offered edits per second. These short bursts leave sustained service limits open.

All 16 runs verified reopen, backup, restore and compaction. Independent replay reproduced digests 16318390052687920013 and 11284625722134622521 for one and 64 bookmarks. Fresh extraction verified 35 payload hashes, recomputed the timing table and reopened the default-format file. The [archive checksum](decisions/sqlite-packed-e53fbd5.sha256) binds the original source, scratch build instructions, binaries, logs, samples and replay.

### 512 retained revisions at 48d3482

On both hosts the [maintained comparison](../tools/sqlite-baseline/README.md) replaced 32 keys with 64-byte values every 25 ms and committed a separate durable bookmark after every edit. Each worker ran twice, reversing the order in round two. Response includes the bookmark. Percentiles pool 1,024 requests per row. Restore includes verification and is reported separately for the two rounds.

| Host | Engine | Response p50 / p95 / p99 (ms) | Restore with verification (ms) | Compacted bytes including sidecars |
| --- | --- | ---: | ---: | ---: |
| macOS APFS | Packed | 19.093 / 22.968 / 26.999 | 118.9 / 112.9 | 6,389,760 |
| macOS APFS | SQLite | 8.907 / 13.808 / 18.198 | 632.1 / 630.8 | 1,421,312 |
| Docker Linux ext4 | Packed | 9.424 / 16.651 / 43.638 | 65.0 / 58.4 | 6,389,760 |
| Docker Linux ext4 | SQLite | 6.162 / 11.715 / 15.548 | 709.6 / 698.2 | 1,388,544 |

The packed files closed at 14,217,216 bytes before compaction. The packed worker queued 17 requests on macOS and 30 on Linux. The two hosts shared hardware and ran concurrently. SQLite spent longer in verified restore, which checks the history through the comparison's version queries. These timings describe the complete fixture operations on this host.

All eight executions matched digest 13048948268906098925. After fresh extraction, an independent macOS reader checked every key in the current view and all 512 retained revisions in each of 12 packed images, including backups and restores. The SQLite replay ran integrity checks and verified all retained IDs, epochs and payloads in the corresponding 12 SQLite databases. Each main database file kept its hash. The [proof archive](decisions/sqlite-history-48d3482.sha256) also reproduced the response quantiles.

### Partial updates and version identity at 5bceed5

The SQLite verifier used to accept a version moved to an earlier edit when its payload and all visible values stayed the same. In the five-key fixture, bookmark 3 inherits key 2 from edit 2. Moving the version to edit 1 preserved the current view and the old verifier returned success. The comparator now reads the version epoch selected by SQLite and compares it with the epoch encoded in the payload. This check applies to the current and every retained view.

| Control | Passing case | Rejected case |
| --- | --- | --- |
| `r1-sqlite-version-epoch` | Key 2 carries edit 2 in both the row and payload | Moving the row to edit 1 fails the epoch check |
| `r1-sqlite-retained-state` | The inherited value matches the forward replay | Restoring the epoch and changing payload byte 16 fails at bookmark 3 |

Run `cargo +1.100.0 xtask mutations --case r1-sqlite- --toolchain 1.100.0 --output target/sqlite-controls-debug` after fetching the standalone manifest's locked dependencies. Add `--release` and choose a fresh output directory for the optimized run. The regression first failed against the old verifier. Each control then disabled one comparison and the exact regression failed at the intended assertion on macOS and Docker Linux arm64 in both profiles. All six SQLite tests passed in each profile and all 16 planner and mutation tests passed on each host.

For the longer run, use the [comparison command](../tools/sqlite-baseline/README.md) with `--packed-pages --commits 511 --keys 32 --batch 3 --payload 64 --retain-every 2 --reopens 3 --rounds 1`. Both engines on both hosts matched digest 6117065254944644696. The final partial interval contributed bookmark 256. Independent replay of the [restored evidence](decisions/sqlite-version-5bceed5.sha256) checked all 1,559 required versions in each SQLite image and verified integrity and the ordered catalog. Both backups and restores contained 1,565 versions before reclamation. Each compacted database contained exactly the required 1,559.

### Workload decision pairs at c37bf43

The controller and SQLite worker compile the same forward replay. Each target has separate named tests and mutations. The following rows use the order of the predicates in each source guard. In each three-condition OR, 000 accepts the input and 100, 010 and 001 independently reject it. The nested two-condition OR uses the corresponding prefixes 00, 10 and 01. For pins, 00 skips the epoch and 10 or 01 saves it.

| Guard | Baseline | First condition | Second condition | Third condition |
| --- | --- | --- | --- | --- |
| Transactions | 5 commits, 4 keys, batch 1 | 513 commits | 257 keys | batch 5 |
| Payload and schedule | 16 bytes, one reopen, interval 2 | 15 bytes | 129 reopens | interval 0 |
| Byte budget | 64 commits, 256 keys, batch 256, 4,096 bytes, interval 1 | one commit at 4,097 bytes | 65 commits at interval 2 | 65 commits with batch 1 |
| Scheduled or final pin | edit 1 of 5, interval 2 | edit 2 | edit 5 | — |

The byte baseline lands exactly on the 1 MiB view and both 64 MiB aggregate limits. Each rejection exceeds only its named budget. The replay checks the originating edit for each of four keys at bookmarks 2, 4 and 5, including seeded keys at bookmark 2. The first interval mutation also matched the modulo expression and the source check rejected it before execution. Its replacement targets the admission guard alone.

After fetching the locked dependencies, run `cargo +1.100.0 xtask mutations --case r1-sqlite-work- --toolchain 1.100.0 --output target/sqlite-work-debug`. Add `--release` and choose a new output for the optimized campaign. On macOS and Docker Linux arm64 each profile ran six distinct baselines and detected all 22 changes. The [restored campaign](decisions/sqlite-work-c37bf43.sha256) checked all 304 process receipts, the exact failing tests, decision tables and copied source hashes.

### 256-key edits and 512 retained revisions at afc92dc

Use the same packed-page command with `--commits 512 --keys 256 --batch 256
--payload 64 --retain-every 1 --reopens 4 --rounds 2 --write-period-us 25000`.
The [tested merge](remaining-roadmap.md#pr-114-hosted-head-and-test-merge)
ran serially on macOS and Docker Linux. Each host reversed engine order in
round two. Each row pools 1,024 responses from scheduled arrival through
the edit and a separate durable bookmark.

| Host arm64 | Engine | Response p50 / p95 / p99 ms | Queued | Verified restore ms by round | Compacted bytes with sidecars |
| --- | --- | ---: | ---: | ---: | ---: |
| macOS APFS | Packed | 21.899 / 25.956 / 29.028 | 86 | 351.5 / 348.8 | 16,875,520 |
| macOS APFS | SQLite | 11.488 / 21.002 / 24.000 | 7 | 6,967.6 / 6,944.5 | 10,964,992 |
| Docker Linux ext4 | Packed | 12.266 / 15.722 / 16.719 | 0 | 289.3 / 283.9 | 16,875,520 |
| Docker Linux ext4 | SQLite | 10.851 / 18.025 / 20.210 | 0 | 6,919.4 / 7,354.6 | 10,932,224 |

SQLite had a lower median and smaller footprint on both hosts. The
packed engine had lower Linux p99 and faster verified restore in this
fixture. Restore includes different history queries for the two engines.
These numbers measure the application contract and include that work.

All eight workers matched digest `6057635051539765093`. The independent
reader scanned 256 keys in each current view and 512 retained views for
all 12 packed main, backup and restored files. The corresponding 12 SQLite
files passed integrity checks and direct version and payload comparison.
All 24 main file hashes stayed unchanged.

### Indexed SQLite history at 9a2584e5

Use this result for the 512-bookmark comparison. The earlier SQLite
query grouped all visible versions by key for every bookmark. The macOS
query plan showed a scan of `versions` each time. The updated worker
loads distinct keys from the database once per verification or garbage
collection pass, then seeks each visible version with the existing
`(k, epoch)` primary key. Using observed keys preserves detection of
unexpected rows. The timed writes, schema, synchronization and validation
requirements are unchanged. A differential test compares all eight epochs
of a sparse history with the original grouped query.

In a single unpaced macOS diagnostic with one reopen, verified SQLite
restore fell from 7,049 to 334 ms, and verified reopen from 3,487 to
129 ms. These runs overlapped briefly and are diagnostic. The comparison
below ran the hosts serially, alternating engine order within each host.
It used SQLite 3.54.0 on macOS and 3.40.1 on Docker Linux. To reproduce
from a clean checkout at `9a2584e5`, build the private release xtask and run

```sh
target/release/xtask sqlite-baseline --revision "$(git rev-parse HEAD)" \
  --output target/measurement --packed-pages --commits 512 --keys 256 \
  --batch 256 --payload 64 --retain-every 1 --reopens 4 --rounds 2 \
  --write-period-us 25000 --sample-rss
```

Each row includes 1,024 scheduled edits with a separate durable bookmark.
Response runs from the scheduled arrival through bookmark completion.
Restore and compaction include verification. RSS is the largest sampled
worker observation in the two rounds, including fixture overhead.

| Host arm64 | Engine | Response p50 / p95 / p99 ms | Queued | Restore ms | Compaction ms | RSS KiB | Compacted bytes with sidecars |
|---|---|---:|---:|---:|---:|---:|---:|
| macOS APFS | Packed | 23.370 / 26.105 / 29.034 | 237 | 417 / 381 | 394 / 312 | 6,016 | 16,875,520 |
| macOS APFS | SQLite | 15.585 / 22.729 / 24.058 | 4 | 326 / 343 | 415 / 421 | 50,448 | 10,964,992 |
| Docker Linux ext4 | Packed | 12.532 / 15.279 / 16.130 | 0 | 302 / 289 | 245 / 219 | 4,572 | 16,875,520 |
| Docker Linux ext4 | SQLite | 10.966 / 18.267 / 22.256 | 7 | 332 / 326 | 448 / 416 | 27,532 | 10,932,224 |

SQLite restored faster on macOS and packed restored faster on Linux.
The earlier large restore gap depended on the application query. SQLite
had the lower median response and smaller files on both hosts. Packed
had lower Linux p99 and lower sampled RSS. The workers use different
oracles, including a forward history map in the SQLite worker. These
memory observations cover the entire process. Docker used two CPUs and
2 GiB on the same physical machine as the macOS run.

The [archive checksum](decisions/sqlite-seek-9a2584e5.sha256) binds the
workers, raw samples and database files. After fresh extraction on macOS
arm64, `bash restore` reproduced both response distributions per host.
The read-only observer checked every graph, revision and payload at the
head and 512 bookmarks in each of 12 packed files. SQLite integrity,
head, catalog and every ordered key, epoch and payload matched an
independent generator in all 12 SQLite files. The compacted files start
at epoch 1 and the backup and restored images include seed epoch 0.
All recorded artifact hashes matched before and after replay.

### Indexed history failure controls at 3e0239f0

The SQLite fixture now starts an immediate transaction before constructing
the keep set. It checks the independent required version count before
commit. Previously a count mismatch could fail the benchmark after the
deletion had committed. The fixture now rolls back on an early return,
including a failed deferred constraint at commit. The earlier timing
table remains specific to its original revision.

| Operation | Successful observation | Failure observation |
|---|---|---|
| Key refresh in verification and reclamation | A new temporary key table reflects all stored keys | A preexisting view supplies the right keys but cannot be dropped as a table. Both paths propagate the refresh error. |
| Read visible versions | Empty, single-row and multi-row views match the grouped query | Missing key table, invalid key type or width, text payload and negative epoch fail before acceptance. |
| Read bookmarks | All catalog entries and retained states match | Invalid ID and epoch preserve the column error. Damage to the last expected view fails even after earlier views pass. A misdated stored row preserves the epoch error. |
| Start reclamation | The worker obtains its own transaction and builds the keep set for every bookmark | An existing transaction remains active. A conflicting temporary table or incomplete version schema fails before deletion. |
| Delete and count | Surviving versions match the required count | An AFTER DELETE trigger fails after a deletion or reinserts discarded seed rows. Both restore the original count. |
| Commit | A fresh connection retries and verifies the surviving history | A deferred foreign-key failure rolls back. All pre-GC versions remain after reopen. |

The [ledger](decisions/current-scope.json) binds 21 decisions to seven
tests. The [archive](decisions/sqlite-errors-3e0239f0.sha256) contains
the four mutation campaigns and a separate unpaced macOS run. After
extraction on macOS arm64, run `bash audit` and `bash check-images`.
The independent generator compares SQLite integrity, head, ordered
bookmarks and every key, epoch and payload. It expects 131,328 versions
in backup and restore and 131,072 after compaction for 512 bookmarks
with all 256 keys replaced at each epoch.

### 1,024 retained revisions at b432755b

Each transaction replaced all 256 keys with 64-byte values and booked a
separate durable snapshot. The two rounds reversed engine order, with four
reopens per round. The macOS arm64 and Docker Linux arm64 runs used the
same machine sequentially. Worker arguments after the output path were
`1024 256 256 64 1 4 25000` with packed pages and RSS sampling enabled.

| Host | Engine | Response p50 / p95 / p99 (ms) | Queued of 2,048 | Restore (ms) | Compact (ms) | Peak sampled RSS (KiB) |
|---|---|---:|---:|---:|---:|---:|
| macOS | Packed | 23.295 / 26.602 / 29.285 | 352 | 727 / 792 | 598 / 578 | 7,952 |
| macOS | SQLite | 16.405 / 25.089 / 26.669 | 111 | 679 / 677 | 862 / 861 | 95,520 |
| Linux | Packed | 12.199 / 15.109 / 16.800 | 5 | 530 / 530 | 432 / 430 | 6,940 |
| Linux | SQLite | 10.974 / 18.031 / 20.665 | 1 | 676 / 668 | 861 / 861 | 43,208 |

Response starts at scheduled arrival and includes both durable operations.
At 40 arrivals/s, the packed macOS worker queued 17.2% of arrivals. Both
Linux p99s stayed below the 25 ms interval. RSS covers the entire worker.
The 64 MiB oracle limit applies to copied retained payloads alone, with
16 MiB in this schedule. These warm-cache measurements include the updated
verifier, which computes the last edit directly from the cyclic key order.
They do not isolate the effect of doubling history.

All eight worker runs returned digest `15389756238986411757`. Extract the
[archive](decisions/sqlite-history-b432755b.sha256) on macOS arm64 and run
`bash restore`. It recomputes response ranks, checks artifact hashes and
replays the main, backup and restored images. The packed reader checks the
graph and every key in current and retained views. The SQLite observer
checks integrity, head, ordered bookmarks and every version against an
independent generator.
