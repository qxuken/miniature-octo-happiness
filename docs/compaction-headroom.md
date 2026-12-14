# V2 compaction memory at eaf3c5e8

Two [retained list graphs](soak.md#larger-graphs-and-recovery) open
at 16 MiB but exhaust that engine budget during in-place compaction.
This experiment used the original macOS files on macOS and Docker Linux
arm64. All three builds used Rust 1.100.0 release mode on
`eaf3c5e87edfbbd4641cc712cb19d71a994c09a7` with temporary patches
in the [pinned archive](decisions/compaction-headroom-eaf3c5e8.sha256).
The production encoder remains unchanged.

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

Adopt the bounded window first for **private replacement scratch**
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
