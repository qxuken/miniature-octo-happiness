# V2 compaction memory at eaf3c5e8

Two [retained list graphs](soak.md#larger-graphs-and-recovery) open
at 16 MiB but exhaust that engine budget during in-place compaction.
This experiment used the original macOS files on macOS and Docker Linux
arm64. All three builds used Rust 1.100.0 release mode on
`eaf3c5e87edfbbd4641cc712cb19d71a994c09a7` with temporary patches
in the [pinned archive](decisions/compaction-headroom-eaf3c5e8.sha256).
The [production follow-up](#native-integration-at-ae98c7ad) scopes the window to private replacement files.

## Cause and options

V2 keeps the entire encoded append in charged 64 KiB segments until
`finish_creation`. This overlaps the recovered graph with almost the
full size of the replacement. Clearing the source serialization caches
already happens before encoding. Dropping the old graph before independent
verification cannot prevent this earlier peak.

At a 32 MiB budget the baseline measured the following on both hosts.
The counters cover live engine charges for this operation, excluding
the harness, process RSS and kernel buffers.

| Revision | Retained | Source bytes | Live after clearing caches | Open peak | Peak through encoding | Peak through verification | Replacement bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 393 | 6 | 15,900,672 | 3,763,144 | 3,992,992 | 17,882,568 | 17,882,568 | 13,828,096 |
| 522 | 8 | 14,123,008 | 4,651,608 | 4,881,504 | 16,985,432 | 16,985,432 | 12,050,432 |

The two experimental variants reused the fresh-file writer with V2
encoding. One submitted object parts directly. The other accumulated
up to 64 KiB before draining to the same region-sized backend. Neither
changed the format, sync calls, independent verification or exchange
code. The window saved **77% and 70%** of peak charged memory respectively.
Direct writes saved another 65,536 bytes but took longer on macOS.

| Host | Revision | Mode | Peak at 32 MiB | Refused budget | Passed budget | Median ms | Max ms |
|---|---:|---|---:|---:|---:|---:|---:|
| macOS | 393 | Baseline | 17,882,568 | 17,858,007 | 17,858,008 | 102.63 | 114.27 |
| macOS | 393 | Direct | 4,100,328 | 4,100,327 | 4,100,328 | 117.40 | 129.21 |
| macOS | 393 | Window | 4,165,864 | 4,165,863 | 4,165,864 | 96.68 | 116.96 |
| macOS | 522 | Baseline | 16,985,432 | 16,964,711 | 16,964,712 | 97.04 | 106.94 |
| macOS | 522 | Direct | 4,995,928 | 4,995,927 | 4,995,928 | 105.24 | 107.15 |
| macOS | 522 | Window | 5,061,464 | 5,061,463 | 5,061,464 | 86.63 | 90.59 |
| Docker Linux | 393 | Baseline | 17,882,568 | 17,858,007 | 17,858,008 | 71.58 | 73.41 |
| Docker Linux | 393 | Direct | 4,100,320 | 4,100,319 | 4,100,320 | 66.97 | 68.96 |
| Docker Linux | 393 | Window | 4,165,856 | 4,165,855 | 4,165,856 | 66.05 | 68.33 |
| Docker Linux | 522 | Baseline | 16,985,432 | 16,964,711 | 16,964,712 | 65.84 | 70.45 |
| Docker Linux | 522 | Direct | 4,995,920 | 4,995,919 | 4,995,920 | 62.70 | 63.90 |
| Docker Linux | 522 | Window | 5,061,456 | 5,061,455 | 5,061,456 | 61.07 | 65.38 |

All memory columns are bytes. Binary search between 1 and 32 MiB
found adjacent budgets, then repeated both endpoints. These observations
do not establish monotonicity across untested budgets. Geometric growth
can fall back to exact reservations. Nine timed samples per row used
32 MiB, fresh input copies and stage instrumentation. The hosts ran
concurrently in fixed mode order. Treat latency as exploratory.

Across 468 trials (39 per row) each fresh copy reopened before and
after the attempt. The original graph oracle checked every current
and retained pair, payload, revision and bookmark. Refusals had to
return `Limit` and preserve every input byte. Every successful output
matched its baseline, including the explicit 16 MiB attempts for
both experimental modes. Baseline 16 MiB attempts failed on both hosts.
The two hosts produced identical output bytes for each revision.

## Integration constraints

The experiment recommended the bounded window first for **private replacement scratch**
on macOS and Linux. The prototype routed all nonzero V2 creations
through the new path to isolate memory cost. Shipping that patch as
written would change write order for other callers, including fresh
backup destinations where preflight budget refusal must leave zero bytes.
Keep those callers staged. Native scratch may contain a partial tail
before header initialization. Exercise failure before each drain, after
partial progress, at publication and during recovery. Preserve the
canonical file, separate follower acknowledgment, three durability
barriers, both verification passes and safe orphan handling. Recheck
the nested soak refusal threshold once the implementation changes.

## Reproduction

Verify the SHA-256 above against `compaction-headroom-eaf3c5e8` on the
NAS, then extract to an empty directory. Run the following from the
tested checkout with the offline Rust cache and a new output path.

```sh
bash "$extracted/verify" > "$extracted/reviewed"
cmp "$extracted/summary" "$extracted/reviewed"
bash "$extracted/run" "$new_output"
```

The first two commands recheck archived hashes, compare final images
and reconstruct the table from the observed search and sample rows.
The third builds the variants from a Git archive and repeats all 234
attempts on one host. Keep the output outside the checkout. The
archived Docker wrapper records the local tool image and ext4 volume.
For a Linux rerun copy the scripts, patches, revision, Rust sources
and two input directories into a fresh directory with no `linux`
subdirectory before invoking the wrapper from the checkout. Scratch
files from refused attempts stay inside the output tree.

## Native integration at ae98c7ad

Commit `ae98c7ad2d50472b70eb9d0dc184570b6f8fef8a` uses the bounded
writer for private V2 replacement scratch on macOS and Linux. This
includes migration into V2. Packed writes retain their own selection.
Caller-owned V2 destinations still stage the append. The native
regression builds a graph with two generations of 128 values. With
512 KiB it requires backup refusal before the first write and successful
in-place compaction. It compares the complete compacted file with an
unconstrained backup and reads every value at revisions 2 and 4.

Both original list images passed at 16 MiB on both arm64 hosts.
Each combination repeated the 39 attempts above on the uninstrumented
engine, including one-byte boundary checks. All 156 attempts preserved
the original on refusal or matched the archived staged output on success.
The public read oracle verified all current and retained values on
each side of each attempt.

| Revision | macOS refused / passed bytes | Docker Linux refused / passed bytes |
|---:|---:|---:|
| 393 | 4,165,863 / 4,165,864 | 4,165,855 / 4,165,856 |
| 522 | 5,061,463 / 5,061,464 | 5,061,455 / 5,061,456 |

The simulation compared the staged and scratch paths on the same
retained graph. Scratch issued 51 region writes before writing the
header. An I/O error and a durable 137-byte tear at every tail write
left no reopenable scratch root, even after persisting pending writes.
An empty scratch returned `Corrupt`. A headerless tail returned
`UnsupportedFormat`. Both completed images had three syncs. A local
macOS debug sweep refused 209 staged allocations and 196 scratch
allocations before success. It checked lease release, live charges,
absence of any sync on refusal and unchanged source bytes.

Both hosts ran native process interruption and the before/after
compaction callback sweep in debug and release. The nested 1,024-key
soak completed 32 rounds and reached revision 2,106 with eight bookmarks.
At round nine, both hosts reopened all roots before and after refusal
at 4,325,376 bytes, verified the file byte for byte and retried at
16 MiB with the partial scratch left in place. See [soak protocol](soak.md).
Earlier 8 MiB refusal receipts from both hosts replayed successfully.

| Host | Passed / ignored per profile | Mutation controls detected per profile | Soak ms | Reader iterations |
|---|---:|---:|---:|---:|
| macOS arm64 | 940 / 7 | 5 / 5 | 27,322 | 35,904,007 |
| Docker Linux arm64 | 989 / 5 | 5 / 5 | 17,723 | 12,321,090 |

Counts combine the engine library, twelve integration suites, xtask
binary and standalone driver. Timings include concurrent test work.
The controls cover scratch selection, lease and encoding error propagation,
the native call site and the earlier packed lease control. The
[decision ledger](decisions/v2-scratch-current.md) preserves the scope
of the 44 prior rows. Source reconciliation has 13,268 records and
7,959 tooling gaps. Compiler MC/DC and device-level power loss remain open.

### Recheck the native results

Verify the [archive pin](decisions/v2-scratch-ae98c7ad.sha256) in
`qualification-ae98c7ad` on the NAS. Extract into a new directory.
Use a clean checkout of the tested commit with Rust 1.100.0, jq and
the offline Cargo cache.

```sh
cargo +1.100.0 build --offline --locked -p xtask
bash "$extracted/review" > "$extracted/repeated.log"
cmp "$extracted/review.log" "$extracted/repeated.log"
```

The review checks logs, mutation results, final image comparisons and
receipt replay. To repeat execution on the current host, choose a
new directory outside the checkout and use the archived inputs.

```sh
mkdir "$fresh"
bash "$extracted/qualify" "$extracted" "$fresh/qualify"
bash "$extracted/boundary" "$extracted" "$fresh/boundary"
bash "$extracted/mutate" "$extracted" "$fresh/controls"
```
