# Work remaining after the first review checkpoints

## Tier A source review on 30 December 2026

The [current ledger](qualification.md) has **zero open source records**
across 4,143 runtime, 348 driver and 9,102 tooling decisions. The 5,980
AST blind spots remain explicit. This closes individual source review
for this inventory. Compiler MC/DC, native platform evidence, release
qualification and the other [release gates](#follow-up-implementation-and-qualification)
remain open.

Starting at `0153bbe8`, the last 72 Tier A records have three different
forms of evidence.

- **40 executable controls** include 13 assertions, 11 loops and 16
  propagation sites. All 40 rows matched the debug and release proposals.
  Sixteen had complete natural outcomes in both profiles. The other 24
  use bounded or injected controls. Two pressure loops require an early
  break on refusal. Worker controls retain join and cleanup obligations.
  Controller transcripts check routing. The legacy allocator fixture
  runs the original caller with the current allocator.
- **30 [source invariants](decisions/tooling-invariants.md)** describe
  constrained inputs. The independent domain audit compared 29 on macOS
  and 28 on Linux, covering all 30 between them. Each host rejected
  168 changes to the event sets. Invariants carry no independent-condition
  execution credit.
- **Two [dispatch models](decisions/tooling-dispatch.md)** check 77 source
  arms across 162 platform projections and reject one wrong destination
  per projection. These checks do not run delegates. The structural Linux
  fallback behind the guest return receives no natural execution credit.

Across #130, the 1,387 decisions comprise 829 assertion, 317 iteration
and 209 propagation bindings plus the 32 invariant and dispatch reviews.
At admission, 943 of the 1,355 executable decisions had complete natural
outcomes in both profiles. Three loops gained complete outcomes in later
fixtures for history, registers and soak. The latest split is 946 complete
and 409 using bounded or injected evidence. Two earlier ordered-loop
diagnostics moved from line 1320 to 1371 of the generated compound
fixture. Both first-omission trials still hit the same
`assertion failed: source.is_file()` at column 9. The other 13,519
records outside the new batch and those two pins matched after normalizing
ledger line numbers.

### Full replay results

Run the [discovery and independent pinned checks](tooling-review.md)
in debug and release with Rust 1.100.0. The macOS arm64 and Docker
Linux arm64 inventories matched byte for byte. Each profile on each host
checked 7,555 named bindings, reconciled 8,571 Tier A records and rejected
42,855 altered records. Both review queues were empty. The open-pair
planner had zero eligible rows. These are the pinned counts per profile.

| Partition | Assertion controls | Iterations | Propagations |
|---|---:|---:|---:|
| macOS standard | 3,997 at 2,405 decisions | 698 | 3,897 |
| Linux quota | 280 at 163 decisions | 16 | 376 |

Earlier macOS runs hit the 20-second child deadline under load or
stopped during a host restart. Failed and interrupted runs supplied no
credit. Four expensive fixtures now run alone within each runner.
The macOS campaign before the supervisor path fix completed all 12
stages on the first attempt, with the original deadline, output and
cleanup checks intact. All six macOS arrays of reviewed cases matched
the completed pre-review replay. The runner now selects the executable
reported by Cargo for the current build, including an explicit target.
The macOS workspace passed 1,635 tests per profile with 21 ignored.
Formatting, strict inventory Clippy, MSVC inventory test compilation
and Linux operations smoke also passed.

### Development verification

The [incremental preview](tooling-review.md#incremental-development-checks)
now checks for callers across tracked Rust fragments. External Cargo
patches, directory sources and tool overrides force a full preview.
Changing the timing switch alone leaves trial selection unchanged.
The Linux review job now fetches the locked atomic-model dependencies
before offline observations.

Repeat the [quota fixture edit](#measured-feedback-time) in a disposable
checkout. Seed with timing disabled, enable it for the selected and
full runs, then repeat with warm builds in both orders. On macOS arm64,
Rust 1.100.0, four lanes, the selector kept 3 of 22 rows and 4 of 42
trials. Every selected row and trial agreed with its full counterpart.
An explicit `CARGO_BUILD_RUSTC` pointing at the same compiler forced
22 rows even after seeding with the override.

| Order | Debug selected / full (s) | Release selected / full (s) |
|---|---:|---:|
| First timed run, selected first | 15.12 / 18.43 | 10.04 / 12.72 |
| Warm, selected first | 14.71 / 19.81 | 9.16 / 13.47 |
| Warm, full first | 14.88 / 27.67 | 11.33 / 12.65 |

These measurements include build cost and concurrent host work. The
table uses the selector with the Cargo metadata check for
external dependencies. Before that check, the first timed comparison
took 52.05 / 21.84 s debug and 25.81 / 13.36 s release. Even a warm
release comparison took 12.86 / 11.60 s. The trial reduction is
repeatable, but a short preview can still cost more than a full run.
No preview contributes to qualification.

## Guard, allocator and controller replay on 29 December 2026

Starting at `67d6073c`, **54 of 126 open decisions closed** across 16
files and six targets. This brings #130 to 1,315 of 1,387. The
72 decisions then remaining fell into 49 groups.

- [50 assertions](decisions/tooling-observed-tier-a.md) have complete
  natural outcomes in both profiles. The 83 new controls include
  one-way native status checks and pointer guards, command transcripts,
  a worker commit count and five paired error checks. The review queue
  checks the named success and residual separately for each pair.
- [Four loops](decisions/tooling-loops.md) check the FFI operation
  sequence and ownership. One has complete natural outcomes. Three rely
  on bounded omission controls. Across #130, 927 decisions have complete
  natural outcomes in both profiles and 388 use bounded or injected
  evidence.
- Targeted Miri runs on disposable fixtures passed four probe and four
  allocator baselines. All 35 probe and eight allocator controls reached
  the expected assertions without reported undefined behavior or leaks.
  These fixtures simulate an owned block and a saturated handle count.
  They cannot establish system OOM behavior or delivered ABI safety.

### Reproduction and results

Run the [full discovery and independent pinned campaigns](tooling-review.md)
with Rust 1.100.0, debug and release, on macOS arm64 and Docker Linux
arm64. Both inventories matched byte for byte. Each platform checked
7,515 named bindings, replayed 61 tooling pairs and rejected 42,855
altered records per profile. All 54 admitted rows matched their drafts.
The other 13,539 records matched after normalizing ledger line numbers.
No draft remained. Each profile matched the following reviewed counts.

| Partition | Assertion controls | Iterations | Propagations |
|---|---:|---:|---:|
| macOS standard | 3,978 at 2,392 decisions | 687 | 3,881 |
| Linux quota | 280 at 163 decisions | 16 | 376 |

All 12 macOS campaign stages completed on the first attempt with the
two profiles run serially. The macOS workspace passed 1,635 tests per
profile with 21 ignored. Formatting, strict inventory Clippy, MSVC
inventory test compilation and Linux operations smoke passed.
No preview supplied a verdict. Compiler MC/DC remains a separate gate.

### Next decisions

The queues agree on 47 additional inputs, 22 first observations and
three missing controls. These groups need different approaches.

| Group | Next check |
|---|---|
| Supervisor, soak and writer synchronization | Observe stop, join and retirement through independent counters. Preserve worker cleanup and keep child setup outside ordinary mutation. |
| Platform-specific paths | Check native execution before crediting platform branches. Command transcripts only establish dispatch. The archived allocation hook in `compound.rs` requires a different engine build. |
| Resource limits | A successful pressure test breaks before exhaustion. Define an early-exit contract for `resource-envelope/src/main.rs` lines 214 and 379. |
| Constrained inputs | Review unreachable alternatives after version and command validation, modulo arithmetic and exact chunk splits. The historical lookup in `review.rs` returns at most one row per reference. |
| Coupled conditions | In `xtask/src/replica_progress.rs` line 684, enumerate the four operands with the zero and nonzero tests complementary. At line 292, enumerate the eleven operands with both reads of `file` equal. Both profiles observed all four and fourteen feasible short-circuit rows respectively. Independent variation of the repeated condition remains unavailable. |

These source arguments leave the decisions open. Review the invariant
or simplify the source before changing their disposition.

## Incremental development verification on 29 December 2026

The [incremental preview](tooling-review.md#incremental-development-checks)
selects reviewed controls for edited tests while retaining fresh natural
observations and every eligible open trial. It shares the parsed inventory
and review across all three ledgers. **No qualification credit** comes
from selection, timings or previous success. The 126 open decisions
and all 13,593 review records are unchanged from `b09cb62b`.

### Measured feedback time

Rust 1.100.0, macOS arm64, four lanes, warm builds, test and dev debug
info disabled. Times in seconds include setup inside the preview test.
Each row is one paired run under variable host load. The full column
uses the same edited source with the selection baseline moved aside.

| Target | Profile | Selected / full rows | Selected / full trials | Selected | Full | Speedup |
|---|---|---:|---:|---:|---:|---:|
| native_quota | debug | 3 / 22 | 4 / 42 | 11.10 | 13.54 | 1.22× |
| native_quota | release | 3 / 22 | 4 / 42 | 7.26 | 10.33 | 1.42× |
| weekend-decision-inventory | debug | 8 / 597 | 13 / 1,462 | 17.66 | 87.24 | 4.94× |
| weekend-decision-inventory | release | 8 / 597 | 13 / 1,462 | 31.68 | 115.61 | 3.65× |

Reproduce in a disposable checkout with `WDB_PREVIEW_TIMINGS=1`. Seed
each target and profile with an unedited run. In
`tools/decision-inventory/tests/fixtures/local/tools/` make one edit
at a time, repeating the command before and after moving the baseline.

- For `weekend-db::native_quota`, change `denied-gate` to `denied-test`
  in `quota/fixture.rs`.
- For `weekend-decision-inventory::weekend-decision-inventory`, change
  `any(not(test),windows)` to `any(not(test),unknown)` in
  `decision-inventory/src/main.rs`.

Every selected JSON row matched its full counterpart. The exact fixture,
contract, choice and status counts matched for each selected trial,
including both open inventory controls. Partial runs preserved the
baseline byte for byte. With the quota edit in place, separately changing
the shared `rows` helper, changing `WEEKEND_DB_SOURCE_ID` or truncating
the baseline each forced all 22 rows. The small target remains sensitive
to build cost. An earlier debug run before sharing parsed inputs took
23.11 s selected and 20.37 s full.

The full inventory preview spent 269.49 s debug and 266.83 s release
in cumulative trial time. Child observation took 113.67 / 125.14 s,
cleanup 143.77 / 120.71 s and startup plus protocol 10.67 / 9.50 s.
Propagation alone took 131.67 / 114.93 s. The costliest fixture was
`cli::review_writes_both_scopes_and_relocation_does_not_copy_controls`
at 61.34 / 54.24 s across contracts. Investigate repeated cleanup
inspection there first. Keep independent children and verified cleanup.
See [trial costs](tooling-review.md#reading-trial-costs) for boundaries.

### Fresh qualification checks

Both profiles reran full discovery and independent pinned replay on
macOS arm64 and Docker Linux arm64. All 12 reviewed case arrays matched
the saved pre-change arrays exactly with a new runner digest. Discovery
now goes straight to the pinned witness for four assertion rows that
previously tried other inputs first. No draft rows remained. The queue
still has 252 profile rows in 78 groups. Both platforms checked 7,461
named bindings, replayed 113 tooling pairs and rejected 42,855 altered
records. The inventories matched byte for byte. Formatting, strict
Clippy, MSVC test compilation, Linux operations smoke and all 1,635
macOS workspace tests per profile passed with 21 ignored.

Ten macOS campaign attempts were discarded under load. Eight hit
command deadlines with verified cleanup. Two loop attempts included
process inspection failures. No reported process or group remained
when checked separately. Fresh runs passed with the original deadlines
and cleanup checks. Host contention remains a source of retries.

## Tier A fixture search and replay on 28 December 2026

From `2f953267`, **28 of 154 decisions closed**. This brings #130 to
1,261 of 1,387. The [126 remaining](qualification.md) span 78 fixture
groups. Of these, 67 need an input, 35 need a control and 24 still
need to reach the site. None remain in the trial inspection queue.

- [25 assertion decisions](decisions/tooling-observed-tier-a.md) have
  complete natural outcomes in both profiles. They cover 21 match
  expressions, two writer failure gates and two SQLite predicates.
  Scripted controller inputs exercise the verifier, without conferring
  device qualification.
- [Three iteration decisions](decisions/tooling-loops.md) use injected
  controls. Two verify order across coordinator recovery and serialization
  workloads. The third distinguishes the deliberate fault sink panic
  from an omitted write using both diagnostics and the exact block count.
- The [open-only preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
  tried 30 exact baselines and returned 24 identical xtask rows per
  profile before admission. It took 332.36 s debug and 460.50 s release
  on macOS arm64. No full campaign report changed.

Fresh discovery and independent replay with Rust 1.100.0 matched in
debug and release. Per profile, macOS matched 3,895 assertion controls
at 2,342 decisions, 683 loops and 3,881 propagation decisions. Docker
Linux arm64 matched 280 controls at 163 decisions, 16 loops and 376
propagation decisions. Five pinned maintenance or space attempts hit
the 20 s deadline under load with verified cleanup. Separate retries
passed at the same deadline. Both inventories agreed. The other
13,565 review records matched after normalizing ledger line numbers.
The macOS workspace passed 1,635 tests with 21 ignored per profile.
These controls do not establish compiler MC/DC.

## Tier A ordered loops and fixture previews on 28 December 2026

Starting at `34f5cd4c`, **50 of 204 decisions closed** across 20 files
and seven targets. Together with the preceding 122 this closes 172 of
326 in one push to #130. Since #129 the total is 1,233 of 1,387.
[154 remain](qualification.md) in 98 fixture groups.

- [29 assertion decisions](decisions/tooling-observed-tier-a.md) had
  complete natural outcomes in both profiles. These include 22 match
  expressions, three inverted predicates, three gates and one third
  alternative. Fixtures check exact supervisor failures, quota access
  errors, scanner results and storage recovery after a torn append.
- [21 iteration decisions](decisions/tooling-loops.md) still lack some
  natural lengths. In 18 ordered loops the fixture detects omission of
  item one before the ordinary probe can finish. Both bounded and
  unbounded trials must hit the same original assertion at the same
  position. The independent second omission, natural exhaustion and
  prefix checks remain mandatory.

### Development feedback

The [changed fixture preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
uses the diff against `HEAD` to select tests and their bindings across
all three ledgers. On macOS arm64 the warm quota preview selected three
baselines and six open controls in 8.91 s debug and 5.20 s release.
After review, the same edit selected five pinned controls in 10.44 s
and 4.53 s. Each pair agreed and left all 14 full reports unchanged.
Shared helpers can still require the whole target. During development
one such xtask preview took 87 min 4 s alongside other work. A narrow
preview can miss complementary inputs. Only the full runs count below.

### Verification

Repeat the [discovery and pinned checks](tooling-review.md) with Rust
1.100.0 in both profiles on macOS arm64 and Docker Linux arm64.
The inventories matched byte for byte. All 50 new records matched
their drafts. The other 13,543 matched after normalizing ledger lines.

- All 12 campaigns matched discovery. Per profile macOS replayed
  3,842 assertion controls at 2,322 decisions, 680 loops and 3,881
  propagation checks. Linux replayed 270 assertion controls at 158
  decisions, 16 loops and 376 propagation checks. A maintenance
  discovery run hit its 20 s deadline under load. Cleanup was verified
  and the retry passed with the same deadline.
- Each host and profile checked 7,433 named bindings, replayed 116
  tooling pairs and rejected 42,855 altered records. Inventory tests
  passed in each profile (210 macOS, 208 Linux). The macOS all-feature
  workspace passed 1,635 tests per profile with 21 ignored. Formatting,
  strict inventory Clippy, MSVC inventory test compilation and Linux
  operational smoke passed. Native device and compiler MC/DC evidence
  remain separate.

### Next work

Both draft queues were empty. The final queues covered 154 unique
decisions and 308 profile rows. Prioritize 75 new inputs, 51 new
controls and 25 first observations. Inspect the three inconclusive
trials in native fault filling, coordinator recovery validation and
serialization scaling. The remaining decisions comprise 21 propagation
sites, 20 loops, 63 predicates and 50 other branches.

## Tier A match, iteration and return checks on 28 December 2026

Starting at `a0173803`, the two [review queues](tooling-review.md#triage-a-whole-replay-partition)
covered all 326 open decisions in 216 fixture groups. **122 closed across
60 files**, including two Linux quota matches. Since #129 the branch
has closed 1,183 of 1,387. [204 remain](qualification.md) in 127 groups.

| New evidence | Decisions | Complete natural outcomes in both builds |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 92 | 92 |
| [Bounded iteration](decisions/tooling-loops.md) | 14 | 0 |
| [Propagation](decisions/tooling-propagation.md) | 16 | 7 |
| Total | 122 | 99 |

- For 61 matches the runner changes one selected arm's effect after
  pattern binding and guard evaluation. Examples include invalid derive
  shapes, dispatch and cleanup reports. Every arm needs its own natural
  witness and detecting assertion in both builds. Two assertion
  suggestions for `?` sites counted only under the propagation contract.
- The six-step replacement fixture runs a private copy of the publication
  code. It tests both omission and a later barrier failure. The 14 loop
  controls and nine injected return checks still lack some natural
  outcomes. A deferred verdict lets retirement run but does not prove
  that cleanup succeeded. SQLite full-sync results and device transcripts
  are scripted. Native durability remains a separate gate.
- Linux rejected the first queue because the receipt verifier omitted
  the new arm replacement file from its digest. A regression reproduced
  the disagreement and now compares the independently read files with
  the compiled runner. Concurrent compaction retries also hit the
  20-second deadline with verified cleanup. The runner now schedules
  that fixture on its existing serial disk queue. Both platforms reran
  from the corrected inputs with the original deadline.

### Reproduction and results

Use Rust 1.100.0 and the [observation, discovery and pinned replay commands](tooling-review.md)
in debug and release on macOS arm64 and Docker Linux arm64. Run
`cargo r1-review` and compare the inventories, reviewed rows and final
queues. The inventories matched byte for byte. All 122 entries matched
the generated drafts. The other 13,471 records matched after accounting
for line numbers in the extended ledgers.

- Both profiles on each host checked 7,383 named bindings, replayed
  133 tooling pairs and rejected 42,855 altered records. Inventory
  tests passed in each profile (203 macOS, 201 Linux). Formatting,
  strict inventory Clippy, Windows MSVC inventory test compilation
  and Linux operational smoke passed. The all-feature macOS workspace
  passed 1,635 tests per profile with 21 ignored.
- All 12 pinned campaigns matched discovery. Per profile macOS replayed
  3,712 assertion controls at 2,293 decisions, 659 loops and 3,881
  propagation checks. Linux replayed 270 assertion controls at 158
  decisions, 16 loops and 376 propagation checks. Both draft queues
  were empty. The remaining queues contained 204 unique decisions and
  408 profile rows.

### Next work

The planner calls for 79 additional inputs, 71 new controls, 32 first
observations and 22 trial inspections. Start with reconciliation and
soak inputs, then compound workload and Windows receipt trials.
Of 21 remaining propagation sites, 15 need platform-specific paths.
Six require support for absence, ABI or allocator boundaries. Keep
[compiler and release evidence](production-acceptance-audit.md) separate.

On this host an open `xtask` preview took 357 seconds for 196 baselines
and 231 measurements. An [exact input preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
took 34 seconds for 11 baselines and 18 measurements. These are different
workloads. Full macOS debug discovery took 776 seconds for assertions,
1,092 for loops and 3,458 for propagation. Prioritize automatic grouping
of changed tests by target, sharing fresh observations across contracts.
Include all affected pins across files and widen ambiguous helper edits
to the whole target. Preview results must stay outside the ledgers.

## Tier A replay and remaining controls on 27 December 2026

The [review queues](tooling-review.md#triage-a-whole-replay-partition)
examined all 495 decisions open at `cee08638` in 316 fixture groups.
**169 closed across 72 files**. The macOS partition contributed 162
and Linux contributed seven. Across the last three commits that closes
589 of 915. Since #129 the branch has closed 1,061 of 1,387.
[326 remain open](qualification.md) in 216 fixture groups.

| New evidence | Decisions | Complete natural outcomes in both builds |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 68 | 68 |
| [Bounded iteration](decisions/tooling-loops.md) | 58 | 8 |
| [Propagation](decisions/tooling-propagation.md) | 43 | 35 |
| Total | 169 | 111 |

Fifty loops still need bounded inputs to exercise missing lengths.
Eight propagation checks inject errors missing in the natural observations.
Every loop and propagation binding must pass its own contract even when
the site also has a detecting assertion. No double counting. Fresh
macOS observations reached 45 previously unseen decisions in both
profiles and lost none.

### What changed

- [Exact input previews](tooling-review.md#preview-open-decisions-in-a-fixture-group)
  accept a list of test names for a single target. The two observation
  and six discovery files retained their hashes through preview.
  Full replay still requires the original pinned tests. The assertion
  runner now reports all lost controls for a target together.
- Discovery caught two lost StudyProgress upgrade controls when the
  detector could no longer attribute a failure in a shared helper.
  The fixture now shares seed setup and keeps assertions in the named
  tests. Both platforms reran from the corrected tree.
- New inputs cover CLI plans, Git archive discovery, retained history,
  real three-thread Loom models, SQLite and replication controllers.
  The resource driver keeps its feature check. The compound driver
  separately enables fault injection. The scanner's absent condition
  is exercised directly. Existing parser calls supply a condition.
- The JSON visitor can propagate an injected diagnostic through a
  generic error type. Callback checks record the nested return before
  enclosing code handles it. A synthetic typed read error establishes
  propagation only. APFS phase exits do not establish later cleanup.
  Offline device transcripts and scripted Windows identity inputs
  cannot qualify native devices, handles or delivered binaries.

### Remaining work by control family

These are working classifications from the source and trial reports.
They grant no exceptions. The last row groups the 90 predicates and
15 other non-match sites from the qualification snapshot.

| Family | Open | Where to start |
| --- | ---: | --- |
| Match | 129 | 88 lack two independent destinations because arm bodies may use pattern bindings. 28 lack natural inputs, nine have incomplete detection, three have attributed arms and one is outside the eligible fixtures. |
| Iteration | 55 | 22 fail on first-item omission before the intended probe. In 12 the omission survives and the later attempt is inactive. 13 are protected or ineligible, seven lack natural multiple-item exhaustion and one fails the baseline contract. |
| Propagation | 37 | 15 platform paths, 14 callback or borrowing boundaries, five allocator or unsafe operations, one absent receipt, one unstaged source and one `Option` site. |
| Other branches | 105 | 41 guard native output, FFI or concurrency. 20 involve invariants or equivalent behavior, 13 depend on platform or build mode, ten need observer or occurrence selection work and 21 need fixtures. |

First try exact checkout-path diagnostics, independent verification of
the copied trace bytes and the missing resource receipt. For the three
borrowed SQLite statements, preserve the statement lifetime through
the final check. Keep initialization, thread joins and native cleanup
intact. For matches, check the destination's bindings before adding
an operator. An equivalent destination or an unreachable arm is still
an open review item.

### Verification

Rust 1.100.0, macOS arm64 and Docker Linux arm64, debug and release.
Run the observation, [discovery and replay](tooling-review.md) commands
for both partitions, regenerate the snapshot with `cargo r1-review`
and compare both final queues. The source set and all 13,593 decision
IDs stayed fixed. All 169 ledger entries matched their drafts. After
normalizing ledger line numbers, the other 13,424 records matched.

- Both inventories were byte-identical. Each plan checked 7,261 named
  bindings, replayed 168 tooling pairs and rejected 42,855 altered
  records. Formatting, strict inventory Clippy, Windows MSVC inventory
  test compilation and Linux operational smoke passed. The macOS
  all-feature workspace passed 1,635 tests per build with 21 ignored.
- All 12 pinned campaigns matched discovery. Per build macOS replayed
  3,498 assertion controls at 2,203 decisions, 645 loops and 3,865
  propagation checks. Linux replayed 265 assertion controls at 156
  decisions, 16 loops and 376 propagation checks.
- With separate checkout and build directories, two macOS queues
  completed six pinned replays in about 90 minutes. Each started
  with propagation, then ran iteration and assertions for the opposite
  profile. The second started 95 seconds later. The six test durations
  summed to 173 minutes under concurrent load. This measures overlap
  only. No child deadline changed and no pinned run needed a retry.
- Both draft queues were empty. All 326 remaining IDs appeared once
  across the two queues, with 652 profile rows. The planner requests
  133 new controls, 102 missing inputs, 53 trial inspections and
  38 first observations. This remains source-level assurance. Compiler
  MC/DC, native platform evidence and release sign-off have separate
  [acceptance gates](production-acceptance-audit.md).

## Tier A controller and workload replay on 27 December 2026

Starting at `6e504d1c`, the two queues examined all 705 open decisions
in 408 fixture groups. **210 closed across 60 files**. This brings the
branch to 892 closures since #129. [495 remain open](qualification.md)
in 316 groups. All 13,593 decision IDs and the source set stayed fixed.
One existing diagnostic changed. The other 13,382 records matched after
normalizing ledger line numbers.

| New evidence | Decisions | Complete natural outcomes in both builds |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 146 | 146 |
| [Bounded iteration](decisions/tooling-loops.md) | 33 | 1 |
| [Propagation](decisions/tooling-propagation.md) | 31 | 19 |
| Total | 210 | 166 |

The remaining 44 use bounded iteration or injected errors. The macOS
partition supplied 208 new bindings and Linux supplied two. New work
includes the quota and disk-full examples, resource build script,
monthly peer commands, full-width soak refusal, process supervision and
Windows controller transcripts. [Offline storage drills](tooling-review.md#offline-storage-drills)
script native diagnostics. The synchronous workload fixtures check
operation order and values. Native faults, real worker overlap, Windows
execution and delivered artifacts retain their separate qualification gates.

### Faster fixture development

The [single-target preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
observes fresh tests and tries mutations in a disposable checkout.
The local Rust probe preview took 4.77 seconds for five tests and two
controls with a warm cache. The two observation files and six discovery
reports kept their original hashes. Full propagation runs now load the
debug witnesses once per campaign. A changed return or loop binding
reports every mismatch in that target before rejecting it.

Fresh macOS observations reached 88 previously unseen open decisions
in both profiles and lost none. The [review queue](tooling-review.md#triage-a-whole-replay-partition)
now lists the last test and verdict by operand. Of 77 slots in the
remaining assertion trials, 49 lacked a detecting assertion in at least
one profile, two lacked a trial and 26 shared an assertion. Those shared
slots still belong to incomplete decisions.

### Failures caught during verification

- A simulated child read from a real pipe after its script ended. An
  inherited writer could delay EOF beyond the simulated deadline.
  The regression holds a duplicate writer open and distinguishes
  scripted EOF from a real nonblocking read. The real drain still
  requires the last writer to close.
- Linux correctly refused a macOS-only sanitizer runtime. Its test
  now requires rejection before workspace execution. The macOS test
  still changes an inert fixture input and checks the final digest.
- Shared helpers lost the assertion diagnostic on failure. Exact
  result comparisons restored detection. Reordering two new negative
  cases also restored the original Windows path omission and hosted
  staging controls. The runner still rejects a different invocation.
- The private Windows volume fixture now runs the controller's create
  status check. It requires `create private fixed VHD` in place of the
  adapter's `image denied`. The changed [diagnostic pin](decisions/tooling-propagation.md)
  was checked against the baseline, propagated error, swallowed error
  and substituted error. It adds no closure.

### Verification

Rust 1.100.0 on macOS and Docker Linux arm64 passed debug and release.
The inventories matched byte for byte. Each plan checked 7,092 named
bindings, replayed 227 tooling pairs and rejected 42,855 altered records
across 8,571 Tier A models. Each macOS all-feature workspace run passed
1,635 tests with 21 ignored. Formatting, strict inventory Clippy, Windows
MSVC inventory test compilation and Linux operational smoke passed.

All 12 pinned campaigns matched discovery. Per profile macOS replayed
3,370 assertion controls at 2,136 decisions, 588 loops and 3,827
propagation checks. Linux replayed 264 assertion controls at 155
decisions, 15 loops and 371 propagation checks. All 210 rows matched
their drafts. Both final draft queues were empty. Each remaining ID
appeared once in the two partitions, with 990 profile rows in total.

| Next action | Decisions | Start with |
| --- | ---: | --- |
| Add controls | 145 | Foreign operations, safe probe boundaries and candidate validation |
| Add missing inputs | 143 | Inventory reconciliation, soak and compound faults |
| Inspect unsuccessful trials | 124 | Incident handoff and mutation receipts |
| Reach unobserved sites | 83 | Command dispatch, atomic models and process execution |

Before adding inputs, review coupled predicates and unreachable lengths.
The new duplicate-ledger test confirms that ambiguous rows yield no
match. The loop at `review.rs:705` still receives at most one item.
The scope key at `review.rs:594` already constrains target, file and
owner. Keep these open until the source or the documented proof changes.

## Tier A fixture and replay checks on 27 December 2026

Starting at `143ec26e`, the macOS and Linux queues examined all **915**
open decisions in 516 fixture groups. **210 closed** across 72 files,
bringing the branch to 682 closures since #129. [705 remain open](qualification.md)
in 408 groups. The source set and all 13,593 decision IDs stayed fixed.
The other 13,383 records matched after normalizing ledger line numbers.

| New evidence | Decisions | Complete natural outcomes in both builds |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 126 | 126 |
| [Bounded iteration](decisions/tooling-loops.md) | 23 | 3 |
| [Propagation](decisions/tooling-propagation.md) | 61 | 20 |
| Total | 210 | 149 |

The other 61 rely on bounded iteration or injected errors. Linux supplied
two quota checks. The macOS queue supplied 208. Across both queues the
largest contributions were 119 xtask decisions, 34 from the fuzz model
tests and 27 from the resource workloads. The seven atomic model checks
exercise single-threaded fixtures. Multithreaded scheduling, native Windows
execution and delivered C consumers have separate evidence requirements.

### What changed

Fresh macOS observations reached 59 previously unseen open decisions
in both profiles and lost none. For a match, discovery now tries both
directions and requires the same operator, arm and detecting test in
debug and release. An overflow panic in one build cannot stand in for
an assertion in the other. For errors with only one diagnostic, 31
bindings use the new [exit control](tooling-review.md). The original
`?` must return the expected error before the control substitutes a
different result at the enclosing return boundary.

The loop planner and comparator now share the same admission rule for
the two socket setup loops. The offline Windows fixture checks the final
stop flag after the worker joins. The server could otherwise report
success before an erroneous late stop. In each profile 30 clean runs
passed and the same 30 fifth-occurrence controls failed by assertion.
The Unix drain fixture keeps a duplicate writer open until it has checked
the partial read, then requires EOF after closing the last writer. It
runs in isolation to avoid unrelated concurrent forks inheriting a writer.

### Verification

On Rust 1.100.0, macOS and Docker Linux arm64 passed debug and release
observations, inventory tests, plans and audits. The inventories matched
byte for byte. Each plan checked 6,882 named bindings, replayed 385 pairs
for the remaining open contracts and rejected 42,855 altered records
across 8,571 Tier A models. The macOS all-feature workspace passed 1,635
tests per profile with 21 ignored. Formatting, strict inventory Clippy,
MSVC inventory test compilation and Linux operational smoke passed.

All 12 pinned campaigns matched discovery. Per profile, macOS replayed
3,154 assertion controls at 1,992 decisions, 555 loops and 3,796 propagation
checks. Linux replayed 262 assertion controls at 153 decisions, 15 loops
and 371 propagation checks. All 210 new rows matched their drafts.
Both final draft queues were empty. A 20-second baseline timeout and a
separate child termination by signal 9 invalidated two macOS attempts.
Cleanup was verified in both cases. The complete rerun passed with the
same deadlines. The cause of the signal remains unknown.

### Remaining work

The [review queue](tooling-review.md) accounts for each open decision
once and records 1,410 profile rows. An omission or rejection alone
cannot qualify a loop or a propagation site. For example, the loop in
`helper_controls::regular` and the `?` in `quota_host::run` remain open.

| Next action | Decisions | Start with |
| --- | ---: | --- |
| Inspect unsuccessful trials | 203 | Local artifact traces, incident handoff and receipt replay |
| Add missing inputs | 202 | Soak driver, inventory reconciliation and compound faults |
| Reach unobserved sites | 147 | xtask dispatch, probe byte reads and native compound workloads |
| Add controls | 127 | Foreign operations, process group memory and compatibility capture |
| Review target eligibility | 26 | Quota fixture and native faults |

Two [reconciliation cases](../tools/decision-inventory/src/review.rs)
need feasibility review. At line 594 the scope lookup already matches
the target, file and owner for well-formed keys. At line 705 the iterator
receives zero or one row because the helper discards ambiguous results.
Keep these decisions open pending a reviewed proof or a fixture that
demonstrates the missing outcome.

## Tier A model, workload and controller checks on 26 December 2026

Starting at `4c1973e4`, the macOS and Linux queues examined all **1,186**
open decisions. **271 closed** across 64 source files. That brings #130
to 472 closures. [915 remain open](qualification.md) in 516 fixture groups.
All 13,593 decision IDs stayed fixed. The other 13,322 records matched
after normalizing ledger line numbers.

| New evidence | Decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 176 | 176 |
| [Bounded iteration](decisions/tooling-loops.md) | 70 | 5 |
| [Propagation](decisions/tooling-propagation.md) | 25 | 5 |
| Total | 271 | 186 |

The other 85 rely on bounded iteration or injected errors. Linux supplied
one quota decision. The macOS queue supplied 270. The largest contributions
were 101 model decisions, 99 from xtask and 23 from the standalone Rust
packaging probe. The probe exercises Rust behavior only. Delivered C
libraries and native Windows controllers still require separate checks.

### Fixture development and verification

Discovery now includes ordinary `while` predicates in the comparison
step, recovering 11 decisions. Trying the preceding arm of a match with
at least three arms helped close 14 decisions. Each arm still needs a
named test that selects it naturally and detects the wrong result in
both profiles. The [review guide](tooling-review.md) describes the
operators, isolated image fixtures and callback boundaries.

Two cached map previews returned identical sets of 15 rows in 3.66 s
and 3.29 s, excluding observation. Full debug assertion discovery took
1,295.52 s. Fresh macOS observations reached 77 previously unseen open
decisions in both profiles and lost none. A new successful ABI call
initially masked two existing mismatch checks. Running the mismatch
first restored both controls without replacing either witness.

Rust 1.100.0 on macOS and Docker Linux arm64 passed debug and release
observations, inventory tests, plans and audits. The inventories matched
byte for byte. Each plan checked 6,672 named bindings, replayed 489 tooling
pairs and rejected 42,855 altered records across 8,571 Tier A models.
The macOS workspace passed 1,635 tests per profile with 21 ignored.
Formatting, strict inventory Clippy, MSVC inventory test compilation and
Linux operational smoke passed.

All 12 pinned campaigns matched discovery. Per profile, macOS replayed
2,917 assertion controls at 1,867 decisions, 532 loops and 3,736 propagation
checks. Linux replayed 258 assertion controls at 152 decisions, 15 loops
and 370 propagation checks. All 271 new entries matched their original
drafts. Neither queue has an eligible unpinned draft.

### Remaining work

The 1,830 profile rows cover each remaining decision in both builds.
Each decision appears once below.

| Next action | Decisions | Start with |
| --- | ---: | --- |
| Inspect unsuccessful trials | 291 | Native resource failures, commit crash and compound faults |
| Add missing inputs | 240 | Soak driver, inventory reconciliation and ABI smoke |
| Reach unobserved sites | 189 | Maintenance qualification, xtask dispatch and probe byte reads |
| Add controls | 152 | Foreign operations, supervisor retirement and process group memory |
| Review target eligibility | 43 | Quota fixture, native faults and atomic model |

## Tier A workload and controller checks on 26 December 2026

From merged #129 (`e4c07ef4`), the macOS and Linux queues examined
all **1,387** open decisions. **201 closed** across 36 source files.
[1,186 remain open](qualification.md) in 607 fixture groups. The source
set and all 13,593 decision IDs stayed fixed. The other 13,392 records
matched after normalizing ledger line numbers.

| New evidence | Decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 104 | 104 |
| [Bounded iteration](decisions/tooling-loops.md) | 80 | 1 |
| [Propagation](decisions/tooling-propagation.md) | 17 | 6 |
| Total | 201 | 111 |

The other 90 depend on bounded iteration or injected errors. Linux
contributed two quota checks. The 199 macOS decisions include Windows
controller transcripts, packaging, scheduling, retained history, cache
forks, SQLite comparison and a two-day calendar workload. The calendar
uses a private connected pair and an unwind at the receipt boundary.
Native Windows behavior, TCP connection setup and process interruption
remain separate checks. The soak runs concurrent readers and writers.
Replay leaves their synchronization region untouched.

### Fixture development and verification

The [comparison counter](tooling-review.md#detect-missing-comparisons)
checks how many model comparisons completed, so a skipped loop cannot
silently skip all its assertions. Two register previews returned the same
six rows in 5.89 s and 5.44 s with cached builds. The calendar and Windows
drain propagation previews took 6.84 s and 12.81 s. These times exclude
observations. Full debug assertion discovery took 1,536.80 s.

The history fixture exposed an initialization race for the shared image.
The namespace test now exercises construction in a fresh process. The
Windows transcript clock keeps the original expression width, and the
incident drill checks the returned error with a standard assertion inside
its shared helper. Fresh macOS observations reached 68 previously unseen
open decisions in both profiles and lost none.

Rust 1.100.0 on macOS and Docker Linux arm64 passed debug and release
observations, inventory tests, plans and audits. The inventories matched
byte for byte. Each plan checked 6,401 named bindings, replayed 646
tooling pairs and rejected 42,855 altered records across 8,571 Tier A
models. The macOS workspace passed 1,635 tests per profile with 21 ignored.
Formatting, strict inventory Clippy, MSVC inventory test compilation and
Linux operational smoke passed.

All 12 pinned campaigns matched discovery. Per profile, macOS replayed
2,617 assertion controls at 1,692 decisions, 462 loops and 3,711 propagation
checks. Linux replayed 247 assertion controls at 151 decisions, 15 loops
and 370 propagation checks. All 201 rows matched the original drafts.
Neither queue has an eligible unpinned draft.

### Remaining work

The queues account for 2,372 profile rows. Each decision appears once
in the following breakdown.

| Next action | Decisions | Start with |
| --- | ---: | --- |
| Inspect unsuccessful trials | 411 | Coordinator protocol, commit crash and snapshot install schedules |
| Add missing inputs | 330 | Foreign operations, peer transport and soak driver |
| Reach unobserved sites | 220 | Maintenance qualification and compound resource faults |
| Add controls | 136 | Supervisor retirement, process group memory and quota cleanup |
| Review target eligibility | 89 | Rust probe map operations and native quota fixture |

## Tier A witness selection and fixture expansion on 23 December 2026

From `5fedd4d0`, both review queues examined all **1,626** open decisions.
**239 closed** across 44 source files. [1,387 remain open](qualification.md)
in 651 fixture groups. The two batches on #129 closed 531 of the original
1,918 gaps. The source set and all 13,593 decision IDs stayed fixed.
The other 13,354 records matched after normalizing ledger line numbers.

| New evidence | Decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 165 | 165 |
| [Bounded iteration](decisions/tooling-loops.md) | 53 | 11 |
| [Propagation](decisions/tooling-propagation.md) | 21 | 3 |
| Total | 239 | 179 |

The remaining 60 closures depend on bounded inputs or injected errors.
Linux contributed 13 decisions on quota and writeback. The 226 macOS
decisions include supervision, archive and Windows controller transcripts,
recovery, derive output, typed indexes and CRDT migration. These are
fixture results. Native Windows behavior, physical power loss and
compiler-wide MC/DC remain outside this evidence.

### Faster checks during development

Discovery ranks tests that actually evaluated the selected operand before
tests that short-circuited. It keeps the previous leads as fallbacks.
Controls now cover evaluations five through seven, eligible `while`
conditions and matches whose bindings are independent of every arm body.
The fifth evaluation caught skipping the fifth tool in the quota inventory.

The [pinned preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
checked 28 ancestry controls in 11.92 s on macOS arm64. Two open ancestry
previews produced identical rows in 12.10 s and 11.15 s with cached builds.
The migration and consumer previews took 3.18 s and 3.44 s. The full
debug assertion discovery took 1,627.70 s. Previews exclude observation
time and do not write qualification results.

### Verification

Two Linux mutations removed the retry image. Reading its digest first
returned an I/O error before the pinned assertion could detect the loss.
The fixture now checks existence before reading. Both controls passed
after fresh observations on both platforms. A macOS study trial hit the
20-second deadline. Cleanup was verified and a full campaign retry
passed with the same deadline.

Rust 1.100.0 on macOS and Docker Linux arm64 passed debug and release
observations, inventory tests, plan checks and audits. The inventories
matched byte for byte. Each plan checked 6,200 named bindings, replayed
783 draft pairs and rejected 42,855 altered records across 8,571 Tier A
models. The macOS workspace passed 1,635 tests per profile with 21 ignored.
Formatting, strict inventory Clippy, MSVC inventory test compilation and
Linux operational smoke passed.

All 12 pinned campaigns matched discovery. Per profile, macOS replayed
2,461 assertion controls at 1,589 decisions, 383 loops and 3,694 propagation
checks. Linux replayed 246 assertion controls at 150 decisions, 14 loops
and 370 propagation checks. All 239 rows matched their original drafts.
Neither queue has an eligible unpinned draft.

### Next work

The queues account for 2,774 profile rows. Start with the schedule and
register fixtures. Check the observed outcomes and surviving changes
before expanding inputs. Keep native process and pointer guards intact.

| Next action | Decisions | Largest group |
| --- | ---: | --- |
| Inspect incomplete trials | 477 | `registers.rs` register_causality (10) |
| Add missing inputs | 397 | `schedule.rs` txn_schedule (10) |
| Reach an unobserved site | 263 | Native soak main (18) |
| Add a control | 136 | `windows_process.rs` drain (7) |
| Review target ownership | 114 | Monthly workload main (19) |

## Tier A group previews and callback checks on 22 December 2026

From merged main `e576e45a`, the two queues examined **1,918** gaps.
**292 closed** across 35 files, leaving [1,626 open](qualification.md).
All 13,593 source decisions kept their IDs and source set. Reconciliation
matched the other 13,301 records after accounting for ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both builds |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 205 | 205 |
| [Propagation](decisions/tooling-propagation.md) | 76 | 19 |
| [Bounded iteration](decisions/tooling-loops.md) | 11 | 2 |
| Total | 292 | 226 |

The other 66 rows rely on injection or bounded inputs. The 70 Linux
rows cover quota and writeback. The 222 macOS rows include process
supervision, snapshot upgrades, incident recovery, build selection,
Windows controller transcripts and receipt validation. The coordinator
checks exercise code included by the test harness. These fixtures do
not qualify native Windows operations, physical device faults, live
deployments or compiler MC/DC.

### Iteration time and failure controls

- The [group preview](tooling-review.md#preview-open-decisions-in-a-fixture-group)
  ran the 11 open snapshot upgrade `execute` propagation cases in **51.68 s**
  from an empty preview build and **20.31 s** warm on macOS arm64.
  Both printed identical trial rows. The full debug propagation discovery
  took 3,862.70 s across all eligible groups. Times exclude the initial
  observations. A preview cannot write qualification results.
- Flat `&&` chains report the reached patterns and skipped suffix.
  Callback probes preserve the returned error until the supervising
  call finishes. An unrelated later failure cannot supply the verdict.
- Parallel resource proof hashing exceeded the 20-second child deadline
  under load. The runner now queues it with other disk-heavy tests and
  caps macOS at four workers. Interrupted attempts confirmed cleanup.
  The final series passed with the same deadline.
- Listing every Windows registry before the existing selection checks
  consumed two first-call mutations. A missing path before the archived
  soak run changed a pinned successful return. Each new case now runs
  separately. The original pins passed unchanged on the final source.

### Verification and next groups

Rust 1.100.0 on macOS and Docker Linux arm64 passed debug and release
observations, inventory tests, plan checks and audits. The inventories
matched byte for byte. Each plan checked 5,961 named bindings, replayed
973 pairs and rejected 42,855 altered records across 8,571 Tier A models.
The macOS workspace passed 1,635 tests per profile with 21 ignored.
Formatting, strict inventory Clippy, Windows MSVC inventory test compilation
and Linux operational smoke tests passed.

All 12 pinned campaigns matched discovery. Per profile, macOS replayed
2,224 assertion controls at 1,436 decisions, 331 loops and 3,673 propagation
checks. Linux replayed 230 assertion controls at 138 decisions, 13 loops
and 370 propagation checks. All 292 ledger rows matched their original
drafts. Neither queue contained an eligible draft after reconciliation.

The 717 remaining groups contain 3,252 profile rows. Start with the
Windows registry and trace fixtures. Check which change survived each
named test before adding another input. Keep the probe's raw pointer
guards intact when reviewing target eligibility.

| Next action | Decisions | Largest group |
| --- | ---: | --- |
| Inspect incomplete trials | 558 | `mutations_windows.rs` run (14) |
| Add missing inputs | 473 | `mutations.rs` campaign (14) |
| Reach an unobserved site | 320 | Native soak main (18) |
| Add a control | 161 | `assurance.rs` ready_process and `supervise.rs` retire (7 each) |
| Review target ownership | 114 | Monthly workload main (19) |

## Grouped Tier A fixtures on 22 December 2026

Starting at `f1848664`, the macOS and Linux partitions examined all
**2,395** open decisions. This batch closed **477** across 43 source
files. [Qualification](qualification.md) lists **1,918 still open**.
The source set and all 13,593 decision IDs stayed fixed. Reconciliation
matched the other 13,116 records after accounting for ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 196 | 196 |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 201 | 18 |
| [Bounded iteration and omissions](decisions/tooling-loops.md) | 80 | 10 |
| Total | 477 | 224 |

The other 253 decisions rely on injected errors or bounded iteration.
Natural outcomes remain incomplete for those rows. The new rows cover
375 xtask decisions, 43 in the inventory, 32 across the SQLite comparison
binaries, 14 resource checks and 13 consumer or replica fixtures.
Admitting four additional targets in isolation transferred zero historical
records. The [fixture descriptions](tooling-review.md) distinguish real
local operations from scripted controller inputs. These results do not
qualify native device faults, remote services or compiler MC/DC.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests per profile
  with 21 ignored. Formatting, strict inventory Clippy and the Windows
  MSVC inventory test compile check passed.
- macOS and Docker Linux arm64 passed debug and release observations,
  inventory tests, plans and audits. Their inventories matched byte for
  byte. Each plan checked 5,669 named Tier A bindings, replayed 1,213
  draft pairs and rejected 42,855 altered records across 8,571 models.
  Linux also passed operational smoke tests.
- All 12 pinned campaigns matched discovery. Per profile macOS verified
  1,981 assertion controls at 1,284 decisions, 321 loops in 2,313 trials
  and 3,613 propagation bindings in 14,452 trials. Linux verified 165
  assertion controls at 85 decisions, 12 loops and 354 propagation
  bindings. Each of the 477 ledger rows matched its original draft.
- Extracting shared helpers initially hid the assertion diagnostics for
  three existing SQLite and study upgrade controls. The helpers now
  compare the actual error with the expected absence of an error. A
  separate reserve test checks all 8 MiB at fill and unlink after fill.
- Concurrent maintenance, snapshot and resource trials hit the 20-second
  child deadline under load. The runner now queues those fixtures before
  launch. In the final series, release propagation discovery timed out in
  the offline probe and debug loop replay timed out in maintenance.
  Cleanup was verified. Both complete reruns passed with the original
  deadline. No partial run supplied evidence.

### Remaining work toward zero

The two final queues have no eligible drafts. Their 788 fixture groups
contain each remaining decision once, with 3,836 profile rows. Of 18
additional assertion suggestions for loops or propagation, 12 already
have dedicated evidence and six remain open. An assertion alone cannot
establish their iteration or return behavior.

| Next action | Decisions | Largest group |
| --- | ---: | --- |
| Inspect incomplete trials | 641 | `quota_host.rs` maintenance (19) |
| Add missing inputs | 612 | `mutations.rs` campaign (14) |
| Reach unobserved sites | 394 | Native soak main (18) |
| Review target ownership | 114 | Monthly workload main (19) |
| Add controls | 157 | `assurance.rs` ready_process (7) |

Start with `quota_writeback.rs` in `fail`. The same owner has 14
incomplete trials and 12 missing inputs. Review the five nested
conditions at [review.rs:594](../tools/decision-inventory/src/review.rs#L594)
separately. The scope lookup already selects by target, file and owner,
so a well-formed selector cannot vary those three equalities independently
inside the filter. All five decisions remain open.

## Tier A replay across 51 source files on 21 December 2026

Starting at `24f9b9bb`, the two replay partitions examined **2,954**
open decisions. This batch closed **559**. [Qualification](qualification.md)
lists **2,395 still open**. The source set and all 13,593 decision IDs
stayed fixed. Reconciliation matched the other 13,034 records after
accounting for ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 176 | 176 |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 353 | 83 |
| [Bounded iteration and omitted second item](decisions/tooling-loops.md) | 30 | 1 |
| Total | 559 | 260 |

The other 299 have injected error or bounded loop evidence. Natural
outcomes remain incomplete for those rows. These are reviewed source
decisions. Compiler MC/DC remains a separate qualification.

The new bindings cover 383 xtask decisions, 68 in the fuzz target
including coordinator code, 57 in the live replication example, 16 in
the private Rust consumer, 15 in compound resource checks, 12 in
recovery scale, five in the inventory, two in serialization scale and
one in native soak. Admitting four targets in isolation transferred zero
historical records. [Offline controller inputs](tooling-review.md#offline-controller-inputs)
exercise Windows, APFS, workload and artifact decisions. Real platform
faults and TLS still need their own qualification.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests per profile
  with 21 ignored. Formatting, strict inventory Clippy and the Windows
  MSVC inventory test compile check passed.
- macOS and Docker Linux arm64 passed debug and release observations,
  inventory tests, audits and plans. The final inventories matched byte
  for byte. Each plan checked 5,192 named bindings, 1,466 draft input
  pairs for open sites and 8,571 Tier A models. All 42,855 altered
  records were rejected. Linux also passed the operational smoke tests.
- All 12 pinned campaigns matched discovery. Per profile macOS verified
  1,705 assertion controls at 1,102 decisions, 243 loops in 1,753 trials
  and 3,475 propagation bindings in 13,900 trials. Linux verified 148
  assertion controls at 71 decisions, 10 loops and 291 propagation bindings.
- The first release loop discovery stopped when the unchanged
  `snapshot::snapshot_cases_replay` baseline took 20.09 seconds. Cleanup
  was verified. The full retry and pinned replays passed with the same
  20-second deadline.

### Remaining work toward zero

The [review tool](tooling-review.md#triage-a-whole-replay-partition)
reproduced all 559 accepted ledger rows exactly from the pre-review
queue. After reconciliation it produced no eligible drafts. The 828
default and 41 Linux quota groups account for every open ID once,
with 4,790 corresponding profile rows.

| Next action | Decisions |
| --- | ---: |
| Add missing inputs | 795 |
| Inspect incomplete trials | 707 |
| Reach unobserved sites | 616 |
| Review target ownership | 149 |
| Add controls | 128 |

Start with input groups in `quota_host.rs` (`maintenance`, 21 decisions)
and `review.rs` (`reconcile`, 19). Confirm each proposed binding against
its own observations and pinned replay.

## Supervision, Linux quotas and Windows controllers on 20 December 2026

Starting at `69c4d891`, this batch closed **383 of 3,337** open Tier A
decisions. [Qualification](qualification.md) now lists **2,954 open**.
All 13,593 decision IDs and the source set stayed fixed. Reconciliation
matched the other 13,210 records after accounting for ledger line numbers.

| Controller | Newly verified | Still open |
| --- | ---: | ---: |
| Unix process supervision | 114 | 92 |
| Linux quota guest and host | 92 | 122 |
| Windows consumer traces and fault campaigns | 125 | 43 |
| Windows mutation runner | 52 | 36 |

The [offline inputs](tooling-review.md#offline-controller-inputs) exercise
the controllers in disposable copies. They cannot qualify real signal
delivery, kernel enforcement, DLL loading or durability. A failed loop
replay caught an ambiguous import in the Windows fixture. Explicit
imports restored the pinned assertion diagnostic. Propagation probes
now track the return of supported default trait methods. Regression
tests cover both issues and the boundaries of the scripted inputs.

| Evidence | New decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 92 | 92 |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 284 | 41 |
| [Bounded iteration and omitted second item](decisions/tooling-loops.md) | 7 | 1 |
| Total | 383 | 134 |

The other 249 rows still need natural outcomes. These are reviewed
source decisions. Compiler MC/DC remains a separate qualification.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests per profile
  with 21 ignored. Formatting, strict inventory Clippy and the Windows
  MSVC inventory test compile check passed.
- macOS and Docker Linux arm64 passed debug and release observations,
  inventory and plan tests. Both inventories matched byte for byte.
  Both profiles verified 4,633 named bindings, 1,674 tooling pairs and
  8,571 Tier A models. Linux also passed the operational smoke tests.
- All 12 pinned campaigns matched discovery. Per profile macOS verified
  1,466 assertion controls at 932 decisions, 213 loops in 1,543 trials
  and 3,122 propagation bindings in 12,488 trials. Linux verified 138
  assertion controls at 65 decisions, 10 loops and 291 propagation
  bindings. The unprivileged quota tests also checked rejection at
  the host credential gate.

### Remaining work toward zero

The [review queues](tooling-review.md#triage-a-whole-replay-partition)
cover each open ID exactly once and have 5,908 matching profile rows.
Reach 1,134 sites, add inputs for 753, inspect 712 incomplete trials,
review target ownership for 233 and add controls for 122. No proposed
binding remains unreviewed in either queue.

## Offline controllers and the standalone resource benchmark on 20 December 2026

At `2f55f351` the queue had 3,613 open Tier A decisions. The
[qualification summary](qualification.md) now has **3,337 open**.
The new fixtures reached 153 previously unseen sites in both macOS
profiles. No previously reached open site disappeared in either profile.
The source set and all 13,593 IDs stayed fixed. Reconciliation matched
the other 13,317 records after adjusting ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 122 | 122 |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 127 | 7 |
| [Bounded iteration and omitted second item](decisions/tooling-loops.md) | 27 | 7 |
| Total | 276 | 136 |

These include 191 decisions in xtask and 79 in the inventory tool.
The [offline fixtures](tooling-review.md#offline-controller-inputs) cover
host and worker fault reports, package relocation, the minimum compiler
controller and replica progress. They exercise validators with supplied
command results. They cannot establish real platform or follower behavior.
The 140 incomplete natural rows still need their missing inputs for
natural coverage. All counts describe source review, not compiler MC/DC.

The other six decisions belong to the standalone
`weekend-resource-envelope::weekend-resource-envelope` binary. Its only
inventoried file, `tools/resource-envelope/src/main.rs`, belongs to that
target alone. Adding it to the historical target list before attaching
any rows left every decision record unchanged. Both profiles then
reproduced two checks for nested retained roots and four loop omissions
using the standalone binary's own tests. The remaining 24 sites on that
target stay open.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests per build
  with 21 ignored. Formatting, strict inventory Clippy and the Windows
  MSVC cross-compile of inventory tests passed.
- macOS and Docker Linux arm64 passed fresh observations, inventory
  and plan tests in debug and release. Both inventories matched byte
  for byte. Both verified 4,250 named decisions, 1,777 tooling pairs
  and 8,571 Tier A models. Linux passed the operational smoke tests.
- All 12 pinned campaigns matched discovery. Per profile macOS verified
  1,355 assertion controls at 847 decisions, 207 loops in 1,499 trials
  and 2,922 propagation bindings in 11,688 trials. Linux verified 131
  assertion controls at 58 decisions, nine loops and 207 propagation
  bindings. Both profiles repeated the affected macOS campaigns after
  admitting the standalone target.

### Remaining work toward zero

The two [review queues](tooling-review.md#triage-a-whole-replay-partition)
contain every open ID once and the gap reports have exactly 6,674
profile rows. Prioritize platform controllers and the supervisor.
Keep process ownership and cleanup assertions independent of the
component under test.

| Next action | Sites |
| --- | ---: |
| Reach a site in a fixture | 1,476 |
| Supply a missing natural input | 798 |
| Inspect failed or inconsistent trials | 665 |
| Review target admission | 233 |
| Add an eligible control | 165 |

## Tier A replay after stack #127 on 18 December 2026

Starting from merged main `9bb27220`, the [review queue](tooling-review.md#triage-a-whole-replay-partition)
covered all 3,804 open decisions. **191 new bindings across 66 files
leave [3,613 open](qualification.md)**. The source set and all 13,593
decision IDs stayed fixed. Reconciliation matched the other 13,402
records after accounting for ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both profiles |
| --- | ---: | ---: |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 125 | 125 |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 34 | 8 |
| [Bounded iteration and omitted second item](decisions/tooling-loops.md) | 32 | 3 |
| Total | 191 | 136 |

The new assertions use 160 controls. Of these, 24 flip the second
evaluation and ten suppress the second successful pattern binding.
Fourteen loops needed a later invocation to catch a lost second item.
For example, the benchmark workload survived separate omissions on
calls 0, 1 and 2 before its assertion failed on call 5. Each attempt
ran in a fresh process. The other 18 loops detected the first omission.
The [replay protocol](tooling-review.md#bounded-loop-replay) keeps the
survivors and their call indices in the evidence.

The 55 bindings with incomplete natural outcomes cover injected errors
or bounded iterator inputs. Those missing natural cases remain visible
in the observation reports. These are tooling tests. Compiler MC/DC,
native storage faults and release qualification remain separate.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests per profile
  with 21 ignored, formatting, inventory Clippy and a Windows MSVC
  cross-compile of the inventory tests. The portable receipt parser now
  builds without the Unix subprocess runner.
- macOS and Docker Linux arm64 passed the inventory and plan suites in
  debug and release. Both checked 3,974 named decisions, 1,999 tooling
  pairs and 8,571 Tier A models. The inventories matched byte for byte.
  macOS reused the matching source observations from #126. Linux ran
  fresh observations and operational smoke tests.
- All 12 pinned runs matched discovery. Per profile macOS verified 1,120
  assertion controls at 725 decisions, 180 loops in 1,305 trials and
  2,795 propagation bindings in 11,180 trials. Linux verified 131
  assertion controls at 58 decisions, nine loops and 207 propagation
  bindings. Linux contributed four of the 191 additions.
- Discarded macOS runs hit the 20-second deadline during maintenance
  and offline compiler fixtures. Isolated propagation trials on the
  same binaries passed in 4.90, 4.72 and 6.18 seconds. Complete runs
  passed separately with the original timeout and 1 MiB output limit.
  Schedule the heavy campaigns separately on a quiet host.

### Next work

The two queues partition all 3,613 remaining IDs. The gap reports
contain 6,662 macOS and 564 Linux rows, exactly one per ID and profile.
Start with missing inputs and previously unreached paths. Replaying
the same fixtures cannot reach them.

| Next step | Sites |
| --- | ---: |
| Reach a site in a fixture | 1,610 |
| Supply a missing natural input | 927 |
| Inspect failed or inconsistent trials | 653 |
| Review target admission | 263 |
| Add an eligible control | 160 |

## Tier A replay across the 4,126 open sites on 18 December 2026

Starting at #125 (`7168d870`), the two partitions covered every open
ID exactly once in the [review queue](tooling-review.md#triage-a-whole-replay-partition).
The [qualification summary](qualification.md) now records **3,804 open**
after 322 new bindings across 16 files. All 13,593 IDs and the source set
stayed fixed. Reconciliation matched the other 13,271 records after
adjusting ledger line numbers.

| Evidence | New decisions | Complete natural outcomes in both macOS builds |
| --- | ---: | ---: |
| [Propagation at the owner return](decisions/tooling-propagation.md) | 261 | 37 |
| [Bounded iteration and omitted second item](decisions/tooling-loops.md) | 4 | 0 |
| [Assertion controls](decisions/tooling-observed-tier-a.md) | 57 | 57 |
| Total | 322 | 94 |

Both macOS profiles reached 190 previously unseen sites and retained
every earlier observation at the site level. Of the new bindings, 142
used newly reached sites. The rest reused existing reach with new
controls or witnesses. There are 255 additions in xtask, 43 in the
typed and CRDT examples, 23 in the compound resource binary and one in
the fuzz library. The Linux quota partition reproduced its reviewed
bindings and added none.

The maintenance fixtures use private files of the expected lengths and
check SHA-256 digests. The test copy redirects pressure readings, mounts,
remounts and command replies to scripts or in-memory transcripts while
preserving source spans. A supervised child still supplies the namespace
readiness gate. The resource fixtures feed typed storage errors to the
controller and use small real databases for retries. No physical storage
fault or live volume is qualified by these results. These controls do
not measure compiler MC/DC.

### Verification

- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests with 21
  ignored per profile, formatting, inventory Clippy and the Windows MSVC
  compile check. The full assertion runs each hit a 20-second baseline
  timeout during concurrent work. The same binaries passed isolated
  reruns in 11.87 seconds for resource evidence and 16.88 seconds for
  partial-copy maintenance. Both full campaigns then passed separately
  with the original deadline and output limit. Avoid overlapping these
  disk-heavy runs with compilation.
- macOS arm64 and Docker Linux arm64 passed the inventory and plan suites
  in debug and release. Both checked 3,783 named bindings, 2,141 tooling
  pairs and all 8,571 Tier A models. Inventory and reconciliation files
  matched byte for byte. Linux passed the operational smoke tests.
- All 12 pinned runs matched discovery. In each profile macOS verified
  962 assertion controls at 602 decisions, 148 loops in 1,056 trials
  and 2,763 propagation bindings in 11,052 trials. Linux verified 129
  assertion controls at 56 decisions, nine loops and 205 propagation
  bindings. The two final gap reports contained 7,036 and 572 rows
  respectively, covering all 3,804 remaining IDs in both profiles
  without a duplicate or missing pair.

### Next fixtures and controls

The queue classifies each open site once. Target admission takes priority
over missing observations. A failed trial retains its exact profile and
outcome for inspection.

| Next step | Sites | Where to start |
| --- | ---: | --- |
| Reach the site in a fixture | 1,610 | Linux quota host, Windows trace and platform fault controllers |
| Supply a missing natural input | 940 | Supervisor reports, replica progress and inventory discovery |
| Inspect failed or inconsistent trials | 823 | 290 loops and 71 propagation sites, including failures observed outside the selected assertion |
| Review target admission | 263 | 16 targets outside the historical list, including the standalone resource binary |
| Add an eligible control | 168 | Process lifecycle boundaries and unsupported match arms |

The standalone resource binary still has four successful loop proposals
and one predicate proposal outside the admitted targets. An assertion
that detects omission of the first item alone cannot close a loop.
The remaining contracts include 1,310 propagation sites, 559 loops,
1,430 predicates and 505 other decisions.

## Linux quota controllers on 17 December 2026

Starting at the merge of #124 (`48311cd7`), the [Tier A queue](qualification.md)
fell from 4,396 to **4,126**. The [Linux replay](tooling-review.md#linux-quota-replay)
uses the same source set and decision IDs as the default replay. All
13,323 other records matched after adjusting ledger line numbers.

| Linux module | Open before | Observed in both builds | New bindings | Still open |
| --- | ---: | ---: | ---: | ---: |
| Host | 255 | 146 | 97 | 158 |
| Writeback | 201 | 184 | 134 | 67 |
| Guest | 64 | 5 | 5 | 59 |
| Oracle | 36 | 36 | 34 | 2 |
| Total | 556 | 371 | 270 | 286 |

Thirty new offline tests use private files and recorded or scripted
inputs. They check source and ownership evidence, guest identity,
publication and retry receipts, and backup, restore and compaction
outcomes. They establish controller behavior only. Actual quota
exhaustion, kernel writeback errors and remounts need separate system
tests. No live administration or guest entry point ran under mutation.

### Evidence and limits

- [205 propagation bindings](decisions/tooling-propagation.md) checked
  success, injected return and two negative controls. Nine pin an error
  later in the unmodified function. Of 206 attempted sites, the probe
  at `quota_writeback.rs:653` in `qualify_case` did not activate.
- [Nine loops](decisions/tooling-loops.md) detected omission of the second
  item with their own assertions. Four others stayed open after an
  inactive probe, an unrelated failure or an unwrap. Two successful
  loops also passed simpler checks and count only once.
- [56 decisions](decisions/tooling-observed-tier-a.md) required 129
  assertion controls. Each selected test had to witness its own input
  on both builds. Across all 270 additions, 88 also had complete natural
  outcomes. Injected errors and bounded loops do not add natural rows.
  The ledger records execution evidence, not compiler MC/DC.
- On Rust 1.100.0, macOS arm64 and Docker Linux arm64 passed debug and
  release inventory and plan tests, 2,221 tooling pairs, 3,461 named
  bindings and the audit of 8,571 Tier A models. The inventory and
  reconciliation files matched byte for byte. Linux also passed the
  operational smoke tests. macOS passed 1,635 workspace tests with 21
  ignored per profile, formatting, inventory Clippy and the Windows MSVC
  test compile check.
- Linux matched all six pinned reports to discovery. Each profile
  reproduced 129 assertion controls, 66 loop trials and 820 propagation
  trials. The gap report contained both profiles for each of the 286
  open quota sites. On macOS the six pinned runs reproduced the existing
  876 assertion controls at 545 decisions, 144 loops and 2,502 propagation
  bindings per profile. Only Linux ran new discovery in this batch.

### Next fixtures

Of the 286 remaining quota sites, 185 had no observation in either
Linux profile. Prioritize the 101 reached sites, including the loops in
`mapped_block`, `finish`, `qualify` and `compare_tree`. Keep device
administration and process teardown outside the mutation runner.
Across all targets, 1,571 propagation sites, 563 loops, 1,482 predicates
and 510 other decisions remain open. The historical target admission
question from the preceding checkpoint is still open.

## Tier A review across the 4,821 open decisions on 17 December 2026

From `df5a8f8f`, the [queue](qualification.md) fell by **425** to
**4,396**. The new rows cover 56 source files. Of these decisions, 343
belong to xtask, 56 to the inventory and 26 to the compound resource
binary. The source set and all 13,593 IDs stayed fixed. The other
13,168 records matched after accounting for shifted ledger line numbers.

| Reviewed contract | Added | Also complete on natural inputs in both macOS profiles |
| --- | ---: | ---: |
| [Function or callback return](decisions/tooling-propagation.md) | 295 | 27 |
| [Bounded iteration and second-item omission](decisions/tooling-loops.md) | 47 | 10 |
| [Assertions on conditions and arms](decisions/tooling-observed-tier-a.md) | 83 | 83 |
| Total | 425 | 120 |

On macOS the 54 additional tests use private Cargo projects, small resource databases,
fixed digest expectations and offline command transcripts. They check
decisions in the controllers, including the distinction between a local
revision and a follower's durable receipt. They do not qualify the real
tools, machines or system failures represented by those transcripts.
Controlled returns and bounded loops do not supply missing natural
outcomes. These counts do not measure compiler MC/DC.

### Reuse and verification

- Discovery can now try four eligible tests, restarting the entire
  contract each time. Seventeen accepted loops needed another test
  in both builds. No propagation credit depended on a retry. Previously
  accepted controls remained bound to their exact fixtures.
- Both macOS profiles reached 423 previously unseen open decisions
  without losing a previously observed one. Of the new propagation
  bindings, 256 expect normal continuation without a fault and 39 pin
  a later error message. The function must return the injected error
  immediately in either case.
- Rust 1.100.0 on macOS arm64 passed 1,635 workspace tests with 21
  ignored per profile. Formatting, inventory Clippy, the Windows MSVC
  test compile check, the profile comparisons and the plan tests passed.
  Docker Linux and macOS passed debug and release inventory tests,
  observations and obligation audits. Their inventory and reconciliation
  files matched byte for byte. Linux also passed the operational smoke
  tests. The mutation campaigns ran on macOS.
- Each profile reproduced 876 assertion controls at 545 decisions,
  144 loop bindings in 1,026 trials and 2,502 propagation bindings in
  10,008 trials. The receipt checks matched all six pinned runs to
  discovery. They compare inputs, exact tests and outcomes. Discovery
  can instrument additional witnesses, so the disposable binaries can
  differ. The new report contains all 8,792 open decision/profile pairs.

### Remaining decisions

| Host | Complete natural observations | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS | 648 | 1,325 | 2,423 |
| Docker Linux | 680 | 1,319 | 2,397 |

1. Use the [replay diagnostics](tooling-review.md#tier-a-assertion-replay)
   with the fixture plan. Of 1,776 open propagation decisions, 1,445 need a successful
   operand on macOS, 242 need a separate fixture and 89 had incomplete
   trials. The remaining queue includes 572 loops, 1,523 predicates
   and 525 other decisions. The planner proposes 7,792 missing events
   per profile. It groups 3,924 observed events at 1,890 open sites
   into 285 candidate setups.
2. Review whether to admit the standalone
   `weekend-resource-envelope::weekend-resource-envelope` target to the
   manifest's historical evidence list. Four loop comparisons and one
   predicate matched on both profiles but remain open outside that list.
   Keep the compound binary's evidence separate.
3. Design Linux-specific controls for the 153 sites reached on Linux
   and absent from both macOS runs, including the quota host, writeback,
   oracle and guest. Keep live process cleanup and real volume ownership
   out of offline mutations.

## Tier A tooling and CI selection on 16 December 2026

Starting at `ff9b9f54`, this batch audited all 5,338 open decisions. It
added **517** reviewed execution records across 34 files and left
**4,821** open in the [qualification summary](qualification.md).
Of the additions, 514 belong to xtask and three to the inventory. The
source set and all 13,593 IDs stayed fixed. The other 13,076 records
matched after adjusting ledger line numbers.

### What drove CI time

[Engine checks #498](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49769449706)
took 2h 37m 24s. Of 101 jobs, 82 were R1 shards (76 Linux, four macOS
and two Windows). They occupied about 2,271 runner-minutes summed across
jobs. The last non-shard job finished about 37 minutes after the first
jobs started. These figures describe the old run. They provide no timing
guarantee for the new one.

The prior #124 diff changed only test fixtures, review code and evidence.
An inventory path used to select the entire native mutation suite.
The [PR selector](tooling-review.md#which-ci-jobs-run-on-a-pull-request)
now compares the complete merge-base diff and checks the rest of the
manifest for changes. The previous diff selects two Linux jobs in
Engine checks. One selects scope and the other exercises the affected
tooling, including both source observations. This batch also changes
the dispatch workflow, so it keeps the engine jobs. Neither route needs
the unrelated 82 shards. The separate fuzz workflow still runs. Record
hosted timings after the push. Weekly, manual and release qualification
retain full R1 coverage.

### What was exercised

The [reuse plan](tooling-review.md#generate-fixture-inputs) grouped
existing witnesses before fixture work split across packaging,
workloads and storage. Fifty new tests in 29 fixture files cover ABI
consumers, delivery receipts, quota and maintenance reports, archived
workload pairs, follower backup, and the 128-case shard boundary.
Both macOS profiles reached 594 previously unseen open sites and lost
none. A private maintenance fixture runs within the original platform
guard. Test insertion rejects layouts that would move inventoried spans.

| Reviewed contract | New decisions | Required evidence in both macOS builds |
| --- | ---: | --- |
| [Propagation](decisions/tooling-propagation.md) | 420 | 280 successful returns and 140 stable later errors. Swallowing or replacing the injected error failed the return assertion. A mapping closure collected into a Result has its own boundary. |
| [Loops](decisions/tooling-loops.md) | 18 | Each passed all seven prefix and omission trials. At `r1_plan.rs:256` the 129-case fixture checks both stripes and both profiles, catching the missing second shard by assertion. |
| [Assertions](decisions/tooling-observed-tier-a.md) | 79 | 166 first inversions, six transition inversions, six pattern gates and 23 redirects across five matches. Two additional first-item controls coincided with reviewed loops and earned no second credit. |

Only 91 of these additions also have complete unmodified observations.
Controlled returns and bounded iteration do not supply missing natural
inputs or prove compiler MC/DC. Offline commands, synthetic workers and
a test C provider verify local decisions. They do not qualify real
mounts, capacity failures, remote platforms or delivered binaries.

### Local verification with Rust 1.100.0

- macOS arm64 passed 1,635 workspace tests in each mode with all features
  (21 ignored). Formatting, inventory Clippy with warnings denied and
  Windows MSVC inventory test compilation passed. Native Windows remains
  a hosted check.
- macOS and Docker Linux ran debug and release observations, inventory
  tests and the complete plan suite. Both checked 2,411 tooling pairs,
  2,766 named decision bindings and all 8,571 Tier A models. Linux
  reproduced the inventory, review and qualification summary byte for
  byte and passed the 94-test worker preflight and operational smoke test.
- macOS explored 2,331 propagation sites, 360 loops and 931 assertion
  sites in each mode. The pinned replay checks 2,207 propagation
  bindings, 97 loops and 741 assertion controls across 462 decisions
  against the exact exploratory receipts.
- The CI routing tests cover a changed manifest contract, worker, registry,
  inventory source, unknown input and workflow change. Actionlint 1.7.12
  checked the workflow. Moving the selector into the existing catalog
  suite preserved the reviewed Cargo target list.

### Remaining decisions

| Natural inputs | Complete in both profiles | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS arm64 | 625 | 1,350 | 2,846 |
| Docker Linux | 659 | 1,337 | 2,825 |

1. Of 2,071 open propagation sites, 1,709 still need a successful
   operand on macOS, 238 need a separate fixture and 124 have incomplete
   trials. In the last group 75 probes never activated, one natural
   return failed the required observation and 48 swallowed errors
   failed to reproduce the required return.
2. The remaining 619 loops, 1,600 predicates and 531 other decisions
   still need independent outcomes or controls. The audit retained
   9,642 of the original 10,676 macOS fixture-plan rows unchanged and
   proposes 8,884 additional events per profile. The reuse report groups
   3,872 events at 1,891 open decisions into 266 candidate setups.
3. Separate Linux-only controls from macOS-ledger replay. Both Linux
   builds observed 152 sites absent from the macOS pair, including the
   quota host, guest, writeback and oracle. Observing them earns no
   mutation credit. Keep native resource ownership and live process
   cleanup outside the offline mutation runner.

## Tier A fixture reuse and replay on 16 December 2026

On top of `f949d76d`, the [queue](qualification.md) fell from 5,701 to
**5,338**. We audited every open decision. **363** gained reviewed
execution evidence across 32 source files, including 357 in xtask and
six in the fuzz test target. The source set and all 13,593 IDs stayed
fixed. The other 13,230 records matched after resolving ledger line
numbers. No runtime or driver dispositions changed.

The 36 new tests in 29 fixture files exercise artifact selection, coverage
reports, build plans, isolated workers, workload receipts, command output
and derive parsing. Both macOS profiles reached 314 previously unseen
open sites without losing any previously observed site. Only 76 of the
363 additions also had complete natural observations. The rest rely on
bounded intervention at a loop or return boundary. These results cannot
establish compiler MC/DC or qualify the platforms simulated by a fixture.

### New controls accepted in both macOS profiles

| Contract | Decisions | Required result |
| --- | ---: | --- |
| [Propagation](decisions/tooling-propagation.md) | 297 | 278 normal returns and 19 reproducible later errors. Continuing after injection or returning a substitute had to fail the boundary assertion. An immediately invoked result closure returns before the caller's cleanup. |
| [Iteration](decisions/tooling-loops.md) | 10 | The same invocation passed all seven prefix, exhaustion and omission trials. Prefer a direct module fixture for an unpinned loop. The two required struct attributes now detect omission of the second attribute at `record.rs:11`. |
| [Assertions](decisions/tooling-observed-tier-a.md) | 56 | 57 individual redirects across 17 matches, 26 initial inversions, 12 transition inversions and 14 pattern gates. Each exact named test caught its own change. |

For each supported match the runner replaces the selected arm's expression
with the next arm's expression once, wrapping around at the end. One
surviving arm leaves the entire decision open. This exposed differences
in platform artifacts, library flags, compatibility endpoints, schedule
outcomes and coverage metrics. Guarded, binding and attributed arms need
separate controls.

### Verification on Rust 1.100.0

- macOS arm64 passed the all-feature workspace in debug and release
  (1,635 passed, 21 ignored each), formatting, inventory Clippy with
  warnings denied, and Windows MSVC inventory test compilation via
  `cargo check`. Windows execution was not measured.
- Both macOS and Docker Linux ran the inventory tests, all plan tests
  including the ignored checks, 2,586 tooling pair replays, 2,249 named
  bindings and the independent audit of 8,571 Tier A models. Linux also
  passed the operational smoke test and reproduced the inventory, review
  JSON and qualification summary byte for byte.
- macOS explored 1,874 propagation sites, 308 loops and 812 assertion
  sites per mode. The [receipt comparison](tooling-review.md#verify-reviewed-replays-against-exploration)
  checked 1,787 propagation bindings, 79 loops and 540 assertion controls
  across 383 decisions against their full campaigns in each mode.
- Discarded an early run when a changed list-only preview tried to start
  a build and child output joined a test verdict. An occupied output path
  now stops unintended builds, and a trailing newline isolates the verdict.
  Fresh observations and campaigns used those fixes. Simultaneous assertion
  profiles also exceeded the snapshot deadline. Running them sequentially
  kept the 20-second limit and all cleanup checks. No timeout counted as a
  detection.

### Remaining work

| Open decisions by natural inputs | Complete in both profiles | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS arm64 | 607 | 1,291 | 3,440 |
| Docker Linux | 635 | 1,355 | 3,348 |

The [fixture planner](tooling-review.md#generate-fixture-inputs) checked
all 10,676 remaining macOS plan rows against the original 11,402.
Both profiles need 10,214 additional events. The reuse report groups
3,748 observed events at 1,814 decisions into 258 candidate setups.
It leaves 98 events without a shared qualified name and two single-build
events unassigned. These are leads for extending tests. They earn no
review credit.

1. Of 2,491 open propagation decisions on macOS, 2,149 need a successful
   operand, 255 need separate fixtures and 87 had incomplete trials.
   In 62 trials the probe never activated. In 25 the swallowed-error
   trial did not establish the required return.
2. For the 637 remaining loops, start with `xtask/src/r1_plan.rs:256`.
   Supply at least 129 eligible cases to exercise a second shard. Assert
   both list files and both build profiles. The first-item control alone
   caught a loss, while the second omission still led to an unwrap.
3. Use the named setups to extend the 1,671 predicates and 539 other
   decisions. Separate real platform operations and process lifetimes
   from the offline fixtures. Keep only exact, independently detected
   changes in the ledgers.

## Tier A after the stack merge on 16 December 2026

Starting from `8dca51a8`, **473 more decisions** have reviewed execution
evidence. The [open queue](qualification.md) fell from 6,174 to **5,701**.
The source hashes and all 13,593 IDs stayed fixed. After adjusting ledger
line numbers, all 13,120 other records matched the merged review.

The batch adds 37 tests across 23 fixture files. They cover package input
identity, coverage reports, worker receipts, offline recovery transcripts,
workload results and derive parsing. The two macOS profiles each reached
487 previously unseen open sites and retained all 1,933 previously reached
sites. Of the 473 new entries, 403 belong to xtask, 62 to the fuzz test
target including its private derive copies, seven to the inventory and
one to the SQLite comparator. **148** also had complete natural inputs
in both macOS profiles. Controlled trials do not fill missing natural
outcomes or establish compiler MC/DC.

### How the controls earned credit

| Replay | New decisions | Evidence required in both macOS profiles |
| --- | ---: | --- |
| [Propagation](decisions/tooling-propagation.md) | 350 | 216 successful returns and 134 matching later errors. Swallowing or substituting the injected error must fail the return assertion. A callback has a separate return boundary. |
| [Iteration](decisions/tooling-loops.md) | 21 | 12 tests detected the lost second item at the selected invocation. Nine detected it at the next invocation after a clean survivor. The original invocation must still pass all exhaustion and prefix checks. |
| [Assertions](decisions/tooling-observed-tier-a.md) | 102 | 159 controls detected by the named tests, comprising 88 first inversions, 39 inversions at the first change of value and 32 pattern gates. |

The `Record` field loop at `record.rs:67` now checks a valid two-field
struct followed by one with a misplaced attribute on the second field.
Skipping that field must lose the exact expected diagnostic. Both profiles
reproduced all eight trials. Two other first-item detections at
`record.rs:11` and `xtask/src/r1_plan.rs:256` remain open. Omitting the
second item reached an unwrap in each case. Four more assertion candidates
already qualified through iteration or propagation and count only once.

### Verification on Rust 1.100.0

| Check | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| Inventory tests per OS, macOS and Docker Linux | 88 passed, 15 opt-in | 88 passed, 15 opt-in |
| Full plan per OS | 1,886 named bindings, 2,631 pairs | 1,886 named bindings, 2,631 pairs |
| Source checks per OS | 8,571 matched, 42,855 rejected | 8,571 matched, 42,855 rejected |
| Missing evidence and duplicate controls per OS | 21,652 | 21,652 |
| Natural evidence removal checks, macOS / Linux | 4,523 / 4,638 | 4,523 / 4,642 |
| macOS propagation replay | 5,960 trials at 1,490 sites | 5,960 trials at 1,490 sites |
| macOS iteration replay | 492 trials at 69 sites | 492 trials at 69 sites |
| macOS assertion replay | 431 controls at 327 sites | 431 controls at 327 sites |

The first release propagation run timed out at the copied resource proof
baseline after 20.10 seconds under concurrent load. Cleanup was verified.
The same binary passed that test separately in 19.16 seconds. The full
retry passed with the 20-second deadline and 1 MiB limit unchanged.
Stagger the heavy campaigns. The initial timeout supplied no evidence.

Linux reproduced the final inventory and qualification summary byte for
byte and passed the operational smoke test. An additional attempt to
enforce the macOS observation ledger on Linux stopped at the APFS-only
match in `macos_volume.rs`. The [Linux audit](tooling-review.md#compare-executed-rows)
keeps those inputs unseen. Windows MSVC inventory tests were cross-compiled
with `cargo check`. Synthetic toolchain and command transcripts cover
local acceptance logic only. No CI jobs were added.

### Next batch

| Open decisions by natural inputs | Complete in both profiles | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS arm64 | 606 | 1,341 | 3,754 |
| Docker Linux | 633 | 1,406 | 3,662 |

1. Start with the 86 naturally complete macOS match expressions. Check
   the observable effect of each arm with a named test. Of all 606 complete
   sites, 347 have assertion trials in both builds and 259 still need them.
2. Of the 2,788 open propagation sites, 2,368 need a successful operand
   on macOS, 355 need separate fixtures and 65 had incomplete trials.
   At 53 the probe never activated. At 12 the swallowed-error control
   failed to establish the required return. Keep process lifetimes and
   native operations isolated.
3. Use the [fixture plan](tooling-review.md#generate-fixture-inputs) to
   target the remaining 647 loops, 1,703 predicates and 563 alternatives.
   The 11,402 remaining macOS plan rows matched the pre-review rows.
   They propose 10,959 additional events per profile across all four
   categories, including propagation.

## Tier A fixture and mutation batch on 15 December 2026

Starting from `a4eaf886` on #123, the [fixture planner](tooling-review.md#generate-fixture-inputs)
processed all **6,604** remaining decisions. The evidence audit rejected
16,999 removals from those decision models and checked duplicates as well.
For each profile it proposed 12,360 additional events. Dropping any proposed
event from its local plan left that decision incomplete. These generated
inputs test the observation rules and never count as executed coverage.

Thirty local fixtures in 22 xtask modules exercise artifact selection,
receipt and command validation, planning, workload results and recovery
transcripts. Private copies let the fuzz test target exercise three derive
modules without changing the proc-macro dependency. On macOS the two
profiles retained every one of the 1,780 previously reached open decisions
and reached 583 more, including 108 in derive code. That left 756 with
complete natural observations, 1,607 partial and 4,241 unseen before
reviewing the controls.

### What still needs real inputs

For the 4,241 unseen macOS decisions, count the first applicable condition
in this table. A target can require more than one kind of follow-up.

| First missing prerequisite | Decisions | Follow-up |
| --- | ---: | --- |
| Target outside the 13 observed suites | 352 | Add an isolated executable or integration driver with a result oracle. |
| Cross-package code outside the private macro copies | 74 | Separate the fuzz target from the library build before probing. |
| Linux-only configuration | 589 | Exercise the native paths with their filesystem or quota prerequisites. |
| Windows or non-Unix configuration | 506 | Exercise the Windows implementation on its native runner. |
| No event on the other paths | 2,720 | Add bounded command fixtures or extract pure validation from launch, maintenance and cleanup code. |

Among those unseen decisions, 2,698 are `?` sites. An injected residual
requires a successful execution of the original operand. Calling a real
quota driver, replacing a package or interrupting a live worker inside
the local replay would also require a way to isolate its side effects.
Synthetic Windows records check the host-side reader only.

### Review of the new controls

The [propagation replay](decisions/tooling-propagation.md) exercised 1,200
sites in each macOS profile. The 818 previous bindings held. Of the
322 new bindings, 316 continue to a successful return and six encounter
a different pinned failure later. In every case the first injected error
had to reach the function boundary without continuing. Only 47 new sites
also observed both natural outcomes. A further 48 trials never activated
and 12 failed the swallowed-error control.

The [loop replay](decisions/tooling-loops.md) tried 258 loops. Of those,
48 passed the full protocol in both profiles. Only one of those 48
also saw all five natural iteration events. At 159 sites the original
test passed despite losing its second item. Another 40 ended in an unwrap
or other failure on that trial. Eleven failed an earlier bounded trial.
All 210 remain unqualified by this protocol.

The [assertion replay](decisions/tooling-observed-tier-a.md) tried 851
changes at 617 naturally complete decisions, using 1,466 test invocations
in each profile besides the baselines. Both profiles agreed on the 165
existing bindings and proposed 62 more. One coordinator return already
qualified through propagation. The `Record` derive field loop at
`crates/weekend-db-macros/src/record.rs:67` detects losing the first field
but missed the second. Keep that case open. The remaining 60 sites add
71 controls, including 24 pattern gates.

**430 new scoped entries** cover 398 xtask decisions, 25 in the fuzz
test target and seven in the decision inventory. Of these, 108 also
have complete natural inputs in both macOS profiles. All 13,593 IDs and
the inventoried source set stayed fixed. After accounting for ledger
line numbers, all 13,163 other records matched the previous review.
The [current queue](qualification.md) has **6,174 open decisions**.

### Verification on Rust 1.100.0

| Check | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| Inventory per OS, macOS arm64 and Docker Linux | 86 passed, 15 opt-in | 86 passed, 15 opt-in |
| Full plan per OS | 1,413 named bindings, 2,786 pairs | 1,413 named bindings, 2,786 pairs |
| Source checks per OS | 8,571 matched, 42,855 rejected | 8,571 matched, 42,855 rejected |
| All Tier A models per OS, missing evidence and duplicates | 21,652 | 21,652 |
| Natural evidence removal checks, macOS / Linux | 4,250 / 4,367 | 4,250 / 4,367 |
| macOS propagation replay | 4,560 trials at 1,140 sites | 4,560 trials at 1,140 sites |
| macOS bounded loop replay | 336 trials at 48 sites | 336 trials at 48 sites |
| macOS assertion replay | 272 controls at 225 sites | 272 controls at 225 sites |

The mutation results are for macOS. Both systems reproduced the source
summary. Windows MSVC inventory tests were compile-checked only. No CI job
was added.

| Open decisions by natural inputs | Complete in both profiles | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS arm64 | 648 | 1,285 | 4,241 |
| Docker Linux | 676 | 1,359 | 4,139 |

Linux observed two supervisor decisions in debug only, the guard and
short-circuit expression at byte 18,652 in `xtask/src/supervise.rs`.
They count as partial. Keep platforms and profiles separate.

### Remaining behavioral work

Start with the per-profile `target/r1/observed/fixture-plan.tsv`. On macOS
it suggests 12,001 additional events per profile. Each of the 12,348
remaining rows matches its pre-review plan. For the 3,138 open propagation
sites, 2,717 lack a successful operand in at least one profile, 361 need
a separate fixture and 60 had incomplete trials. The other gaps comprise
1,801 predicates, 668 loops and 567 alternatives.

Keep the scheduled checks separate from PR smoke tests. The mutation runs
are opt-in. The first attempt to run all six campaigns alongside the
workspace hit the snapshot fixture's 20-second deadline. The standalone
debug snapshot baseline took 16.04 seconds under load. The copied resource
proof fixture also exceeded the deadline in concurrent propagation runs
and in a standalone debug baseline on a busy host. The same standalone
debug fixture passed in 7.93 seconds under lower load. The standalone
release baseline took 8.62 seconds. Stagger profiles and check the standalone
baseline before retrying. A deadline failure earns no evidence. Retries
kept the same source, 20-second limit, 1 MiB output cap and cleanup checks.

Of the 648 open macOS decisions with complete natural inputs, 343 lack a
detected assertion for at least one trial in one or both builds. Another
304 lack a corresponding assertion trial in at least one build, including
81 match expressions needing arm-specific checks. The last is the
first-field-only detection in `Record`. Start there with an invalid
attribute on a later field. Keep execution evidence distinct from compiler
MC/DC and release qualification.

## Tier A batch across the remaining queue on 15 December 2026

Starting at `730474ff` on #123, the [independent audit](tooling-review.md#find-the-missing-outcomes-for-every-tier-a-site)
tested the evidence rules for **all 6,772 open sites**. It tried 17,336
distinct ways of removing required outcomes from those sites and repeated
each with duplicate evidence. The 8,571 Tier A sites together accounted
for 21,652 such removals per profile. All incomplete sets were rejected.
Only real execution with reviewed controls changes an individual disposition.

The [propagation ledger](decisions/tooling-propagation.md) adds 158 sites
and the [assertion ledger](decisions/tooling-observed-tier-a.md) adds ten.
The 168 new entries cover 85 decisions in xtask, 56 in the inventory and
27 in the SQLite comparator. The source set and all 13,593 IDs stayed
fixed. The other records match the previous review after accounting for
ledger line shifts. **6,604 decisions remain open** in the
[current summary](qualification.md).

Three temporary workspaces exercise discovery through Git, a filesystem
walk and malformed catalogs. They reached 103 of 104 previously unseen
discovery decisions. The SQLite comparator now accepts an injected
conversion error. At 79 new propagation sites the enclosing function
returned success. In the other 79 a later step failed. The latter require
an identical pinned diagnostic on both continuation paths and across
profiles. Only 20 of these 158 sites also saw both natural outcomes in
the two macOS profiles.

The assertion campaign tried 1,767 changes at 1,213 sites per macOS
profile. Eleven new controls detected changes in inventory reconciliation,
notice selection and replica progress. Both previously deferred output-limit
guards failed the intended assertion on the fixed helper fixture.

| Rust 1.100.0 check | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| Inventory tests per OS on macOS arm64 and Docker Linux | 84 passed, 12 opt-in | 84 passed, 12 opt-in |
| Full plan per OS | 983 bindings, 2,833 pairs | 983 bindings, 2,833 pairs |
| Source checks per OS | 8,571 matched, 42,855 rejected | 8,571 matched, 42,855 rejected |
| macOS natural evidence removal checks | 3,788 | 3,788 |
| Docker Linux natural evidence removal checks | 3,905 | 3,905 |
| macOS propagation exploration | 818 complete of 873 | 818 complete of 873 |
| macOS propagation replay | 3,272 trials at 818 sites | 3,272 trials at 818 sites |
| macOS named assertion replay | 201 controls at 165 sites | 201 controls at 165 sites |

All three propagation test binaries matched the exploration hashes within
each profile. The pinned tests reproduced all four outcomes by decision
ID, including rejection of 818 swallowed and 818 substituted errors per
profile.

### Open behavioral work

| Host | Complete natural observations in both profiles | Partial | Unseen |
| --- | ---: | ---: | ---: |
| macOS arm64 | 561 | 1,219 | 4,824 |
| Docker Linux | 589 | 1,294 | 4,721 |

Linux reached 144 sites that macOS missed, including 39 in the quota
host, 36 in writeback and 33 in the quota oracle. macOS reached 41
sites that Linux missed, including 36 in supervision. These are unit-test
observations. They do not exercise actual volume exhaustion or physical
power loss. The named mutation results above are macOS only. Windows
MSVC inventory tests were compile-checked only.

Use the local `target/r1/observed/obligations.tsv` per platform. Review
the effect of each complete pair before accepting it. For the 3,460
open propagation checks on macOS, 3,101 lack a successful operand in
both builds, 304 need separate fixtures and 55 have incomplete trials.
Of the latter, 43 never activated and 12 failed to reproduce the required
return on the swallowed-error control. The other open decisions are 1,837
predicates, 716 loops and 591 alternatives. Compiler MC/DC remains
unmeasured.

## Tier A propagation on 15 December 2026

Starting at `5290ae0f` on #122, the [comparison](tooling-review.md#propagation-at-a-function-boundary)
classified all 7,432 open decisions. **6,772 remain open** after reviewing
[660 local propagation checks](decisions/tooling-propagation.md) across
55 files and 109 distinct unit tests. The inventory has the same 13,593
decision IDs and source hash. Only these 660 review records changed.
They cover 541 sites in xtask, 85 in the decision inventory and 34 in the
SQLite comparator. Runtime and driver counts stayed unchanged.

Of 4,278 open `?` decisions, 1,132 had a successful operand in both
existing source traces. Only 170 had both natural outcomes in each
profile. The new runner explored 819 sites and reproduced the same 660
complete results in both builds. At 108 of those 660, the ordinary
tests also saw both natural outcomes in each profile. The injected
negative trial checks the local return and diagnostic. Caller behavior,
cleanup, rollback and the original operation's failure modes still need
their own evidence. Compiler MC/DC remains unmeasured.

The debug pilot hit the 20 second deadline twice while hashing a large
resource fixture. The debug xtask copy now optimizes just the SHA-256
dependency. The deadline, 1 MiB output limit and process cleanup checks
are unchanged. Full exploration and named replay remain opt-in.

| Rust 1.100.0 verification | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| macOS replay of #122 across 155 sites | 190 controls detected | 190 controls detected |
| Inventory suite per OS on macOS arm64 and Docker Linux | 78 passed, 11 opt-in | 78 passed, 11 opt-in |
| Source replay per OS | 8,571 matched, 42,855 rejected | 8,571 matched, 42,855 rejected |
| Plan replay per OS | 815 bindings, 2,844 pairs | 815 bindings, 2,844 pairs |
| macOS exploration | 660 complete, 159 incomplete | 660 complete, 159 incomplete |
| macOS replay from the new ledger | 109 baselines, 2,640 trials | 109 baselines, 2,640 trials |

Each pinned replay rejected 660 swallowed errors and 660 substituted
diagnostics. The results matched exploration by ID and fixture. All
three instrumented binary hashes matched within each profile. Replay
took 212 seconds in debug and 232 seconds in release with concurrent
local work. Linux ran the inventory and plan tests. The Windows MSVC
inventory tests were cross-checked at compile time only.

The [source summary](qualification.md) and local `target/r1/tier-a/open.tsv`
give the next work by decision. The open rows have 573 complete natural
observations, 1,273 incomplete in at least one profile and 4,926 unseen
in both.

| Still open | Decisions | Next work |
| --- | ---: | --- |
| Incomplete propagation trial | 159 | Start with the 94 activations without a successful return witness. Check the other 65 inactive trials for unsupported error types or fixture selection. |
| Other propagation fixtures | 313 | Use focused tests for separate return boundaries, process lifetimes and native operations. |
| Missing successful operand in at least one profile | 3,146 | Supply a passing input before injecting a failure. |
| Remaining contracts | 3,154 | Review the 1,847 predicates, 716 loops and 591 alternatives against their distinct outcomes. |

## Tier A source and assertion replay on 15 December 2026

Starting at `9839fa44` on #121, the [plan replay](tooling-review.md#tier-a-assertion-replay)
now checks source bindings for all 8,571 Tier A sites, including all 7,587
original gaps. All five malformed variants per site were rejected. These
checks can catch stale inputs to review but cannot close behavioral gaps.

The [execution ledger](decisions/tooling-observed-tier-a.md) adds 155
reviewed sites across 38 files. There are 72 in xtask, 14 in the inventory
and 69 in deterministic input replay. The 56 distinct tests detect 174
operand inversions, ten omitted first items and three pairs of opposing
changes to fallible checks. The [source summary](qualification.md) now
shows **7,432 open Tier A decisions**. Comparing by target and source
order accounted for 170 relocated decisions in the coverage verifier.
No other dispositions, controls on existing decisions or tiers changed.

The new receipt regression removed 14 required fields individually while
keeping the supervisor sidecar consistent. Missing `invocation_error`,
`cleanup_failure` or `failure` had been accepted as an explicit JSON null.
Coverage verification now requires these keys. Incomplete old receipts
need to be regenerated. Expected nonzero exits still require the exact
recorded failure. The three named `r1-tier-a-coverage-` mutations were
caught by the receipt test in both profiles at `56615643`.

| Rust 1.100.0 verification | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| Inventory suite on macOS and Docker Linux per OS | 73 passed, 8 opt-in | 73 passed, 8 opt-in |
| Source replay per OS | 8,571 matched, 42,855 rejected | 8,571 matched, 42,855 rejected |
| Remaining plan per OS | 7,432 contracts, 2,844 pairs | 7,432 contracts, 2,844 pairs |
| Docker Linux receipt, mutation registry and output limit tests | 19 passed | 19 passed |
| macOS exploratory changes across four test binaries | 2,350 at 1,737 sites | 2,350 at 1,737 sites |
| Final trial detected by assertion | 626 | 660 |
| Survived / inactive | 532 / 369 | 546 / 372 |
| Unwrap / other failure | 775 / 48 | 726 / 46 |
| macOS replay of the named ledger | 190 controls | 190 controls |

The exploratory results above were recorded on the pre-fix source in
`2906ca99`. Test names can vary with scheduling. The reviewed replay
requires the exact same detecting tests and independent complete source
outcomes in each profile. The runs isolate each trial's temporary files
after a failed construction left a fixture behind and a reused process ID
caused an unrelated failure. Both workspace and inventory Clippy ran with
warnings denied. The Windows MSVC test targets were cross-checked only.
Compiler MC/DC remains unmeasured.

### Remaining Tier A work

The following counts use the refreshed observations after integrating
`50dec7a4`. Scheduling can affect which open outcomes are observed.

* **681** open sites had complete outcomes in both runs. Check surviving
  changes and replace incidental unwrap failures with direct assertions
  on the expected rejection, effects and cleanup. Two proposed bindings
  stay open because the [Linux helper job on #121](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49499358809/job/152385569311)
  returned `CliFailure` instead of `ParseError`. The [fixture regression](helper-controls.md#replica-progress-fixture-launch-on-linux)
  reproduced this outcome with a writer held open. The original CI report
  omitted the OS error. At `50dec7a4`, the full helper command passed on
  macOS and Docker Linux and all 1,000 Linux repetitions with the held
  writer recorded a child. Keep the two proposals out of the reviewed
  ledger pending a new exploration and review on the fixed source.
* **1,825** had incomplete outcomes in at least one profile. One was
  complete only in debug. Add failure fixtures at the first failing
  call and check subsequent writes, cleanup and published evidence.
* **4,926** were unseen in both runs. The host quota and writeback modules
  alone account for 456. Capture the platform fixtures or isolate their
  decisions behind deterministic inputs. Keep operations on live resources
  outside the automatic mutation runner.

## Operational tooling and example replay on 15 December 2026

The [operational ledger](decisions/tooling-operations.md) records 321
scoped execution dispositions and one object-construction invariant
across 18 files and seven Cargo targets. The [review summary](qualification.md)
moves from 7,909 to 7,587 open tooling records. All remaining records
are Tier A. Comparing every record to `f98a300a` found exactly 322 changed
dispositions. All 13,593 decision descriptions, tier assignments and the
other 13,271 review records are unchanged.

The [replay guide](tooling-review.md#operational-checks-and-examples)
covers the new Ubuntu native step. It adds no matrix jobs. The four
generators reproduced 178 of 179 inputs before the refresh. The extended
image now uses 102,400 bytes. The earlier 98,304-byte input stays in the
corpus as `extended-v4-pre-catalog`. The replay checks the bytes of all
179 generated files and keeps the additional corpus inputs.

| Rust 1.100.0 verification | Debug | Release |
| --- | --- | --- |
| macOS arm64 workspace, all features | 1,635 passed, 21 ignored | 1,635 passed, 21 ignored |
| Inventory suite | 71 passed, 4 opt-in tests | 71 passed, 4 opt-in tests |
| Plan replay | 7,587 contracts, 3,018 pairs | 7,587 contracts, 3,018 pairs |
| Uninstrumented examples on macOS and Docker Linux | 9 runs per OS | 9 runs per OS |
| Cache publications with fresh reopen on each OS | 6 passed | 6 passed |
| Generator counts on each OS | 70 + 7 + 66 + 36 | 70 + 7 + 66 + 36 |
| Docker Linux operational, diagnostic and quota process cases | 11 passed | 11 passed |

Both profiles replayed the 209 Tier C sites and the existing observation
requirements. The macOS source trace saw complete outcomes at 27 Tier B
sites, partial outcomes at 64 and no observations at 231. Separate
operational checks include standalone generators, Linux quota tests
and the native jobs linked in the ledger. They do not turn those 231
sites into observed source pairs. Compiler MC/DC remains unmeasured.

The xtask test targets also compiled for Windows MSVC in both profiles.
Native Windows execution stays in CI. Strict Clippy, rustfmt and actionlint
passed. The parent passed local follower backup, restore and reseed with separate
durable acknowledgment, Docker native faults and the 30-day Linux server
and macOS client schedule. The wrong Rust version first caused the
server build to fail. Both runs retired their Docker resources. The
successful schedule used Rust 1.100.0 and recorded 432 events.

Continue with the Tier A verdict and campaign controls. Preserve the
observed pairs when adding mutation checks. The native release runs and
the 5,980 scanner blind spots remain separate obligations.

## Darwin ThreadSanitizer calibration on 15 December 2026

[PR #119's first hosted run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49442201719/job/152194208363)
reported the deliberate race, then aborted with signal 6. The stricter
process verdict correctly rejected the signal. The workspace never ran.

The [calibration contract](qualification-automation.md#run-one-hosted-workspace-threadsanitizer-check)
now requires a normal exit of 66 and the expected diagnostic for each
deliberate race. Local replay with the patched runtime and pinned nightly
produced 0, 66 and 66 with verified cleanup. Neither the clean control
nor the workspace inherits the setting.

The updated planner includes five new mutations and three new source
controls. It selects 5,007 cases per profile. The open queue remains at
7,909 tooling records. The scanner now lists 5,980 AST blind spots.

## Tooling execution and process verdicts on 15 December 2026

The [execution guide](tooling-review.md#compare-executed-rows) covers the
new opt-in source trace and the independent CI replay. The batch reduced
the tooling queue from **8,128 to 7,909**. It added six source decisions,
bound 16 decisions to named controls and recorded smoke evidence for
all 209 Tier C sites. The [strict summary](qualification.md) keeps the
runtime and driver queues at zero. No tier was lowered.

Three regressions first failed against the old verdicts. Success and
requested stop could accept a timeout, and a campaign could accept a
stopped process as ordinary success. Timeout and cancellation now veto
both kinds of completion. A stopped child needs the explicit stop
contract. A signal cannot satisfy an expected assertion failure.

| Open records | Both profiles met the source rule | Some evidence only | Unseen | Total |
| --- | ---: | ---: | ---: | ---: |
| Tier A | 834 | 1,804 | 4,949 | 7,587 |
| Tier B | 7 | 18 | 297 | 322 |
| **Total** | **841** | **1,822** | **5,246** | **7,909** |

The 841 records span 276 target, file and function groups. They include
173 residuals with both outcomes and 17 loops with all three exhaustion
cases. They remain open for expected effects, cleanup and applicable
mutation controls. One supervisor EOF check reached both outcomes in
debug and only one in release. No result combines profiles. The unseen
count includes 413 records outside the selected targets. The remaining
5,979 AST blind spots and compiler MC/DC are separate obligations.

| Rust 1.100.0 check | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace with all features | 1,627 passed, 21 ignored | 1,627 passed, 21 ignored |
| macOS arm64 isolated mutations | 20/20 caught | 20/20 caught |
| macOS arm64 instrumented unit suites | 543 passed | 543 passed |
| macOS arm64 example invocations | 9 passed | 9 passed |
| macOS and Docker Linux arm64 inventory tests and plan replay per host | 72 passed | 72 passed |
| Docker Linux arm64 targeted xtask tests | 6 passed | 6 passed |

The clean mutation runs at `7f7e5717` used identical hashes for 1,583
copied files. Each profile ran four distinct baselines and 68 supervised
commands. Review confirmed the exact intended test failed for each
mutant with exit 101 and successful cleanup. The later trace at
`ad2a6ee5` included the new preview diagnostic fixture. The source
selector test passed in each unmodified workspace run. The instrumented
copy deliberately omits that one text comparison.

Both hosts reproduced the checked summary and validated the category,
owner and alternatives of every open record. They replayed 3,052 proposed
pairs for 2,019 predicates. Formatting and strict Clippy passed locally.
The PR plan selects 5,002 mutations per profile, including each of the
20 changed cases once. Only those 20 ran in the local isolated campaign.

Next, use the [verdict witnesses](decisions/tooling-observed-verdicts.md)
to add focused negative controls for receipt admission, stale candidate
identity and worker selection. Exercise missing residuals through real
caller failures and run native-only branches on their target systems.
The full trace is opt-in so normal PRs retain the lightweight plan replay.

## R1 tooling review tiers on 15 December 2026

The [tooling review guide](tooling-review.md) separates work on the
qualification system from [engine release readiness](#follow-up-implementation-and-qualification).
The planner classifies all 9,093 tooling records, including the 8,133
previously open at `5dd57b34`. Unknown functions default to A.
The [first Tier A review](decisions/tooling-boundary-current.md)
accounts for 25 new planner records and five existing mutation runner
records. No runtime or driver disposition changed.

| Open review work | A | B | C |
| --- | ---: | ---: | ---: |
| Propagation | 4,281 | 236 | 196 |
| Iteration | 726 | 42 | 2 |
| Predicates | 1,998 | 30 | 8 |
| Other decisions | 592 | 14 | 3 |
| **Total** | **7,597** | **322** | **209** |

The [generated snapshot](qualification.md) lists **8,128 open tooling
records**. Tier assignment alone closed none. The independent replay
checked 3,092 pairs for 2,036 open predicates across 35 formula shapes.
Each pair changes one input and the expected result. Feasible execution
and compiler MC/DC remain separate questions. The AST inventory now
reports 5,979 blind spots.

The previous baseline check accepted an exit-zero report with a timeout
or cancellation flag if the usual failure string was absent. A regression
reproduced that result. Either flag now disqualifies the baseline.
The preview also exposed a missing malformed-expression case and two
synthetic zero-test markers in assertion output. The revised fixtures
isolate the intended failures without weakening the runner.

Verification used Rust 1.100.0 and the same 1,580 copied files for
the isolated campaigns at `fbabb333`. The release run caught 33 cases
on its first pass. Two compilations reached the 120-second deadline
before running tests. Both processes reported verified cleanup.
The exact `r1-tier-caught-report` and `r1-tier-caught-summary` cases
then failed in the intended test on retry with the same deadline.

| Local check | Debug | Release |
| --- | ---: | ---: |
| macOS arm64 workspace, all features | 1,625 passed, 21 ignored | 1,625 passed, 21 ignored |
| macOS arm64 isolated mutations | 35/35 | 33 + 2 on retry |
| macOS and Docker Linux arm64 inventory tests per host, including explicit replay | 67 passed | 67 passed |

Formatting, Clippy with warnings denied, actionlint and strict
reconciliation passed. Linux and macOS generated byte-identical
summaries. CI compares the snapshot and replays the pairs after
reconciliation. The next Tier A batch should cover missing and stale
evidence in the reconciler and supervisor. Start with the 76 open
propagation sites in `review.rs::reconcile` and check what each failure
allows the caller to publish.

## R1 driver reconciliation on 15 December 2026

**All 348 driver records have an individual review.** The
[admin review](decisions/admin-profile-current.md) covers the last
20 records, eight in the shared parser and twelve in command dispatch
and stream handling. Fourteen records have named source controls.
The other six document execution or platform-specific evidence.
Comparing the 13,559 records with `db34e0fb` found no other disposition
changes. All 4,143 runtime records remain reviewed.

The process test applies an invalid profile, a valid zero-entry limit
and no override to both bounded and streaming import and export.
Refused imports publish no database. Streaming export can leave an
empty file after a budget refusal. The test removes it before retry
and compares both successful exports with the golden stream.

The clean macOS arm64 runs used Rust 1.100.0 at `1eae0fb0` and matched
all 1,578 copied input hashes. Each of the 24 `r1-admin-driver-` cases
failed in its expected test with exit code 101. All 79 commands per
profile passed supervision and cleanup checks. The two runs kept
about 2.2 MiB of receipts combined.

| Check | Debug | Release |
| --- | ---: | ---: |
| macOS mutation baselines | 3/3 | 3/3 |
| macOS mutations caught | 24/24 | 24/24 |
| Docker Linux arm64 admin tests, including the explicit I/O replay | 16 passed | 16 passed |
| i686 Linux musl length test under QEMU | 1 passed | 1 passed |
| Linux native error and length mutations caught separately | 4/4 | 4/4 |
| Decision inventory | 60 passed | 60 passed |
| macOS workspace with all features | 1,624 passed, 21 ignored | 1,624 passed, 21 ignored |

Input metadata and final output sync each returned an injected EIO
on the intended file descriptor. Both retries succeeded. The 32-bit
process refused a sparse 4 GiB input before publication. The manual
Linux capacity job now runs both checks in debug and release. The
Windows compact guard retains its [same-arity process evidence](#native-windows-compact-dispatch).
Use the separate `windows-admin` job to verify the pushed revision.

Formatting, Clippy with warnings denied, actionlint and strict
reconciliation passed. The PR plan includes all 24 cases in both
profiles. At this checkpoint the inventory listed
8,133 tooling records awaiting review and 5,971 AST blind spots.
Compiler MC/DC, native qualification and delegated obligations
remain separate release gates.

## R1 runtime reconciliation on 14 December 2026

**All 4,143 runtime records have an individual review.** Comparing
`d2d70928` with `f291cf0f` matched all 13,559 inventory records. Only
the final 56 runtime dispositions changed. The [review tables](decisions/service-runtime-current.md)
bind 28 decisions to named source controls, identify one overlapping
guard and document 27 execution witnesses, overlaps, invariants or
delegated errors.

| Runtime area | Records reviewed | Behavior checked |
| --- | ---: | --- |
| Study peer | 29 | Each worker stopping independently, offline commands, failed replies after a durable edit and exhausted registers |
| Snapshot replication | 15 | Option parsing, optional health reports, retry after refusal and stopping on lost follower progress |
| Model derive | 8 | Default expressions in schema and decoding, field traversal and malformed input |
| Write coordinator | 4 | Dropped notices and replay of the original receipt under a legacy limit |

The Study tests reopen the database after a broken output pipe. A
failed status reply leaves revision 2 intact. A failed reply after
practice preserves revision 3 and its seven minutes. The snapshot
tests keep diagnostic reports separate from the follower's durable
acknowledgment and the writer's local commit.

On macOS arm64 with Rust 1.100.0 the fast preview caught all 33 new
`r1-service-review-` mutations. A clean checkout of `f291cf0f` ran
them together with the preceding 34 service and task cases. The
debug and release runs used identical hashes for all 1,578 copied
files. Each mutation failed in its named test with exit code 101.
All 223 commands per profile passed supervision and cleanup checks.
The two runs retained about 5.4 MiB of compact receipts combined.

| Local check | Debug | Release |
| --- | ---: | ---: |
| Isolated baselines | 18/18 | 18/18 |
| Isolated mutations caught | 67/67 in 207.11 s | 67/67 in 357.47 s |
| Decision inventory | 60 passed | 60 passed |
| Workspace with all features | 1,623 passed, 21 ignored | 1,623 passed, 21 ignored |

Formatting, Clippy with warnings denied and strict reconciliation
passed. The PR plan selects all 67 cases in both profiles. Hosted
platform results, including the Windows coordinator checks, remain
separate from this local run.

At this checkpoint, 20 driver and 8,133 tooling decisions awaited
review. The inventory also reported 5,971 AST
blind spots. Runtime reconciliation alone cannot establish compiler
MC/DC, fulfill native and delegated obligations or qualify a release.

## R1 service diagnostics and task admission on 14 December 2026

Runtime gaps fell from 132 to **56 of 4,143**. The
[shared service review](decisions/app-support-current.md) reconciled
20 records in the snapshot and coordinator binaries. The
[task review](decisions/task-admission-current.md) reconciled 56 in
the task CLI and library. All other runtime dispositions stayed
unchanged. At this checkpoint the remaining records covered Study (29), snapshot
replication (15), the derive macros (8) and the coordinator (4).

The notice tests separate the UTF-8 byte limit from a stopped or full
queue. The profile test checks all nine database limits and duplicate
bits. The task CLI tests distinguish the intended argument error from
a failure to open the sentinel file. A process-test preview initially
refused all ten task cases because Cargo reused the integration test
while rebuilding the application. The preview now verifies the selected
application source and a fresh binary for each mutation. A cached test
driver must have been compiled in that preview's baselines. The new
regression rejects missing, stale and unrelated artifacts.

On macOS arm64 with Rust 1.100.0 at `b198c376`, the preview and the
two isolated runs used identical copied inputs. The runner marked the
checkout dirty because it also copied an unrelated untracked example.
No release qualification is claimed. Each run covered six baseline
commands and 34 cases across `r1-app-support-` and `r1-tasks-admission-`.
All expected test names, exit codes and process cleanup reports matched.

| Check | Debug | Release |
| --- | ---: | ---: |
| Isolated mutations | 34/34 in 81.82 s | 34/34 in 136.07 s |
| Four affected packages with all features | 629 passed, 5 ignored | 629 passed, 5 ignored |

Formatting, Clippy with warnings denied for the four packages and
strict reconciliation passed. The [generated summary](qualification.md)
counts 20 driver and 8,133 tooling gaps. The preview changes added eleven
tooling records. The inventory still reports 5,971 AST blind spots.
The two mutation runs kept roughly 3 MiB of receipts combined after
automatic removal of build outputs and source copies.

## R1 publication and typed restore on 14 December 2026

Individual runtime gaps fell from 656 to **132 of 4,143**. The
[unchanged-function ledger](decisions/architecture-revalidation.md)
revalidated 391 earlier decisions. The [edited-function ledger](decisions/publication-restore-current.md)
accounts for another 110. The manifest adds 22 named controls and one
overlapping syntax record. No previously reviewed runtime disposition
changed. Delegated errors, execution witnesses and invariants retain
their narrower meanings. Compiler-wide MC/DC remains unmeasured.

On macOS arm64 with Rust 1.100.0, the two incremental previews caught
21 and 7 mutations. The final packed BLOB test also requires a visible
over-budget row to refuse a scan before it gets deleted or replaced.
The clean runs at `e10e4bda` used identical copied sources, 10 baseline
commands and all 28 `r1-publish-restore-` cases. Both profiles matched
the exact failed test names, exits, cleanup and process reports.

| Local check | Debug | Release |
| --- | ---: | ---: |
| Workspace with all features at `e10e4bda` | 1,608 passed, 21 ignored | 1,608 passed, 21 ignored |
| Clean mutation runs at that commit | 28/28 in 131.31 s | 28/28 in 447.25 s |
| Updated xtask suite | 423 passed, 3 ignored | 423 passed, 3 ignored |
| Fixed-width CRDT encoding regression | 1 passed | 1 passed |
| Decision inventory suite | 60 passed | 60 passed |

The standalone Unix runner at `a849875f` removes copied sources and
Cargo outputs after success. Two selected controls passed again in each
profile, leaving the reports and logs and neither scratch directory.
The local worker still seals evidence before cleanup. The original pair
of 28-case runs occupied about 151 MiB with scratch and 2.6 MiB for
the retained receipts. This checkpoint left the historical archives intact.

At that checkpoint, the remaining runtime records covered the task CLI
and library (56), Study (29), replication CLI (29), coordinator (10)
and derive macros (8). There were also 20 driver gaps, 8,122 tooling
gaps and 5,971 AST blind spots.
The plan against the PR merge base schedules 80 profile jobs. Local
results do not replace hosted or native Windows verification. Continue
R2–R7 after reconciliation and keep follower durability separate.

## Repeated R1 previews on 14 December 2026

Repeat the [same preview command](mutations.md#local-feedback) while
editing a test or draft. The xtask alias optimizes SHA-256 for source
checks. Unix previews reuse one private Cargo build directory, refresh
every copied input and require proof of compilation for each baseline
executable and each mutant. Only baselines in the same run can share
a test binary. The qualification worker still uses clean builds.

On macOS arm64 with Rust 1.100.0 and prebuilt debug tools, the one-case
capacity draft took a median **3.16 s** warm versus **7.75 s** with the
previous preview at `9205612e` (three runs each). The initial run took
5.87 s and `--cold` took 6.47 s. The cache occupied 234 MiB after the
following groups and negative controls. Normal build cleanup removes it.

| Selected controls | Clean debug | Warm preview | Identical verdicts |
|---|---:|---:|---:|
| `r1-page-edit-` | 67.77 s | 21.21 s | 14/14 |
| `r1-observe-scan-collection-` and `r1-observe-scan-point-` | 37.13 s | 24.74 s | 17/17 |

Both pairs matched copied hashes, test commands apart from Cargo's
diagnostic format, baseline names and detections. The page row uses
a repeat after a seven-minute host clock gap in the first preview.
These group timings are single local samples.

The macOS xtask suite passed 422 tests with three ignored. Docker Linux
arm64 passed 89 focused tests. On both hosts a backdated compile error
stopped the baseline, restoration passed, and only the real assertion
failure counted in a draft containing a compiler error and a survivor.
Strict source reconciliation passed with 49 additional tooling decisions,
seven additional AST blind spots and no relocated controls. The runtime
and driver gaps remain open. These previews supply no release credit.

## Faster R1 feedback on 14 December 2026

The [local workflow](mutations.md#local-feedback) at `f744652f` adds
`cargo xtask try-mutations` for Unix developers. Use an existing prefix
or a TOML draft before editing the reviewed registry. Only the regular
`mutations` worker supplies qualification evidence.

On macOS arm64 with Rust 1.100.0, the final paired runs used a prebuilt
xtask and fresh isolated build directories. Each pair had identical copied
source hashes, selected cases, baseline names and verdicts. The first two
rows measure debug campaigns. The last compares prebuilt review executables.

| Workload | Previous command | Faster command | Result |
|---|---:|---:|---|
| `r1-page-edit-` | 67.99 s | 30.68 s | 14 of 14 detected in both |
| `r1-observe-scan-collection-` and `r1-observe-scan-point-` | 45.06 s | 26.11 s | 17 of 17 detected in both |
| Strict reconciliation | 8.30 s | 2.21 s | All five output files byte-identical |

These are individual local runs, not a forecast for hosted CI. The preview
reported a compiler error and a passing mutant as misses and rejected an
ambiguous draft. The macOS xtask suite passed 420 tests with three ignored.
Docker Linux arm64 passed 87 focused tests and detected a draft and a
registered library mutation. The native Windows runner is unchanged.

CI now reuses the optimized inventory build via `cargo r1-review`. The
mutation jobs still require clean rebuilds. The planner selects 78 profile
jobs for this tooling change. That full campaign has not run here. The
[refreshed inventory](qualification.md) added 54 tooling decisions and
13 blind spots. The 656 runtime and 20 driver gaps are unchanged.

## Architecture follow-up on 14 December 2026

The [review](architecture-review.md) used `822c4c5f`. The six implementation
batches through `c7ead9f3` are local checkpoints. See [current support](current-support.md)
for the caller contract and [source qualification](qualification.md) for the
reconciled denominator. No crate was published.

| Batch | Observed result | Remaining boundary |
|---|---|---|
| 1. Failure semantics | The external client saw recovery required after every injected destination write and first-sync error. A failed typed marker read returned the underlying I/O error. C and Odin can query recovery state. | Reconcile unknown outcomes before retry. Native Windows execution remains separate. |
| 2. Operations | A common admission profile covered streaming import, check, backup, compaction and capture. Salvage copied a retained 64 MiB BLOB. TLS transfer and reopen preserved 4,097 keys and both 2 MiB BLOB versions. Unix installation uses a no-replace rename. | Physical capacity, logical envelope and transfer limits remain independent. No in-place exchange on Windows. |
| 3. Read cost and lifetime | With a 512 KiB budget the client counted, found and deleted a 2 MiB BLOB, scanned zero remaining rows and committed. Holding the closed draft and dropping it both measured 392 live core bytes in this run. | Membership does not validate payload contents. Live snapshots retain their pins. |
| 4. Typed workflows | 512 and 513 task restores succeeded. The CLI restored 513 rows twice, with redo IDs 2 and 3. The fault sweep recovered the row and bookmark together. A 129-row upgrade committed twice, then did no work on rerun. Two refused registrations stayed at revision 4. | Registration preflight only covers predictable refusals. A later failure can leave an empty collection. Restore still scans both versions. Shared-index absence can cause a cross-table conflict, tested with a fresh retry. |
| 5. Services | Tested stopped-worker command routing, actor components, a stalled diagnostics sink and a live authenticated poll returning revision 4 with zero manifest headroom. | Samples are best effort. Worker status is observed on commands. Reconnect and uncertain edit reconciliation remain explicit. A poll is no assurance of future install capacity. |
| 6. Developer evidence | Three storage guide snippets executed. The generated matrix checked 9 limits and 64 native names. The relocation report proposed 702 byte moves, all matching the reviewed manifest, and flagged 238 controls for manual treatment. | Proposals confer no execution credit. Historical results stay bound to their original inputs. |

### Local verification

Rust 1.100.0, offline and locked, all workspace features. These runs span the
implementation and the final test and documentation refresh. They are not
one immutable release-candidate campaign.

| Host | Debug passed / ignored | Release passed / ignored |
|---|---:|---:|
| macOS arm64 | 1,598 / 21 | 1,597 / 21 |
| Linux arm64 in Docker | 1,648 / 28 | 1,648 / 28 |

The macOS release build began before the final cross-table test was added.
A separate optimized rerun passed that case and the two service cases.
The standalone inventory passed all 60 tests in each profile on macOS.
Workspace formatting, Clippy with warnings denied, strict reconciliation,
generated summary comparison and Odin signature checks passed. The memory
and file C consumers passed on both hosts. The Odin consumer passed on macOS.

In debug, 67 selected controls on macOS and one Linux rename control
caught their intended changes. The initial macOS run rejected two groups
after the working sources changed. Both passed from a fixed copy. A second
correction qualified the salvage error type and targeted the first parent
lookup in the moved-directory scenario. The corrected group passed with
genuine test failures. This subset does not replace the full R1 campaign.

### Next work at the architecture checkpoint

1. Review the 656 runtime records awaiting individual disposition. The typed
   runtime has 264, core 174, task packages 99, Study 51, replication CLI 35,
   coordinator 25 and derives 8. New decisions and invalidated full-file pins
   both contribute. Start with publication and recovery, then typed restore.
2. Revisit the 20 driver and 8,016 tooling records and 5,943 AST blind spots
   as separate evidence classes. The 13,442 inventoried decisions are source
   records. Compiler-wide MC/DC remains unmeasured.
3. The comparison against `822c4c5f` plans a full R1 campaign across 78
   profile jobs. Run the complete campaign, Windows native paths and delivered
   artifact checks on the candidate, then continue the R2–R7 gates below.
   Keep local commit and follower durability evidence separate.

## Earlier checkpoints

The [private production PR roadmap](production-pr-roadmap.md) turns the
remaining release gates into reviewable batches and defines their stack order.

PRs #1, #2, #3 and #4 are review checkpoints. The production-readiness goal remains open.
The [e2d2268 qualification](candidate-qualification-e2d2268.md) records the
completed checks. This list is the handoff for subsequent work; the full
requirements and historical evidence remain in
[production-readiness.md](production-readiness.md) and the
[acceptance audit](production-acceptance-audit.md).

## Completed at this checkpoint

- [x] Freeze one source for the four-platform, sixteen-package matrix.
- [x] Verify debug/release workspace tests, minimum Rust, exact delivered
  libraries, relocation and the named Rust/C/C++/Odin consumers.
- [x] Finish the 22-target extended ASan campaign and 31-test stable corpus
  replay in debug and release; retain actual counts and executables.
- [x] Bind three seventeen-case microbenchmark samples to the same source.
- [x] Review all fourteen required successful CI jobs, original logs and
  artifact digests, including workspace ASan/TSan, C/Rust ASan, quota,
  Windows and helper checks.
- [x] Verify the snapshot flush regression on macOS/APFS and Linux/ext4.
  Keep zero-progress read rejection and separate local/follower acknowledgments.
- [x] Retain and restore the checkpoint proof; keep Cargo packages unpublished.

## Follow-up implementation and qualification

These are separate work items. A passing historical run retains its original
source, platform, feature mask and workload scope.

| ID | Unfinished step | Completion evidence |
|---|---|---|
| R1 | The [merged-main inventory refresh and named control batch](r1-qualification.md) records every source and an explicit per-record reconciliation result. Current engine TX-V1, admin export, typed, CRDT and snapshot controls are repeatable. PR #2's 16 checks pass, including native Windows. The [Cargo catalog](decision-inventory-catalog.md) expands discovery to all 21 manifests/fourteen workspaces and 66 non-test targets, preserving zero-record targets and binding per-target scope and historical eligibility. | **R1 remains open.** The [runtime review](#r1-runtime-reconciliation-on-14-december-2026) and [driver review](#r1-driver-reconciliation-on-15-december-2026) account for all 4,143 runtime and 348 driver records. Continue with the [Tier A tooling queue](#r1-tooling-review-tiers-on-15-december-2026), generated code, compiler coverage and delegated and native obligations. |
| R2 | The [operational refresh](r2-qualification.md) qualifies engine `6b657e5`: 39 operator outcomes on each Mac/Linux lane, 30 authenticated Study rounds/six paired restarts, and 31 snapshot installations/32 polls with four reconciled lost replies. PR #3's final head passes all 19 checks, including native Windows's 41 operator outcomes. The [pending-pair matrix](coordinator-pending-restore.md) adds unresolved intents, a second lost reply and fresh current/retained observers; PR #4 head `7df2dc2` passes all 19 checks. PR #5 head `2bc8e79` passes all 22 checks, including post-download private package recovery. The [two-writer handoff](coordinator-operator-handoff.md#hosted-native-follow-up-at-pr-6) passes both CLI profiles on native macOS, Linux and Windows: six independently audited 85-outcome runs at PR #6 head `3de695f`, whose full 22-check set is green. The frozen macOS/Docker Linux result retains controller `f5287e6` and selected CLIs `2bc8e79`. | **R2 remains open:** qualify other promised delivered-artifact/deployment profiles and obtain actual operator/deployment acceptance. Current/retained roots, exact receipts and repeat-sync stability remain required. Local commit and follower durable acknowledgment stay separate. Authority selection, external endpoint fencing and intended-account qualification remain explicit deployment duties. |
| R3 | Qualify deployment workloads and resource budgets for the proposed Linux server/macOS client. The [near-cap cache checkpoint](serialization-cache-forks.md) measures fresh-open index construction and affected cache forks on shared and independent graphs with 64 data revisions. Extend this with broader full-width histories and longer contention and maintenance schedules on intended hardware. | Measure p50/p95/p99 response and queue latency, commit rate, RSS/stack, disk growth, maintenance pauses, restore time, recovery point and follower lag. Compare the matched SQLite durability/history profile. Agree on budgets before claiming service limits; accelerated logical months are not wall-clock soaks. |
| R4 | The first deployment has no predecessor release. Verify the current private release endpoints, supported image formats, schema/index and policy migration, rejection and recovery. Qualify specific upgrade or rollback paths when a released predecessor exists. | Exact historical/candidate binaries and original locked inputs pass every promised direction, preserving original files, retained schemas and identities. Existing pinned version pairs do not imply arbitrary compatibility. Future format converters require their own qualification. |
| R5 | Close remaining native deployment profiles. Exercise promised Windows administrative/service workflows under the intended ordinary account, permissions and ACLs; run each additional advertised architecture/filesystem combination. | Native exact-artifact traces, interruption/error outcomes and restoration evidence identify the actual account, filesystem and toolchain. Existing Windows NTFS, owner-quota and delivered-DLL passes retain their named scope. |
| R6 | The [November 25 dependency and notice review](locked-dependency-review-afffd2d.md) scanned all 14 locks, checked all 142 registry version checksums and yank flags, and compared 272 notice files across 16 delivered packages with their sources. The [December 12 audit](#locked-dependencies-and-registry-status-at-6efaba1) verified all 141 registry packages after replacing three yanked Serde versions. The [combined arm64 notice check](#combined-arm64-package-attribution-at-be1ed4e) traced the updated deliveries to their source materials. | Recheck the final release's exact lockfiles, feature sets, toolchains and delivered materials. Legal, support and release approvals remain open. |
| R7 | Freeze the eventual release and consolidate its final evidence, including the follow-up workloads. Establish durable off-machine proof custody, retention and restoration ownership. | One immutable release source binds its promised package/platform, sanitizer, fuzz, decision, compatibility and operational results. Fresh extraction validates the index and reruns the verifier. The local PR proof is a checkpoint, not a retention service. |

The [fuzz acceptance table](production-acceptance-audit.md#fuzz-and-dynamic-analysis-acceptance)
also retains bounded-oracle gaps: broader repeated/compound failures,
adversarial tree complexity, representative compilation of generated derives,
transport fault profiles and custom backend conformance. Longer campaigns
should follow those gaps and promote every discovered defect to a deterministic
regression. No finite campaign establishes SQLite-equivalent assurance.

The [PR #7 Linux helper correction](helper-controls.md#linux-executable-fixture-regression)
adds an isolated inherited-writer regression and preserves production launch
errors, supervision limits and cleanup checks. Both local xtask profiles pass
on macOS and Docker Linux. The standalone workspace/example/build-script
inventory is now implemented. R1 next requires individual reconciliation of the
expanded G queue and its compiler/delegated boundaries; all R2–R7 release gates
remain open.
The [frozen catalog qualification](decision-inventory-catalog.md#frozen-follow-up-at-bea0e71)
passes debug/release on macOS and Docker Linux, with 31 inventory tests and
seventeen detected R1 mutants per profile. Original and copied input identities,
restoration and command retirement are independently checked. All 9,749
individual G records remain explicit at that checkpoint. PR #8 head `edec275`
subsequently passes all 23 hosted checks, including native Windows inventory
contracts in both profiles, ASan and TSan. Its Windows inventory and review JSON
match the local final-head reports exactly; all 322 source/reference/Cargo pins
match the tested source. These hosted results retain their own source scope.

The next [codec arithmetic batch](decisions/codec-arithmetic-current.md)
reconciles nine current records using three named pairs, five propagation rows
and a delegated 64-bit conversion. It fixes historical-G promotion and retains
the pinned checksum-table G row as an unresolved example. The expanded queue
now has 9,740 G records (2,411 runtime / 26 driver / 7,303 tooling); the ten new
mutations and their actual platform results are recorded in that ledger.
Frozen `a255842` passes both profiles on Mac/Linux: 32 inventory tests,
341/348 core passes, 239/268 xtask passes and all 27 R1 mutants per profile.
All four campaigns' copied/restored inputs and 96 command retirements verify;
the 4,346-payload local proof passes fresh extraction and audit. PR #9 head
`2d1f81e` subsequently passes all 23 checks, including native Windows, ASan/TSan
and bounded fuzzing. Windows inventory contracts pass 31 tests per profile;
its archive digest and all 323 declared source/reference/Cargo pins verify, and
both reports match the final local reports byte-for-byte. Its tested merge tree
equals the pushed head. Those hosted results retain their own source scope;
eventual release custody remains open.
The [metadata/root-selection follow-up](decisions/codec-metadata-current.md)
reuses existing tests and adds 35 mutation controls. It gives 37 current records
explicit dispositions while retaining six B rows for partial layout guards.
The current queue is 9,703 G records (2,374 runtime / 26 driver / 7,303 tooling).
The unchanged codec file keeps the previous arithmetic bindings intact; backend
I/O and the remaining graph/cache/compiler obligations are still open. Frozen
`795ea8a` passes both profiles on Mac/Linux: 32 inventory tests, 341/348 core
passes, 239/268 xtask passes and all 62 R1 mutants per profile. Independent audits
bind 779 copied/restored files, 347 declared inputs and 207 command retirements
per campaign; the intended named test must fail for each new control. The
5,679-payload local proof passes fresh extraction and both audit replays. Changed
source, false partial-row promotion and unrelated test-failure controls reject.
Native Windows/final-head CI for this new source retain their separate gates.
PR #10 head `5c4aa6f` reaches the macOS source job's 20-minute limit after debug
finishes and before release completes. The [CI shard correction](r1-ci-shards.md)
keeps all 62 controls in both profiles, divides each Unix selection into three
disjoint jobs, and preserves the original command/job bounds. Its one new
tooling propagation record remains G: the current queue is 9,704 (2,374 runtime /
26 driver / 7,304 tooling), with 10,483 records and 4,950 blind spots. Complete
same-head shard results pass at `e5ca577` with all 27 checks green. The
[hosted audit](r1-ci-shards.md#hosted-results-at-e5ca577) confirms the full
62-control union in each profile on Linux and macOS.
The [object and recovery I/O follow-up](decisions/codec-graph-current.md) adds
35 exact dispositions and 33 mutation controls. It verifies that recovery
rejects a damaged newest root before an out-of-bounds object read, even when
the older root opens by itself. The manifest leaves 9,669 G records
(2,339 runtime / 26 driver / 7,304 tooling). VALUE/DATA decoding, descriptor
payloads, the retained catalog and cache decisions remain in the R1 queue.
Frozen `4d2e3eb` passes debug and release on macOS and Docker Linux, including
all 95 R1 controls per profile. Its local proof passes fresh extraction and
replay of the evidence audits across 13,621 payloads. The graph ledger lists
the exact scope, fingerprints and earlier rejected candidates.
The [hosted result](decisions/codec-graph-current.md#hosted-results-at-a1a95a1)
passes all 27 checks at `a1a95a1`. All seven artifact digests and both
95-control Unix unions verify.
The [COMMIT and retained catalog follow-up](decisions/codec-catalog-current.md)
covers 29 further source records. It tests an invalid next ID with zero
entries, truncation at every descriptor word and one trailing byte. The
malformed newest slot rejects, and the previous slot opens with its own
retained rows when selected independently. The 27 added mutation controls
exercise both validation and propagation. The remaining R1 queue has 9,640
G records (2,310 runtime / 26 driver / 7,304 tooling).
Frozen `89e1bb2` passes on macOS and Docker Linux in debug and release,
with 122/122 controls detected per profile. Its archive verifies all
14,689 payloads after fresh extraction and audit replay. The catalog's
hosted Unix matrix has four shards under the existing deadlines.
The [DATA directory follow-up](decisions/codec-data-current.md) maps 32
more decisions and adds 29 controls. It verifies key ordering, exact
payload length and limit failures. Each damaged newest DATA object is
rejected, and the previous slot independently opens with its retained
catalog. The queue now has 9,608 G records (2,278 runtime / 26 driver /
7,304 tooling).
Frozen `0c1969a` passes debug and release on macOS and Docker Linux, including
151/151 controls per profile. Its archive independently verifies and replays
15,817 payloads after fresh extraction. The hosted Unix matrix uses five
shards and preserves the deadlines.
PR #14's initial hosted run passed 29 of 30 engine jobs. The exact-dylib
APFS fixture failed during private-volume preparation. Its [sync refusal
regression](delivered-c-faults.md#ballast-sync-refusal-on-macos) confirms native
allocation refusal from a fresh descriptor after a ballast sync reports
`ENOSPC`. With three added tooling records, that head has 9,611 G records
(2,278 runtime / 26 driver / 7,307 tooling).
The [helper registry](helper-controls.md) explicitly accounts for the new
native APFS test. Its complete macOS audit passed 246 tests per profile
across four suites, with three registered skips. The APFS test passed in
its separate native run. The full local exact-dylib and near-cap copy,
exchange and cleanup cases passed with verified image retirement.
The [VALUE reader follow-up](decisions/codec-value-current.md) maps 30 more
decisions and adds 35 controls. The fixture checks every truncated prefix
and one trailing byte for integer, bytes, map and list payloads, plus an
unknown tag. It matches current, previous and retained rows. The queue now
has 9,581 G records (2,248 runtime / 26 driver / 7,307 tooling).
Frozen `1450e64` passes on macOS and Docker Linux with all 186 controls per
profile. The restored proof checks 17,137 payloads, both platform audits
and the same source bundle. Hosted qualification uses six Unix shards.
PR #15 at `d21e1e5` passed all 32 engine jobs and bounded fuzzing. The
hosted audit verified all 13 reconciliation archives and the full 186-case
Unix selection in each profile. [Hosted engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/44297082826).
The [named integration controls](mutations.md) enforce exact test selection
and failure attribution for 61 existing cases. Five new tooling records
keep G, leaving 9,586 G records (2,248 runtime / 26 driver / 7,312 tooling).
Frozen `a42358e` verifies all 61 exact integrations in both profiles on
macOS and Docker Linux. The restored proof replays 880 command reports
and checks 12,103 payloads.
The [encoder append batch](decisions/codec-append-current.md) reconciles 21
runtime decisions and adds 19 controls. It covers exact-cap admission,
key-prefix and body allocation, equivalent staging layouts and writes that
stop on the first error. The queue has 9,565 G records
(2,227 runtime / 26 driver / 7,312 tooling).
Frozen `906b8ed` passes all 19 new controls and the full core, xtask and
inventory suites in both profiles on macOS and Docker Linux. The restored
proof replays both audits and checks 10,476 payloads.
The [VALUE encoder batch](decisions/codec-encode-value-current.md) reconciles
33 runtime decisions. It adds 28 payload, cache and allocation controls
and one mutation for exact byte-position selection. The queue has 9,534 G
records (2,194 runtime / 26 driver / 7,314 tooling).
Frozen `cf3a5a2` passes all 29 new controls and the full core, xtask and
inventory suites in both profiles on macOS and Docker Linux. The restored
proof validates 10,826 payloads and replays both platform audits.
The [DATA encoder batch](decisions/codec-encode-data-current.md) reconciles
24 runtime decisions and adds 25 controls for cache admission, exact DATA
bytes and allocation failure. Its ledger binds the existing golden history
with reopened and retained roots. The queue has 9,510 G records
(2,170 runtime / 26 driver / 7,314 tooling) at that checkpoint.
Frozen `45e5705` passed the core, xtask and inventory suites in debug and
release on macOS and Docker Linux arm64/ext4, with all 25 DATA controls
detected per profile. The restored proof verifies 10,588 payloads and
replays the exact-source audit for both hosts.
The [COMMIT encoder batch](decisions/codec-encode-commit-current.md) reconciles
15 runtime decisions and adds 17 controls. It covers descriptor fields,
retained DATA references and cache finalization. The queue has 9,495 G
records (2,155 runtime / 26 driver / 7,314 tooling). Cache and index internals
retain their own R1 obligations.
Frozen `a09bc83` passed the core, xtask and inventory suites and detected
all 17 COMMIT controls per profile on macOS and Docker Linux arm64/ext4.
The restored proof verifies 10,402 payloads and reproduces the audit for
both hosts.

The [selected allocator batch](decisions/allocation-recovery-current.md)
moves the nested-edit, candidate, catalog, retain and release sweeps to the
selected allocator and adds a cold-reopen sweep. Core refusals preserve
the prior image, live-byte charge, current revision and retained roots.
Successful nested commits match the default allocator's exact bytes.
At `545d214`, the macOS and Docker Linux core and typed suites passed in
debug and release alongside all six new propagation controls and five
existing live-budget controls. The R1 queue is 9,916 individual gaps
(2,556 runtime / 26 driver / 7,334 tooling). The simulator and raw Rust
output failure coverage are separate follow-ups before retiring the legacy
allocation hook.

The [simulator allocator slice](decisions/simulator-allocator-current.md)
uses an independent selected allocator for simulator storage and backend
failure sweeps. The constructor, trace, write, crash, sync and reopen checks
pass on macOS and Docker Linux in both profiles.

The [Rust output slice](decisions/rust-output-allocation.md) exercises real
Global refusal in map, scan, retained ID, simulator, inspection and logical
export outputs. Observation, overlay and owned scans use selected-allocator
refusals.

The [public allocation hook retirement](decisions/public-allocation-hook-retirement.md)
migrates the remaining integration callers and the compound resource driver.
The [codec allocation tests](decisions/codec-allocator-tests.md) drive
real provider refusal across encoding, recovery, cache reuse and fresh
image creation. The [cold-open and Linux metadata tests](decisions/storage-allocator-tests.md)
exercise real refusals while checking current and retained roots,
lease cleanup, and metadata and ACL preservation.

The [unit allocator migration](decisions/unit-allocator-retirement.md)
finishes batch 2 on the stack. Tree, value and memory tests use the
provider and the synthetic counter has been removed. Both golden histories
pass on macOS and Docker Linux, and 22 allocator and encoder controls
pass in each macOS profile.

The [codec cache and index ledger](decisions/codec-cache-index-current.md)
records batch 3 on the stack. It binds 28 source decisions to directed
pairs, propagation tests, scoped execution and coupling. Both profiles
caught all 31 new controls on macOS. The 17 golden images match across
both profiles on macOS and Docker Linux.

The [transaction observation and overlay scan ledger](decisions/transaction-observation-scan-current.md)
starts batch 4 on the stack. It binds 39 source decisions and detects
all 35 named controls in both macOS profiles. The provider sweeps verify
draft usability, released scratch, and the dependency that survives after
successful observation. A separate BTreeMap checks ordered overlay rows
at capacity.

The [assignment and commit preparation ledger](decisions/transaction-assignment-commit-current.md)
records 31 more source dispositions. The assignment sweep checks which
observations survive refusal while the prior edit remains usable. The
durable sweep includes replacement and deletion and preserves both roots
before publication. Both macOS profiles detected 30 new controls and three
existing controls.

The [persistent tree ledger](decisions/tree-current.md) records all 72
tree decisions, with 71 fewer open runtime records. The sweeps cover
collision insertion and replacement, removal, binary row budgets, and
list growth and clearing under provider refusal. Both macOS profiles
detected all 49 named controls.

The [owned value ledger](decisions/value-current.md) covers all 81 value
decisions. A copying model checks completed nested edits, and the refusal
sweep preserves the source values and live charges. Both macOS profiles
detected all 52 controls after the removal and error fixtures were
strengthened.

The [transaction write-charge bound](decisions/write-charge-current.md)
removes the last recorded batch 4 residual. A saturated write subtotal
exceeds every valid transaction cap and is rejected before allocating
write storage. Both macOS profiles detected 32 controls, including the
two sum boundaries and the upper cap guard. Batch 5 starts with ByteStore
transfer progress and publication barriers.

The [ByteStore and publication ledger](decisions/bytestore-publication-current.md)
starts batch 5 with 20 more exact source dispositions. It records which
revision reopens at each simulated publication failure and checks the
retained rows throughout. Debug and release pass on macOS and Docker Linux
at `e8d76f1`. Both macOS profiles detect all 27 selected controls.
The queue has 9,628 open records (2,258 runtime / 26 driver / 7,344 tooling).

The [creation and reopen ledger](decisions/storage-creation-reopen-current.md)
maps 15 more source records at `de38aac`. It checks which initialization
failures leave no usable image, and which stabilization failures reopen
revision 3 or 4 with revision 2 still retained. Both profiles pass on
macOS and Docker Linux. Both macOS profiles detect all 24 selected
controls. The queue has 9,613 open records (2,243 runtime / 26 driver /
7,344 tooling).

The [compact-copy and headroom ledger](decisions/compact-copy-current.md)
adds 21 exact dispositions at `fa87e4b`. The sweep faults every destination
callback and checks source bytes, lease release, and exact bytes and retained
rows when a destination reopens. Debug and release pass on macOS and Docker
Linux. Both macOS profiles detect all 22 selected controls. The queue has
9,592 open records (2,222 runtime / 26 driver / 7,344 tooling).

The [native replacement ledger](decisions/native-replacement-current.md)
maps 18 more runtime records at `23eb940`. It checks which inode remains
canonical at each before/after failure, when the old scratch file is
removed, and which names survive each simulated persistence choice.
Both profiles pass on macOS and Docker Linux. Both macOS profiles detect
all 21 selected controls. The deeper native adapter decisions remain
in batch 5, and follower durability has its own checks in batch 9.
The queue has 9,574 open records (2,204 runtime / 26 driver / 7,344 tooling).

The [Unix writer lease ledger](decisions/unix-leases-current.md) records a
macOS bug reproduced by the Linux duplicate-descriptor fixture. The adapter
now unlocks before closing, and the regression passes on both platforms.
The stale-path check releases the rejected inode while the original adapter
is still alive. Both macOS profiles detect all 22 controls at `15b2993`.
The queue has 9,548 open records (2,178 runtime / 26 driver / 7,344 tooling).

The [Unix pathname ledger](decisions/unix-path-admission-current.md) maps
19 more source records at `c28cad3`. Both platforms pass the same refusal
sweep for parent and leaf allocation during create and reopen. Native failures
preserve the operation and errno, and both macOS profiles detect all 20
selected controls. The queue has 9,529 open records (2,159 runtime /
26 driver / 7,344 tooling).

The [Unix sync ledger](decisions/unix-sync-current.md) maps nine additional
records at `a1b2dd5`. A failure at any creation barrier preserves its error
and makes the adapter repeat all three barriers on retry. The compaction
trace distinguishes source and target length, read, write and sync. Both
profiles pass on macOS and Docker Linux, and both macOS profiles detect
all 13 selected controls. The queue has 9,520 open records (2,150 runtime /
26 driver / 7,344 tooling).

The [macOS primitive ledger](decisions/macos-primitives-current.md) maps
all six records at `67c91b2`. Actual file sync, exchange and metadata copy
exercise success and native refusal. Both macOS profiles detect all 12
native controls. The Unix controller selects host-specific cases before
sharding. Its macOS and Linux lists agree on the 620 shared R1 names.
The queue has 9,513 open records (2,144 runtime / 26 driver / 7,343 tooling).

The [Linux primitive ledger](decisions/linux-primitives-current.md) maps
24 of the 40 Linux adapter records at `355447a`. It records real flock,
sync and exchange outcomes, bounded entropy and metadata reads, and
successful ext4 metadata retry after all three selected allocation refusals.
Both Linux profiles detect all 31 selected controls. The native fixtures
also pass under UID 1000 on ext4. The queue has 9,489 open records
(2,120 runtime / 26 driver / 7,343 tooling).

The [Linux metadata ledger](decisions/linux-metadata-current.md) adds
16 dispositions and rebinds the earlier 24 on `6d3d308`. The adapter
rejects malformed attribute lists before issuing native attribute
mutations. The fixtures exercise metadata read refusal, independent
ownership and mode checks, and native EBADF for each mutating syscall.
Both Linux profiles detect all 24 selected controls. The queue has
9,474 open records (2,105 runtime / 26 driver / 7,343 tooling).
Deployed-device persistence remains open.

The [Windows pathname ledger](decisions/windows-paths-current.md) records
27 helper dispositions at `a28cca6`, including three partial let-chain
records. The adapter rejects over-cap normalized and assembled UTF-16
paths before growth. The shared path tests pass on macOS and Docker Linux
in both profiles, and macOS detects all 30 controls per profile. Windows
cross-target Clippy passes. Native Win32 execution and the intended NTFS
deployment remain separate gates. The queue has 9,453 open records
(2,084 runtime / 26 driver / 7,343 tooling).

The [Unix scratch and positioned I/O ledger](decisions/unix-scratch-io-current.md)
records five new dispositions at `d31aba8`. Scratch names use one selected
allocation before entropy. Native fixtures check exclusive-create
collision, unlink, short reads, EOF, offsets and read-only write refusal.
Both profiles on macOS and Docker Linux pass storage, recovery and
golden-image tests and detect all 12 named controls. The queue has 9,447
open records (2,078 runtime / 26 driver / 7,343 tooling).

The [Linux architecture admission ledger](decisions/linux-architecture-current.md)
records both file adapter guards at `dbf19a5`. Native AArch64 admits file
operations. Emulated RISC-V rejects them before path admission and can commit
and reopen through a portable ByteStore. Both profiles detect both guard
mutations on both targets. The queue has 9,445 open records
(2,076 runtime / 26 driver / 7,343 tooling).

The [Unix descriptor ledger](decisions/unix-descriptors-current.md) qualifies
eleven real EMFILE outcomes at `49c64fd` on macOS and Docker Linux. Each
case preserves the canonical inode, current and retained images, and
available descriptor count. A same-process retry matches the simulator
reference bytes after freeing handles. Linux repeats both profiles as UID
and GID 1000. Six propagation dispositions leave 9,439 open records
(2,070 runtime / 26 driver / 7,343 tooling).

The [Unix metadata ledger](decisions/unix-metadata-reads-current.md) binds
eight new propagation dispositions at `0e22413`. A shared metadata query
preserves retry and diagnostics. Scripted read failures exercise open and
claim lease release, source link-count validation, and each of the four
final name checks. Complete scratch custody, exact current and retained
reopen, and retry to reference bytes pass in both profiles on macOS and
Docker Linux. Kernel metadata errors remain a deployment evidence gate.
The queue has 9,431 open records (2,062 runtime / 26 driver / 7,343 tooling).

The [Unix file clone ledger](decisions/unix-clone-failures-current.md) records
real EMFILE at both compaction file clones at `309ceae`. Both profiles on
macOS and Docker Linux preserve the canonical inode, bytes and exact
current and retained roots, then retry to the simulator reference image.
Linux repeats both profiles as UID and GID 1000. The nine named controls
cover the new clone paths and the earlier descriptor fixtures. Two new
propagation dispositions leave 9,429 open records
(2,060 runtime / 26 driver / 7,343 tooling).

The [Windows admission ledger](decisions/windows-admission-current.md)
qualifies the shared fixed-drive and NTFS checks, directory and leaf
attributes, and create/write mode selection at `438b6cb`. Both profiles
on macOS and Docker Linux detect all 14 controls. Windows cross-target
Clippy passes. The Win32 entry points and deployment still require native
evidence. The queue has 9,419 open records
(2,050 runtime / 26 driver / 7,343 tooling).

The [Windows handle ledger](decisions/windows-handle-io-current.md) qualifies
the shared lease transitions, I/O dispatch, and error mapping at
`34cb30c`. Both profiles pass the selected engine and storage suites on
macOS and Docker Linux and detect all 13 controls. After release build
deadlines, exact-source replays qualified the affected optimized cases.
Miri on macOS verifies the isolated handle-lifetime fixture. The added
read-only lease and reopen fixture cross-compiles for Windows and retains
its native execution gate. The queue has 9,411 open records
(2,042 runtime / 26 driver / 7,343 tooling).

The [Windows file identity ledger](decisions/windows-rng-results-current.md)
qualifies the shared RNG return handling at `a1e36bf`. Both profiles detect
all four controls on macOS and Docker Linux. The native Windows runner
uses the same two controls and preserves their exact failure assertions.
Native execution remains queued. The queue has 9,408 open records
(2,039 runtime / 26 driver / 7,343 tooling).

The [Windows file open ledger](decisions/windows-open-results-current.md)
qualifies the invalid-handle decision and raw operation diagnostics at
`9dc1e6a`. Both profiles pass the selected suites and detect both controls
on macOS and Docker Linux. The native regression checks missing paths,
an existing file and a held lease, then reopens the current and retained
roots. It cross-compiles for Windows and awaits native execution. The
queue has 9,407 open records (2,038 runtime / 26 driver / 7,343 tooling).

Batch 6 starts with [FFI handle accounting](decisions/ffi-handle-accounting-current.md)
at `be140f5`. Debug and release Rust and shared-library C checks pass on
macOS and Docker Linux. Miri verifies the real allocation-refusal path
with strict provenance. Both hosts catch all three source controls and
both Loom controls. Two runtime propagation gaps close and eight new
tooling records remain open. The queue has 9,413 open records (2,036
runtime / 26 driver / 7,351 tooling). Exact delivered consumers,
additional export decisions and the remainder of batch 6 stay open.

The [FFI boundary ledger](decisions/ffi-boundaries-current.md) adds explicit
controls for input, output, options, path bytes and panic status at
`9f5d81f`. Both profiles on macOS and Docker Linux catch all 23 controls.
The packaged C/C++/Odin consumers and dynamic ABI smoke pass before
and after relocation on both hosts. Native Windows UTF-8
propagation, generated export decisions and remaining delivered profiles stay open.
The queue has 9,391 open records (2,014 runtime / 26 driver / 7,351 tooling).

The [generated C export ledger](decisions/ffi-generated-exports-current.md)
records ten named mutants at `280754c` and the differing revisions for
records and whole-database validation. The private C and C++ packages
verify allocator context lifetime, four open refusals and snapshot retry
through the exact shared libraries. The Rust, C and Odin 134-cell traces
match on macOS and Docker Linux.

The [C file-factory ledger](decisions/ffi-file-factories-current.md)
records four compiled export controls at `c4c0bd4`. Packaged C and C++
consumers sweep 21 create and 43 reopen refusals on macOS and Docker
Linux, preserving exact bytes and both roots through failed reopen.
Native Windows and the remaining generated paths stay open. The queue
has 9,396 open records (2,014 runtime / 26 driver / 7,356 tooling).

The [foreign allocator ledger](decisions/foreign-allocator-current.md) records
callback descriptor and context pairs, plus zero-byte layout dispatch at
`9822b4c`. Debug and release detect all eight controls on macOS and Docker
Linux. Miri passes the eight portable allocator fixtures with strict
provenance. The queue has 9,387 open records (2,005 runtime / 26 driver /
7,356 tooling). Native Windows execution and the remaining provider ownership
decisions stay open.

The [provider ownership ledger](decisions/provider-ownership-current.md)
records the race to release the selected provider, its reference threshold
and shared or boxed allocation refusal at `ab467f8`. Debug and release detect
all nine selected controls on macOS and Docker Linux. The bounded Loom model
verifies the final owner's memory visibility on both hosts and catches a
Relaxed decrement. The queue has 9,376 open records (1,993 runtime /
26 driver / 7,357 tooling). The new model dispatch and native Windows
execution remain open.

The [C transaction and snapshot ledger](decisions/ffi-transaction-reads-current.md)
records six generated exports at `e34a9c2`. A committed deletion advances to
revision 3 while the captured revision 2 still returns the seeded row. An
allocation refusal while acquiring a scan value clears the output and leaves
the scan and its row usable. The C11 and C++17 consumers pass with the exact
relocated packages on macOS and Docker Linux. Native Windows remains open.
The six macro invocations retain their inventory boundaries.

The [typed unique-claim ledger](decisions/typed-unique-claims-current.md)
records eleven controls at `29f4f54` and verifies the current and retained
indexes through replacement, allocation refusal and reopen. macOS and Docker
Linux pass in debug and release. Compiler condition counts record both outcomes
of six guards within named model instantiations. The queue has 9,365 open
records (1,982 runtime / 26 driver / 7,357 tooling). Other typed paths and
native Windows execution remain open.

The [typed index allocator follow-up](decisions/typed-index-allocator-current.md)
fixes eight observed Global requests in a consistency check with a selected
allocator. Check and repair pass with zero Global requests at `2ea387d`, and
the retained view preserves the earlier index state. Both local hosts pass
the typed and selected core suites in debug and release and detect all seven
controls. Miri passes the index allocator and snapshot iterator fixtures.
Live-byte accounting includes the held scan keys. Native Windows remains open.

The [typed migration recovery matrix](decisions/typed-migration-recovery-current.md)
records 62 simulated failures at `7fcd992`. Reopen and retry preserve a complete
old or new migration batch, including its progress row, unique claims and
retained schema. Both local hosts pass debug and release and detect all thirteen
controls. The queue has 9,352 open records (1,969 runtime / 26 driver / 7,357
tooling). Native Windows execution and release-version qualification remain open.

The [derive admission ledger](decisions/derive-admission-current.md) binds the
first `Model`, `Record` and `Resolution` expansion controls, golden generated
schema and existing CRDT wire and sync oracles. Both local hosts pass debug and
release and detect fourteen controls at `e40727b`, including two earlier scan
controls. The portable command fixture also completes 1,040 release suites
under concurrent Linux launch stress. The queue has 9,340 open records
(1,957 runtime / 26 driver / 7,357 tooling). Native Windows execution and
the other generated targets remain open.

The [hosted R1 shard ledger](r1-ci-shards.md) records Linux cancellations
at 20 minutes and the integration shard that reached 60 minutes with passing
mutation reports in both profiles. Unix jobs now have 90 minutes to run the
expanded controls and upload evidence. Hosted verification remains open.

The [snapshot acknowledgment ledger](decisions/snapshot-ack-current.md)
connects 16 controls to exact reopened receipts and sender admission at
`1cf3014`. A failed Ready flush reopens revision 3 and a failed terminal
flush reopens revision 4. Both preserve retained revision 2. Debug and release
pass on macOS and Docker Linux, and Miri passes the flush fixture. The queue
has 9,332 open records (1,949 runtime / 26 driver / 7,357 tooling). Native
Windows and delivered transport fault qualification remain open.

The [snapshot capture ledger](decisions/snapshot-capture-current.md) checks
43 destination faults during live capture and 18 read faults during reopen at
`729d3ba`. It verifies exact bytes and current and retained roots after retry,
and preserves the sender's earlier verified bound and follower receipt on
failure. The queue has 9,310 open records (1,927 runtime / 26 driver / 7,357
tooling). Native Windows and deployed transport and device cases remain open.

The [snapshot sender ledger](decisions/snapshot-sender-current.md) verifies
poll, initial and terminal reply failures, progress preservation, quiescent
capture and native saved-image reopen at `d5e06b2`. All explicit source
records under `src/replication/` now have scoped dispositions. The inventory
has 9,284 open records (1,901 runtime / 26 driver / 7,357 tooling). Native
Windows and application transport and deployment evidence remain open.

The [CRDT admission ledger](decisions/crdt-admission-current.md) verifies
actor and policy rejections in both sync roles at `50086ab`. The current row
at revision 4 and the retained row at revision 2 survive reopen. A valid peer
advances to revision 5, and repeated sync returns the same receipt without a
commit.

The [register causality ledger](decisions/crdt-causality-current.md) checks
exact wire bytes at 5,461 bounded event prefixes, distinguishes genuine
retirements from unsupported histories, and verifies minimum and maximum
resolution at sequence exhaustion. An edit by a resolver for the other actor
emits no receipt and preserves the current and retained rows. The inventory
still has 9,284 open records. Native Windows and deployed peer qualification
remain open.

The [coordinator and client-journal batch](decisions/coordinator-service-current.md)
groups admission, dispatch, receipt replay and journal recovery in one PR.
The replay case preserves current revision 6, retained revision 4 and the
durable image. All 32 named controls pass in debug and release on macOS and
Docker Linux. The R1 queue is 9,262 records (1,877 runtime / 26 driver /
7,359 tooling). Hosted Windows passed the debug and release suites, and
Windows and Linux both passed the packaged pending-restore replay after
download. The subsequent native Windows mutation campaign passed. Deployed
operator qualification remains open. Subsequent work follows the
[grouped roadmap](production-pr-roadmap.md#stack-order) through candidate freeze.

The [compound recovery batch](decisions/compound-recovery-current.md) exercises
selected-allocator refusal and competing disk faults, plus bounded-memory
reopen under repeated simulated crashes. The corrected oracle passes 44,040
macOS ASan executions. Broader backend schedules and physical device
qualification remain open.

All R1 and R2–R7 completion gates above remain open.

## Deployment and owner gates

- [ ] Select exact supported OS/architecture/filesystem/device/feature profiles,
  support window and API/ABI/format/wire stability promises.
- [ ] Accept the workload, memory, latency, recovery and replication budgets
  from R3, including transfer size/rate and maintenance quiescence.
- [ ] Accept coordinator slot assignment, client journaling/receipt retirement,
  stale-restore policy, fixed CRDT roster/policy migration and raw reserved-row
  ownership rules.
- [x] Calibrate the Windows write-through harness against a lost acknowledged
  commit and damage confined to a retained snapshot. Native Windows CI passed
  the [external-ledger calibration](windows-power-cut.md). A physical power
  cut is outside the selected Windows qualification scope.
- [ ] For any deployment that promises survival of physical power loss, qualify
  its actual device, cache settings and flush behavior before making that claim.
- [ ] Approve support/security response commitments, license/notice review,
  proof custody and the final release checklist.

Gossip/discovery, dynamic actor rosters, automatic follower promotion/fencing,
remote coordinator authorization/HA, encryption, online maintenance and larger
image limits are conditional future profiles. Decide their requirements before
adding them to the release scope. The intended distributed release currently
includes passive snapshots, fixed two-actor CRDT peers and the coordinator.

All 21 Cargo manifests remain `publish = false`. Crates.io publication is not
authorized. Project naming and publication can be decided independently later.

The [accelerated month at 5f49a59](monthly-workload.md#recovery-checkpoint-at-5f49a59)
adds three same-source workload runs to R3, including Docker Linux/ext4 with
a macOS client. The supported deployment and its sustained soak remain open.

The [600-second native soaks at 5f49a59](soak.md#workload-checkpoint-at-5f49a59)
verified 701 macOS and 3,202 Docker Linux rounds through backup and restore.
The month report now includes per-peer commit and reopen tails. Qualification
on the intended deployment, owner-approved budgets and off-machine proof
custody remain open.

The [Windows coordinator campaign](mutations.md#windows-coordinator-campaign)
now selects the same 32 cases as the Unix controller. Its source pins and
per-case assertion diagnostics passed native Windows debug and release.
Independent review verified all 128 outcomes and saved test binaries. The reconciled inventory includes
10,627 source records across 222 files after the workload and controller
changes.

The [49ddab5 delivery checkpoint](delivery-checkpoint-49ddab5.md) verified
all 16 private packages, three benchmark runs and the 22-target fuzz
campaign against one source. The fuzz archive restored its empty failure
directories and passed offline verification. R7 still requires a final
approved source and off-machine proof custody.

The [follower decoder error pairs](decisions/replica-decode-current.md)
at `243bb55` passed on arm64 macOS and Docker Linux in debug and release.
Both mutants failed the designated test in every campaign. The four campaigns
produced 44 command reports. The local proof SHA-256 is
`1136ed15fded883e479f2f694a3bc78d7891c8e1e7e3bc8b2691069f30926fa8`.
Reconciliation leaves 1,875 runtime, 26 driver and 7,384 tooling gaps.

For the Unix descriptor controls, a child libtest failure now appears as
indented diagnostic text inside the parent's result. The original source
and target duplicate failures on hosted Linux both showed the expected
`Busy` versus `Io` assertion. At `e8066ab` all six descriptor controls
passed in debug and release on arm64 macOS and Docker Linux under the
unchanged strict transcript verifier.

The [hosted fuzz campaign](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45604498847)
tested merge commit `4a37229e1b3be3835e79a346dc325df9357a0c3e`.
The downloaded ZIP matched GitHub's SHA-256
`81f7984f935fe13b73c676b6aeeddcf38f0a1df1342f3c91cc56ae2749a3441a`.
Replaying its tar archive against that commit verified all 22 targets and
20,918 completed executions. As a negative control, replaying the earlier
loose-file download against its own commit failed at the missing
`open_image_bytes/artifacts` directory. This qualifies restoration of
this bounded CI campaign. The final release still needs same-source fuzz evidence.

The [64-root matched SQLite workload](sqlite-baseline.md#sixty-four-retained-roots-on-macos-and-linux)
passed all current and retained byte checks across three rounds per engine
on both macOS/APFS and Docker Linux/ext4 at `49ddab5`. R3 still needs
deployment-device measurements, concurrency and agreed service budgets.

### Retain admission and counter exhaustion

Four R1 controls at `0697196` reuse three existing tests of
`Database::retain_snapshot`.

| Decision | Admitted input | Rejected input | Named mutation |
| --- | --- | --- | --- |
| Snapshot belongs to this database | A local snapshot receives ID 1 | A snapshot from another database returns `ForeignStore` before ID 1 is assigned | Invert pointer equality |
| Retained catalog has space | Entry 64 receives ID 64 | Attempting entry 65 returns `Limit` and leaves the revision unchanged. Reopen sees 64 entries. Releasing one allows ID 65. | Reject when 63 slots are occupied |
| Publication revision can advance | Revision advances from `u64::MAX - 1` to `u64::MAX` | The next retain returns `Exhausted` and preserves revision, IDs and live-byte usage | Substitute `Limit` on revision overflow |
| Next retention ID has a successor | The final assignable ID is `u64::MAX - 1` | The next retain returns `Exhausted` and preserves the revision and last assigned ID | Substitute `Limit` on ID overflow |

The owner and capacity pairs use the simulated durable store. The two
overflow pairs use in-memory state initialized immediately below each
boundary. The latter exercise error propagation at the retain caller.

All four original controls passed and all four mutations failed the designated
test in debug and release on arm64 macOS and Docker Linux. The four campaigns
retain 76 command reports in `retain-admission-0697196.tar.gz`, SHA-256
`87d5e11d55b4312dcf68fdeaab6d77178a02cc6243c25130ff8db677de0d8093`.
Reconcile with `cargo xtask mutations --case r1-retain-admission- --toolchain
1.100.0 --output "$OUTPUT"` and repeat with `--release` and a fresh output.
The inventory now has 1,871 runtime, 26 driver and 7,388 tooling gaps.

### Retention publication errors and retry

At `61bb3ed`, the retention fault test retries both a retain and a release
on the same writer immediately after each injected publication I/O failure.
Both calls must report `RecoveryRequired`, the simulator operation count
must stay unchanged, and a held snapshot must still read its historical row.
The test then crashes and reopens the database under each existing
persistence schedule and verifies the recovered catalog, current value and
each retained value.

| Caller boundary | Successful path | Error path and expected observation |
| --- | --- | --- |
| Storage guard in `lock_writer`, then writer lock in `publication_state` | Healthy storage admits the writer | Recovery-required storage rejects entry before another byte-store operation |
| Publication state in each of retain and release | A healthy operation can publish | Both calls propagate `RecoveryRequired` on the same poisoned writer |
| Head allocation in each operation | The new catalog survives reopen | Allocator refusal returns `OutOfMemory`; the old revision, catalog, bytes and live allocations are preserved |
| Publish in each operation | The new catalog becomes visible | Simulated I/O failure propagates `Io` or `OutcomeUnknown`; a definite failure reopens the old catalog |
| Release lookup | An existing ID can be released | Releasing the absent ID after reopen returns `NotFound` |
| Release revision increment | Publication can reach the maximum revision | The next release reports `Exhausted` and leaves the catalog unchanged |

On arm64 macOS and Docker Linux, debug and release accepted the original
source and caught every one of the ten mutations. All four campaigns
verified process cleanup. The 152 command reports and their transcripts
are retained in `retention-flow-61bb3ed.tar.gz`, SHA-256
`c1a31dc4f9d6fe95f437ca1df004c39caf04e57ce5dc177bcc9135ad31305d42`.
The reconciled inventory has 1,861 runtime, 26 driver and 7,388 tooling gaps.

### Native Windows coordinator evidence

The [hosted Windows coordinator job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45604499033/artifacts/15017677903)
at test merge `4a37229e1b3be3835e79a346dc325df9357a0c3e` ran all 32 coordinator controls in debug and release. The downloaded
ZIP matched GitHub's SHA-256
`3ed68b8ab235b30a04d5d3fab88d60ef0e482b15470560c29dc19044a80e727e`.
Review matched 863 tracked files, original and mutated source, executable
and transcript hashes, exact assertion text and cleanup for all 128 test
outcomes. This Windows run covers the coordinator controls only.

### Reading a retained catalog under allocator refusal

The catalog-read fixture at `12f6b81` opens a durable database with one
historical root and a different current value. It refuses every request
to the database allocator while exercising these cases.

| Call | Observed result |
| --- | --- |
| Look up missing ID 2 | `NotFound` |
| Look up retained ID 1 | The snapshot reads the historical value |
| List IDs while the selected allocator refuses the catalog buffer | `OutOfMemory`, propagated through both the buffer reservation and public listing call |
| List IDs after clearing the refusal | The caller receives exactly ID 1 |

The fixture observes one refused allocation across the three calls under
refusal, unchanged live bytes, revision and durable image, and zero additional
byte-store operations through the successful retry. After close the custom
allocator has no outstanding allocations. A fresh open reads the original
catalog and current value. The allocation failure covers the engine's
catalog buffer. Conversion into the caller-owned Rust vector occurs later.

All three named controls caught their designated mutation in debug and
release on arm64 macOS and Docker Linux. Review confirmed the exact
`NotFound` and `OutOfMemory` assertion diagnostics and process cleanup.
The 56 command reports and transcripts are in `catalog-read-12f6b81.tar.gz`,
SHA-256 `fbc15318013ee037a451f9382bf2218637c08fe38c8ac4b0d888e294594db78c`.
Reconciliation leaves 1,858 runtime, 26 driver and 7,388 tooling gaps.

### Hosted package artifacts at the PR #82 test merge

Both hosted x64 delivery jobs used Rust 1.100.0 and clean source
`4a37229e1b3be3835e79a346dc325df9357a0c3e`. A fresh download and
extraction matched the GitHub archive digest and every file in each
job's recorded artifact inventory.

| Download | SHA-256 | Files checked |
| --- | --- | ---: |
| [Linux x64](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45604499033/artifacts/15019070168) | `c6733c662d8659e0e1e1f40503ce5ca87936ad34444456d0f2fe118df1194330` | 4,034 |
| [Windows x64](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45604499033/artifacts/15018521638) | `dbd2ca096c5d3484d6b6b704c6bf8ed63863134b30b2dfc340e933b8a20fdabd` | 2,287 |

The combined, base, CRDT-only and replication-only packages on each
platform contained 60, 5, 16 and 23 files respectively under
`notices/`. Their relative paths and contents matched the corresponding
[previously reviewed packages](locked-dependency-review-afffd2d.md),
including the inventories themselves. The local proof retains both ZIPs,
the complete tested Git bundle and the hosted fuzz ZIP for the same merge.

### macOS compatibility at the PR #82 test merge

Three native arm64 macOS/APFS compatibility runs built both endpoint
consumers from their original lockfiles with Rust 1.100.0. The current
endpoint in every pair was `4a37229e1b3be3835e79a346dc325df9357a0c3e`.

| Profile | Historical endpoint | Verified behavior |
| --- | --- | --- |
| Storage | `a7dc343` | Each reader opened both writers' images at revision 4 with retained revision 2. Reading and rejecting an unsupported format preserved the respective image bytes. |
| Snapshot | `dcd2402` | Each sender shipped revision 4 to the opposite follower, which reopened with retained revision 2 and repeated the durable receipt. The primary independently reached revision 5. |
| Typed | `1ca5e5a` | A staged migration exited before committing. Reopen preserved the original bytes. The historical client preserved unknown fields on edit, and rollback from the pre-upgrade backup allowed historical writes without changing the upgraded database. |

The three reports passed, with 86 command records. Review independently
rehashed the six consumer binaries, six identity probes, six original
lockfile copies and all 305 recorded artifact entries. The local proof
`delivery-4a37229/compat-macos.tar.gz` has SHA-256
`b95d620afaa9819c6b0867e583136a3c158348b9eeffd08df6d3312ed999cec8`.
R4 still requires an agreed support window and its release endpoints.

### Restored four-platform delivery at 4a37229

The arm64 macOS/APFS and Docker Linux/ext4 delivery runs completed at
the same PR #82 test merge as the hosted x64 packages. All four lanes
passed their Rust 1.100.0 debug/release workspace checks and delivered
consumer traces. The local Linux setup initially lacked the linker driver
for Odin. The successful run used the image with Clang, an ext4 build and
runtime directory, and networking disabled.

A fresh extraction verified all 16 packages together with three 17-case
macOS benchmark samples and all 22 targets in the hosted fuzz archive.
The newly restored arm64 inventories contained 4,039 files on macOS and
4,042 on Linux. Across the full matrix a separate audit checked 132
dependency entries and matched all 272 recorded package notice files to
their sources.

An offline Linux container then checked the saved input hashes, cloned
the saved Git bundle, rebuilt the verifier, extracted the four package
lanes, benchmark and fuzz evidence, and reproduced the macOS report.
Only the verifier executable hash differed. The [checkpoint checksums](delivery-checkpoint-4a37229.sha256)
identify the raw archives, notice audit and both verification receipts.
The restore ran on the development host. Off-machine custody, deployment
acceptance and final release qualification remain open.

The same three historical endpoints also passed against `4a37229` on
arm64 Linux/ext4 in a network-disabled container. After extraction on
macOS, the review checked the Linux consumer binaries, identity probes,
original lockfiles and all 305 artifact entries. Each pair used the same
source archives, fixture and original lockfile hashes on both platforms.
The Linux report contains 30 storage, 24 snapshot and 32 typed command
records. The [checksum manifest](delivery-checkpoint-4a37229.sha256)
includes the Linux compatibility archive.

The release workflow now qualifies the selected checkout against these
historical endpoints on macOS, Linux and Windows during manual and tag
runs. The exact workflow shell step passed all three profiles in a fresh
shallow macOS checkout, including retrieval of the historical objects.
Actionlint 1.7.12 passed. The new hosted release job still needs its first
execution, including native Windows.

### Distributed CLI upgrades at 4a37229

Native macOS arm64 and Docker Linux arm64 on ext4 passed both CLI upgrade
profiles against candidate `4a37229`.

- Snapshot replication from `315068f` produced durable follower receipts for
  revisions 3, 4 and 5 and preserved retained revision 2. With an incorrect
  certificate pin, local capture reached 4 while the follower stayed at 3
  with identical files. Repeat polling also left its files unchanged.
- Study peers from `fb80989` converged before upgrade. During a mixed-version
  sync, protocol negotiation failed with zero acknowledgments and preserved
  local commits. After both peers upgraded, they converged on total 36, goal
  80, limit 20 and lessons 1–4. Both retained roots survived. Repeating sync
  and restarting added no commit. Controller `9554b4c` qualified the
  test-only module addition using actual release build dependencies. The
  earlier controller stopped before launching the peers.
- Fresh extraction verified 205 snapshot artifact hashes and 45 Study
  artifact hashes per platform, the three exported snapshot digests, both
  Study dependency files and the absence of private key files. The
  [checksum manifest](delivery-checkpoint-4a37229.sha256) identifies both
  archives and the controller source bundle.

The five-profile release workflow shell step also passed in a fresh shallow
macOS checkout at `9554b4c`. Hosted release execution and native Windows
results for the selected endpoints remain open.

### Windows delivered DLL traces at 4a37229

Two Windows x64 builds of the same source produced distinct DLL bytes.
Each trace matched its own original package manifest, DLL and loaded-module
attestations. The release-matrix package (DLL SHA-256 beginning
`d45cc978`) passed 30 cases across C, C++ and Odin. The private package
from PR #82 run 45604499033 (`1596fd13`) passed 20 across C and C++.
For each consumer, all 134 full-trace lines matched the frozen source
oracle byte for byte. All five success cases matched expected output and
reported the same process and DLL before and after execution. Each of
the five rejection cases exited unsuccessfully without trace output or
a completion attestation. Post-download verification rehashed all 1,129
release trace entries and all 170 PR trace entries. The
[archive manifest](delivery-checkpoint-4a37229.sha256) pins both package
and trace downloads. These are native ABI results for this checkpoint.
The Windows distributed CLI upgrade gate remains open.

A checkout control for the five-profile candidate workflow reproduced a
different fixture digest with Git automatic CRLF conversion enabled. The
same setting changed every historical lock during the independent prefetch
step. With the Windows checkout setting applied, the Study fixture matched
its committed blob. With the archive settings applied, all five locks
matched their historical blobs, even when the surrounding Git configuration
still requested CRLF conversion. The workflow checks those lock identities
before fetching dependencies. Actionlint 1.7.12 passed. This control ran
on macOS and covers Git byte conversion only.

### Five-profile compatibility workflow at 63eed2c

The exact release shell step passed all five profiles on native macOS arm64
and Docker Linux arm64/ext4. Both began from shallow checkouts. A local Git
mirror supplied the historical objects and cached registry dependencies
supplied Cargo. Linux ran without network access. All ten profile runs used
candidate `63eed2c` and their configured historical endpoints. Fresh archive
reads verified 555 declared files on each host (102 storage, 96 snapshot,
107 typed, 205 snapshot CLI, 45 Study CLI), the worker receipt, and all
three exported snapshot digests. Both archives contain the same historical
and candidate source tar hashes and exclude private keys. The source
bundle, exact workflow step, logs and filtered archives are pinned in the
[compatibility manifest](candidate-compatibility-63eed2c.sha256). Hosted
release and native Windows qualification remain open for this revision.

### Release fuzz workflow and stable replay

Previously only the weekly schedule selected the extended ASan campaign.
Manual qualification runs and tags now request 100,000 executions or 120
seconds per target, whichever bound is reached first. They use the pinned
`nightly-2026-11-12` compiler. Weekly runs retain rolling nightly at the same
bounds. Pull requests and ordinary main pushes retain 1,000 executions or
20 seconds per target. Extended jobs have a 90-minute outer timeout and
replay the stable library tests in both debug and release. Each replay
retains Cargo's transcript in the workflow artifact.

At source `4a37229` the workflow replay step passed all 33 tests in each
profile on native macOS arm64 using Rust 1.100.0. The
[checkpoint manifest](delivery-checkpoint-4a37229.sha256) pins both logs.
An invocation check confirmed all three toolchain/budget combinations and
verified that an injected nonzero status from either replay fails the shell
step despite transcript capture. Actionlint 1.7.12 passed. Hosted extended
qualification requires its own restored campaign receipt.

### Hosted sanitizer and atomic model results at 4a37229

PR #82 run 45604499033 built the same merge revision as the four-platform
package checkpoint. Across its four diagnostic campaigns, the downloaded
archives matched GitHub's digests. All 363 recorded source hashes in each
campaign matched the frozen checkout. All 41 command records matched the
saved process reports and output lengths and verified process cleanup.

| Campaign | Observed result |
|---|---|
| Linux workspace ASan | 937 passed, 8 ignored across 65 test summaries |
| macOS workspace TSan | 893 passed, 8 ignored across 65 test summaries. Both deliberate races emitted a TSan data-race report and exited by SIGABRT. The errno reuse control succeeded. |
| Linux C/Rust ASan | All three memory, thread and file consumers succeeded. Both invalid calibration cases reported a heap-buffer overflow and exited 86. Both valid controls succeeded. |
| Bounded atomic models | All three baselines succeeded. All five broken variants exited 101 with the required assertion text. |

The [checkpoint manifest](delivery-checkpoint-4a37229.sha256) pins the three
downloaded archives. These results cover instrumented builds. The exact
delivered libraries have their separate consumer traces.

### R1 snapshot get, scan and count at 61a154a

The existing `snapshot_collection_and_key_errors_have_valid_controls`
test supplies the following pairs using one database and one snapshot.

| Decision or propagation | Successful input | Rejected input |
|---|---|---|
| Shared key length guard and snapshot get propagation | Empty key at the configured zero-byte limit returns absence | One byte exceeds the limit and returns `Limit` |
| Collection ownership for get, scan and count | Local collection passes ownership validation | The same numeric ID from another database returns `ForeignStore` |
| Collection lookup for get, scan and count | Existing empty collection returns absence, empty rows or zero | Missing ID in the same database returns `NotFound` |

Eight named mutations change the key boundary or substitute an incorrect
error at one of the seven propagation sites. The named test caught all eight
in debug and release on native macOS arm64 and Docker Linux arm64. Fresh
extraction verified the source bindings, test diagnostics and process
cleanup for 116 command receipts. The macOS archive SHA-256 is
`f7be44f868693b1bbacb6c11989153c3172dda9eb0a870d6a4349be220a2668c`
and the Linux archive SHA-256 is
`fe401ab8c6c647eca464abcba75fbdd073b43ce1245b266557986c71f267a7d6`.
Reconciliation found 10,639 decisions, zero binding failures and 1,850
runtime, 26 driver and 7,396 tooling gaps. Compiler MC/DC remains open.

### Same-source distributed workloads at 4a37229

The authenticated snapshot month and two-peer Study workload ran against
the four-platform package checkpoint. Both used a native macOS arm64/APFS
client and Docker Linux arm64/ext4 on the same physical Mac. Both compilers
reported Rust 1.100.0. Both campaigns retired their owned container and
volume. The [checkpoint manifest](delivery-checkpoint-4a37229.sha256)
pins the workload archives.

The snapshot primary made 31 installations and 32 polls. On each of the
30 workload days its local revision was one ahead of the captured revision.
Days 7, 14, 21 and 28 lost the shipping reply. A separate poll returned the
durable captured revision in each case. The final export and reopened
follower matched byte for byte at revision 93 (36,851,712 bytes).
Fresh extraction verified 124 artifact hashes and the 31 raw CSV rows.

| Snapshot operation | Samples | Median | p95 |
|---|---:|---:|---:|
| Local commit | 30 | 11.7 ms | 17.6 ms |
| Capture | 30 | 114.6 ms | 265.2 ms |
| Ship with a reply | 26 | 151.2 ms | 279.0 ms |
| Poll | 30 | 1.4 ms | 14.7 ms |

Percentiles use nearest rank across workload days. The final catch-up export
is excluded. These measurements include Docker Desktop networking and
concurrent host qualification activity.

Both Study peers converged each round and held their revisions on repeat
sync. Six paired interruptions preserved the recorded states on reopening.
At round 30 both peers reported revision 64, 1,395 minutes, weekly goal
230, daily limit 10 and lessons 2–61. The archive restored both final
database hashes, the round observations and all 14 process exit receipts.
It contains 231 of the 233 inventoried artifacts. The two synthetic private
keys were hash-checked in the private working directory and omitted from
the archive. Intended-device operation and owner-approved latency budgets
remain open.

### Hosted R1 controls and operator recovery at 4a37229

All 28 checks on PR #82 head `54e1891` passed. Its tested merge revision
was `4a37229`. All eleven R1 archives matched GitHub's published digests.
Their inventory and review JSON files were byte-identical across platforms.
The nine Linux shards caught exactly the 1,029 eligible named controls in
each profile. The Darwin job caught the selected 126 in each profile.
The post-download audit matched all 8,860 Unix process reports to their
transcript lengths, cleanups and exit codes. Every expected baseline ran a
nonempty passing test selection, and every mutant returned 101 with its
recorded failure diagnostic. The separate Windows coordinator result
covers 32 controls in both profiles. This CI run predates the local
retention and snapshot-read control additions.

Native macOS/APFS and Docker Linux/ext4 also ran operator recovery against
debug and release builds of the administrative and coordinator CLIs at
this revision. Each of the four profiles completed all 85 commands.
Recovery preserved the current value 21 at revision 4 and retained value
11 at revision 2. With both coordinator journals restored, the two
resumed writes received revisions 6 and 7 and finished at value 111.
Mixed journals, a stale server and the previous credential were rejected.
Fresh extraction checked the four pairs of CLI binaries and all 286
declared artifact hashes per profile. The [checkpoint manifest](delivery-checkpoint-4a37229.sha256)
pins the raw archives and binaries. Intended deployment fencing and
operator acceptance remain open.

The [extended campaign at 4a37229](fuzz-qualification-4a37229.md) passed
1,399,569 ASan executions across all 22 targets. Independent macOS and
Docker Linux restoration bound the results to the checkpoint's 16 packages
and three benchmark runs. The candidate operator workflow now also
[rehearses debug and optimized recovery](r2-qualification.md#candidate-operator-recovery)
on manual and tagged runs.

### R1 collection creation and removal at e73afbd

Fourteen source records in `check_collection`, `create_collection` and
`drop_collection` now have named controls. Two are single-condition
decisions and twelve are error-propagation sites.

| Operation | Passing case | Error case and observation |
|---|---|---|
| Validate collection ownership | The local collection ID resolves | The same numeric ID from another database returns `ForeignStore` |
| Remove a collection | An existing collection is removed and its pinned snapshot remains readable | A missing collection returns `NotFound` |
| Admit create or drop | A writable database accepts the operation | After a publication I/O error both operations return `RecoveryRequired` |
| Increment revisions or allocate the next collection ID | The final representable revision or assignable ID succeeds | Exhaustion returns `Exhausted` without advancing the revision |
| Prepare the catalog tree and head | With sufficient allocations, the current revision advances once | Selected-allocator refusal during insertion, removal or head allocation preserves current and pinned collections and both live-byte counts |
| Publish create or drop | After reopening, the next ID can be created and the original collection dropped | A simulated first I/O failure returns `Io`. After a discard crash, both the current and retained roots reopen with the original two records |

All fourteen mutants failed their designated test in debug and release on
macOS arm64 and Docker Linux arm64. Fresh extraction rechecked all 204
process receipts, named baseline and mutant outcomes, cleanup, source
bindings and transcript lengths. All twelve mutation registry tests and
strict Clippy for the affected integration test passed. The
[archive manifest](decisions/catalog-lifecycle-e73afbd.sha256) pins both
campaign archives and the tested source. Reconciliation recorded 10,639
decisions, zero binding failures, and 1,836 runtime, 26 driver and 7,396
tooling gaps.

### Native Windows fixed-endpoint upgrades at PR #82

The Windows x64/NTFS job on test merge `1029d2c` passed its five historical
profiles. The engine endpoints differed by profile.

| Profile | Historical | Successor |
|---|---|---|
| Embedded storage | `a7dc343` | `21e5d26` |
| Snapshot wire | `dcd2402` | `315068f` |
| Typed migration | `1ca5e5a` | `6cc8ef3` |
| Snapshot CLI | `315068f` | `365daf6` |
| Study CLI | `fb80989` | `365daf6` |

The four downloaded archives matched GitHub's digests. Review verified
416 artifact hashes and the stdout, stderr and cleanup receipts for all
176 commands. The five explicitly stopped snapshot listeners retired
with the expected supervised status. Snapshot exports matched the durable
receipts at revisions 3, 4 and 5. An incorrect pin preserved follower
revision 3 while local capture reached 4. Study peers rejected the mixed
protocol and converged after both upgraded, with stable repeat sync and
restart. Typed recovery preserved the precommit state, unknown fields and
indexes. The Windows gate using the selected *candidate* successor still
requires a release run.

A subsequent [Study dependency check](study-cli-upgrade.md) replayed both
saved Windows dependency files and three altered controls per file.
macOS and Docker Linux both passed the full Study upgrade to PR head
`2e9f717` with controller `855573c`. Freshly extracted evidence matched
all 45 worker artifact hashes on each platform. The [checksum manifest](windows-compat-1029d2c.sha256)
pins all four Windows downloads and both follow-up archives.

### Reducing repeated builds in R1 campaigns

The [shard scheduling change](r1-ci-shards.md#grouping-pristine-baselines-within-a-shard)
groups pristine baselines inside each job. Reconciliation of `23c97c7`
counts 10,640 source decisions, including one additional tooling loop.
The open counts are 1,836 runtime, 26 driver and 7,397 tooling records.
All 14 catalog-lifecycle controls were caught in debug and release on
both macOS and Linux. Five distinct baselines per campaign now share
compilation work. Each of the four comparisons retained all 47 test
and clean commands and reduced total supervised time. A wrong-test
negative control stopped before the first mutation.

### Writer recovery and primary enrollment

Four engine inventory records now have controls on `2c5a95f`. The two
records for the optional storage use the same state transition because
the inventory records both the conditional and its pattern.

| Source decision | Passing control | Alternative and observable outcome |
|---|---|---|
| Propagate writer lock error | A healthy mutex admits collection creation | A poisoned mutex returns `RecoveryRequired` and the acknowledged snapshot stays readable |
| Enter the optional storage branch | A memory-only writer admits collection creation | A byte-backed writer checks storage health before enrolling a primary |
| Match the storage pattern | A memory-only writer skips the storage guard | A present storage object with an injected publication failure rejects enrollment before any further I/O |
| Match the mutex result in `requires_recovery` | A healthy memory writer reports false | The same writer reports true after mutex poison |

The existing retention fault test continued to pass when a mutation
bypassed the first storage guard. Later publication checks still blocked
the write. The added regression exercises `Primary::new`, which needs a
healthy source before creating an enrollment. It checks a healthy durable
source, a memory-only source, failure at the first publication I/O, and a
crash and reopen at the acknowledged revision with the original enrollment.

All four mutations were caught on macOS and Docker Linux in both debug and
release. Review of the extracted evidence checked the 16 named failures,
72 supervised command receipts and copied source hashes. The regular macOS
replication suite passed 10 tests and skipped its separately scheduled
native manifest-growth workload. Reconciliation leaves 1,832 runtime,
26 driver and 7,397 tooling gaps. The [evidence manifest](decisions/writer-recovery-2c5a95f.sha256)
pins the source bundle and both archives.

### Packaged coordinator recovery on native Linux and Windows

[Hosted run 45616580373](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45616580373)
exercised private packages built from merge source `1029d2c` on x86-64
Linux and Windows. Both runners built debug and release coordinator tools
from the package and ran them from a relocated directory. Each runner
then downloaded its uploaded package and repeated both profiles. The four
archive digests match the [local custody manifest](coordinator-recovery-1029d2c.sha256).

An independent archive read matched all 942 Linux and 949 Windows payload
hashes and all 865 source pins per package against the Git tree. All four
campaigns recorded the same package-manifest digest before and after
recovery on their respective platform. The review checked 40 command
receipts, 116 campaign artifact hashes and the retained coordinator and
driver executables against the hashes recorded for their profile.

Each of the eight profile runs restored both journal prefixes, with and
without forwarding the pending write. The empty prefix finished at
revision 5 with value 42 and receipt sequence 1. The populated prefix
finished at revision 6 with value 99 and receipt sequence 2. All 32 cases
lost the second reply, replayed locally with a stable result, preserved
the two retained roots and left the original files intact. Qualification
under the intended deployment account and on the selected release source
remains open.

### Database constructor error propagation

Seven source records in `Database::with_options`, `create_on_with_options`
and `open_on_with_options` now bind the existing tests to individual
constructor failures. Each mutation translates one error at its call site
to `Invalid`. The expected result distinguishes allocator refusal from
store-identity exhaustion.

| Call path | Failure witness | Success and state checks |
|---|---|---|
| Allocate budget control and initial head | Creation refuses allocations 0 and 1 respectively with `OutOfMemory` | The allocation sweep ends with revision 0 and the supplied identity |
| Allocate the process-local store identity | The isolated child reaches the end of the identity range and receives `Exhausted` | The previous store keeps the final assignable identity and its readable revision |
| Initialize a database and create its durable image | The creation sweep refuses both initialization and storage preparation | No write precedes a refusal, allocation charges retire, and the lease can be reacquired |
| Initialize a database and recover its durable image | The reopen sweep returns `OutOfMemory` during both initialization and graph recovery | The image stays byte-identical and a fresh opener verifies the current and retained values |

All seven mutations on `cb2202e` triggered the intended test failure in
both debug and release on macOS and Docker Linux. Review of the extracted
archives checked all 28 failures, 112 supervised command receipts and the
copied engine, test and registry hashes. The [archive checksums](decisions/constructor-cb2202e.sha256)
identify both campaigns and their source bundle. The inventory has
1,825 runtime, 26 driver and 7,397 tooling gaps remaining.

The identity mutation exposed a weakness in the subprocess test. The
parent accepted any successful child exit, and its diagnostic omitted the
child harness's captured assertion. On `7b37843` the parent requires the
named child test to pass and includes the child's stdout and stderr on
failure. Both hosts passed the normal test in debug and release. Selecting
a nonexistent child produced a zero exit with zero child tests and failed
the parent. Breaking the last-identity assertion also failed the parent
and exposed the child's actual identity value in its diagnostic.
The [negative-control checksums](decisions/identity-child-7b37843.sha256)
pin the logs, reproduction script and source.

### Native file constructor admission

Five propagation controls exercise validation, entropy and backend errors
during file creation and validation and backend errors during reopen.
The invalid-limits test now supplies a path that panics if accessed on
reopen. The valid control creates and reopens revision 0 with a known
identity. The native file tests also check that an attempted duplicate
creation preserves the original bytes and that a second opener respects
the writer lease.

On `79cb0ef`, all five mutations triggered the intended failure in debug
and release on macOS and Docker Linux. The [proof manifest](decisions/native-ctor-79cb0ef.sha256)
pins the four campaigns (20 catches, 84 supervised commands) and the
allocation, transaction and engine decision suites (31 named tests per
host and profile). Windows execution of this batch remains pending.

Editing the engine test module changed the full-file hash at `7b37843`.
That temporarily returned 15 historically classified engine records to
the open queue. The [source comparison](decisions/typed-index-allocator-current.md#engine-source-binding-after-constructor-test-changes)
verified the unchanged production bytes and all 150 engine inventory
records before restoring those classifications.
Reconciliation leaves 1,820 runtime, 26 driver and 7,397 tooling gaps.

### Publication, snapshot capture and owned scans

Thirteen decisions in `src/engine.rs` now have named controls on `74644aa`.

| Path | Outcomes checked |
|---|---|
| Publish a revision | A memory database advances without a backend. A durable database persists before installing the new head. A failed write propagates its I/O error and preserves the acknowledged revision and retained snapshot. |
| Inspect storage space and enroll a primary | A healthy byte store succeeds. A memory-only database returns `Invalid` and a writer requiring recovery returns `RecoveryRequired`. |
| Capture a live replication snapshot | The same source checks apply. A capture budget too small to copy the retained entries returns `Limit`. A retry captures the acknowledged revision. |
| Copy the retained catalog | The allocation sweep checks both successful preparation and allocator refusal before publication. |
| Iterate an owned snapshot scan | The iterator succeeds for a valid empty collection and distinguishes a foreign ID from a missing local collection. |

All thirteen mutations triggered their named failures on macOS and Docker
Linux in both profiles. The [checksum manifest](decisions/engine-handoff-74644aa.sha256)
pins the archives and the source bundle. Review checked 52 catches and
196 supervised commands. The first macOS release run detected that the
checkout changed while it was running. Its replacement ran from a detached
checkout and passed the source-identity check.

The follow-up test on `0b0352c` recorded zero destination I/O for the
rejected captures and observed writes on the successful retry. It passed
on both platforms in debug and release. All 150 inventory records in
`src/engine.rs` now have a disposition: 134 have named controls, 15 retain
their historical scoped classification and one shares an enclosing
decision. Across the project, 1,807 runtime, 26 driver and 7,397 tooling
gaps remain. Compiler MC/DC remains open.

### Schema decisions after allocator routing

The schema source has 176 decisions. The [current audit](decisions/schema-allocator-current.md)
maps the original rows to the current byte ranges. Five map enumerations
switched to allocator-owned scratch. An allocation sweep now checks every
request observed during descriptor decoding, successor validation, record
validation and record decoding. Each refusal returns the engine's
`OutOfMemory`, releases its scratch and permits a successful retry.

Five mutations individually changed the error at the five enumeration
sites. All five triggered the named regression in debug and release on
macOS and Docker Linux. The same 25 schema tests passed on all four runs.
The [archive manifest](decisions/schema-scratch-7f7a2b6.sha256) identifies
the source bundle and both archived campaigns. Review verified 20 catches
and 80 supervised commands.

Of the 171 historical rows, 35 retain predicate evidence, 49 retain
execution evidence, 34 have invariant proofs, 16 share enclosing decisions
and 37 delegate propagation to the engine. The current ledger has 1,631
runtime, 26 driver and 7,397 tooling gaps. These counts describe source
reconciliation; compiler-measured MC/DC remains open.

### Logical export and restore decisions

The [logical storage ledger](decisions/logical-storage-current.md) now
accounts for all 152 source records. Four changed propagation sites have
named controls. The other 148 retain their historical classifications.
A separate mutation billed map iteration to the value's allocator. The
new regression caught it by refusing allocation on the writer while the
value's allocator remained available. Its success control checked the
exact wire bytes of a nested map constructed in reverse key order.

The physical-size preflight returned the expected error for a shared graph
whose logical expansion exceeded the restore limits. The committed logical
fixture also round-tripped byte for byte with its current and retained values.
A separate exploratory mutation at the final output transfer survived.
Source inspection confirmed that logical export's Global buffer is returned
without a copy or allocation there. The earlier Global refusal path passed
its dedicated test in both profiles on both hosts.

On `bb9d47b`, macOS and Docker Linux each passed all five mutations in
debug and release. Review of the [archived evidence](decisions/logical-storage-bb9d47b.sha256)
checked 20 catches and 84 supervised commands. Each profile passed all
12 integration tests and the output-refusal test. The selected storage
unit suite passed 122 tests on macOS and 132 on Linux. Reconciliation
leaves 1,479 runtime, 26 driver and 7,397 tooling gaps.

### Inspection and verified backup copies

A backup may have synced a complete destination image when its independent
verification read fails. On `159791b` the regression injects an I/O failure
at the first header read after the destination's final sync. The caller
receives `Io` instead of size statistics. After a simulated crash, the
destination matches the clean backup byte for byte and reopens with the
current and retained values. A retry to a fresh destination returns the
expected sizes. The source remains byte-identical throughout.

The [inspection ledger](decisions/inspection-backup-current.md) records
eight named propagation controls among its eighteen source decisions.
Two additional mutations skip verification or retain the destination's
serialization caches into the verification read. All ten were caught
on macOS and Docker Linux in debug and release. Each run also passed
all six inspection integration tests and both unit tests. The
[archive manifest](decisions/inspection-backup-159791b.sha256) pins
the source and both campaigns. Review verified 40 catches and 152
supervised command receipts. Reconciliation leaves 1,462 runtime,
26 driver and 7,397 tooling gaps.

### Administrative command dispatch

The [current admin ledger](decisions/admin-dispatch-current.md) accounts
for the last 26 unclassified driver records. Tests distinguish an unknown
two-argument command from `compact` and verify the input file is unchanged.
Unix compaction succeeds on a closed database and propagates `Busy` while
the writer lease is held. Scripted export checks propagate the original
lock and write errors.

On `fb32ce3`, five named mutations triggered the intended failures in
both profiles on macOS and Docker Linux. Each profile passed all 19
selected command and integration tests. Review verified 20 catches and
88 supervised command receipts. The [archive manifest](decisions/admin-dispatch-fb32ce3.sha256)
also pins the [native Windows log](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45616580373/job/139213422461)
for `1029d2c`, which passed the existing unsupported-compaction test in
debug and release. The Windows compact guard remains partially verified
until the new same-arity case runs natively. The inventory now has zero
unclassified driver records, 1,462 runtime gaps and 7,397 tooling gaps.

### Typed store and physical index keys

On `2c75210`, the typed suite passed 67 tests in each of debug and release
on macOS arm64 and Docker Linux arm64. Each run listed the same 67 tests and
one ignored documentation example. The raw lookup checked all five scalar
claims after one insert. Six mutations changed collection byte order, field
byte order, the kind tag, Boolean width, float byte order or the error returned
after a refused allocation. Each mutation failed its intended test in all four
runs. The archived logs verify 24 catches and 96 supervised commands.

The [current typed store ledger](decisions/typed-store-current.md) binds
97 decisions in unchanged functions and seven decisions in the index encoder.
Source reconciliation at `7b465ab` leaves 1,358 runtime and 7,397 tooling
records unclassified, including 130 in the typed store. Driver gaps remain
at zero. The [archive checksums](decisions/typed-key-2c75210.sha256) cover
the source bundle, reconciliation and both platform runs. These are local
proof copies pending off-machine custody.

### Typed catalog and registration

The catalog test on `51d3301` distinguishes a scalar replacing the unique-ID
list from a scalar of the wrong kind inside a valid list. Both return
`InvalidCatalog` and preserve the revision. A valid entry and five independent
changes cover zero and duplicate IDs, reserved collection IDs, zero type and
zero version. All six mutations failed in the named test on macOS arm64 and
Docker Linux arm64, in debug and release. All four unchanged runs passed the
same 24 runtime-decision tests. The archived receipts cover 92 commands.

The [catalog ledger](decisions/typed-catalog-current.md) and decision-pair
tables at `6512770` account for 52 additional source records. There are
78 outstanding in the typed store, 1,306 across runtime targets and 7,397 in
tooling. Off-machine custody is still open. The [checksums](decisions/typed-catalog-51d3301.sha256)
identify both platform archives, the source bundle and reconciliation report.

### Typed lookup admission and repair

On `9cfbac2`, macOS arm64 and Docker Linux arm64 each passed 68 typed
tests in debug and release, with one ignored documentation example. An
unindexed field rejected lookup before application encoding. On an indexed
field the same encoder returned its application error, and catching that
error still aborted earlier draft edits. Both the current and retained root
were checked. Seven mutations failed their intended tests in each run,
including removal of the physical field check and the owner-key comparison.

The [lookup ledger](decisions/typed-lookup-current.md) and five named controls
cover the last 78 unclassified source records in the typed store. Reconciliation
at `903757b` leaves 1,228 runtime and 7,397 tooling records unclassified. The
source dispositions distinguish named pairs, execution and delegated errors.
The [archive manifest](decisions/typed-lookup-9cfbac2.sha256) identifies both
platform runs, 116 supervised command receipts, reconciliation and the source
bundle. Off-machine custody remains open.

### Historical typed decision matching

The inventory reader stripped the closing backtick from the typed ledger’s
combined kind/owner column. On `720f64e` it preserves the quoted owner and
requires both the source position and byte range when both appear. The
regression failed before the fix. It accepts the original row and rejects a
different owner, filename, line or byte range. All 34 inventory tests passed
in debug and release on macOS arm64 and Docker Linux arm64.

The two platforms produced byte-identical inventory and review reports. Each
of the 56 recovered rows matches the original ledger’s owner, kind, position,
range, target scope and file digest. The changes account for all 32 remaining
typed codec rows and all 24 typed library rows. Every other previously
identified decision kept its disposition. The parser itself adds one tooling
decision. There are now 1,172 runtime gaps and 7,398 tooling gaps. The
[archive checksums](decisions/inventory-appendix-720f64e.sha256) identify
the reports, test logs and source bundle.

### Consecutive simulator sync failures

On `dd19a6c`, four two-failure schedules checked the exact durable bytes
after each failed sync, the volatile bytes through the live lease and the
reopened bytes after a successful retry and another crash. Five mutations
changed the survivor base image, pending-write retention, successful-sync
cleanup, retry source or failure status. All five failed the intended test
in debug and release on both macOS arm64 and Docker Linux arm64. The same
41 ByteStore, durability and storage-decision tests passed in each run.

The [simulator ledger](decisions/simulator-survival-current.md) reconciles
its remaining 48 source records. The 32-bit conversion, coupled lease/mask
operands and physical-device checks retain their earlier qualifications.
There are 1,124 runtime and 7,398 tooling gaps. The [archive manifest](decisions/sim-survival-dd19a6c.sha256)
identifies the source bundle, reviewed inventory and 80 supervised command
receipts. Off-machine custody remains outstanding.

### Codec checksums and recovery decisions

All 46 codec tests passed on `e045521` in debug and release on macOS arm64
and Docker Linux arm64. They include both byte-for-byte golden histories,
the ECMA known vector, incremental checksums and recovery rejection of a
corrupt newest graph. Five changes to the CRC tables and streaming update
each failed the independent bit-recurrence test in all four runs. The
[archive checksums](decisions/codec-crc-e045521.sha256) cover all 20 mutation
detections, 80 command receipts, the source bundle and final reconciliation.

The [CRC and recovery audit](decisions/codec-crc-current.md) accounts for
49 records. The [remaining codec audit](decisions/codec-recovery-offsets-current.md)
accounts for 57 more, including existing partial metadata-layout pairs and
platform-specific arithmetic constraints. Reconciliation at `94c5145` leaves
zero unclassified codec records, 1,018 runtime gaps and 7,398 tooling gaps.
Compiler MC/DC and off-machine proof custody remain separate gates.

### Allocator growth and storage diagnostics

On `0f9b506`, all eight independent invalid limit configurations and four
growth mutations failed their intended tests on macOS arm64 and Docker Linux
arm64 in debug and release. The four growth controls distinguish the exact
maximum, the exact-size retry, a provider refusal and the requested fallback
size. Each profile passed the same 26 memory, five allocation, six allocator
routing and nine storage diagnostics tests. The [archive checksums](decisions/memory-growth-0f9b506.sha256)
identify 48 mutation detections, 172 command receipts and the source bundle.

The [growth ledger](decisions/memory-growth-current.md) reconciles the final
30 allocator records. The [diagnostics audit](decisions/diagnostics.md) binds
20 existing dispositions to their original immutable source, including the
two dependent context guards. Reconciliation at `9313bcb` leaves zero gaps
in either module, 968 runtime gaps overall and 7,398 tooling gaps. Compiler
MC/DC and off-machine custody remain outstanding.

### Journal replay after a later writer advances

On `ae9441f`, the coordinator committed revision 4, lost the reply and accepted
another writer at revision 5. After both databases reopened, journal check
reported the current value at revision 5, while resume confirmed the original
receipt at revision 4. The coordinator image stayed byte-identical during
check and replay. A further client restart returned revision 4 without sending
another request. The [decision table](decisions/journal-replay-current.md)
distinguishes a valid historical receipt from an inconsistent head receipt.

All nine journal unit tests and the native process lost-reply/restore test
passed in debug and release on macOS arm64 and Docker Linux arm64. All six
mutations failed the intended tests in each run. The [archive manifest](decisions/journal-replay-ae9441f.sha256)
covers 24 detections, 96 command receipts, both platform suites and the
source bundle. There are 75 unclassified journal records, 933 runtime gaps
overall and 7,398 tooling gaps. Off-machine custody remains outstanding.

### Journal write admission and durable intent

A client with a receipt at revision 4 rejects a coordinator at revision 3
before writing a new intent. It also rejects a requested revision ahead of
the coordinator. The local floor check makes one comparison in the remote
check redundant. The admission regression passed before and after removing
that comparison. It verifies the prior receipt, the entire local image on
rejection, the commands sent and the pending intent after a lost reply.
The [decision table](decisions/journal-admission-current.md) covers each case.

At `c0e3463`, all 37 ordinary coordinator tests passed in debug and release
on macOS arm64 and Docker Linux arm64. The extended maintenance and restore
tests also passed in both profiles. Linux additionally exercised journal
ENOSPC and replay on a separate 8 MiB tmpfs, bringing the totals per profile
to 39 on macOS and 40 on Linux. Each of five mutations failed its intended
test in all four runs. The [local archive manifest](decisions/journal-admission-c0e3463.sha256)
covers 20 detections, 80 supervised commands, the suites and source bundle.

Reconciliation at `470aa78` leaves 44 journal gaps, 902 runtime gaps overall
and 7,398 tooling gaps. Compiler MC/DC and off-machine proof custody remain open.

### Journal command dispatch and occupied slots

At `62e5989`, the native CLI committed through slot 1023, rejected slot 1024
and rejected attempts to initialize an occupied slot at an existing or fresh
path. Invalid actions, options and numeric arguments preserved the local file
and coordinator receipt. The new regression passed on macOS arm64 and Docker
Linux arm64 in debug and release. The [dispatch ledger](decisions/journal-cli-current.md)
records 14 decisions using these runs and the existing lost-reply test.
The [archive manifest](decisions/journal-cli-62e5989.sha256) identifies the
logs, source bundle and reconciliation. Thirty journal gaps remain, including
the all-zero identity response. There are 888 runtime gaps overall and 7,398
tooling gaps. These counts track source review; compiler MC/DC remains open.

At `2aab66f`, a scripted peer exercised seven journal initialization
exchanges. A zero identity stopped the client before the receipt query. EOF
in either exchange, invalid identity text and a noncanonical empty receipt
all left the journal path absent. A valid identity and exact empty receipt
allowed creation, and a new process reopened the expected identity and slot.
The three ordinary journal process tests passed in both profiles on macOS
arm64 and Docker Linux arm64. The [archive manifest](decisions/journal-handshake-2aab66f.sha256)
covers those runs and the updated reconciliation. Twenty-five journal records
and 883 runtime records overall remain unclassified.

### Journal output failure after a durable write

At `24f7900`, set committed revision 4 and saved its receipt before reporting
a broken stdout pipe. Check and resume also reported the native write error.
Reopening and resuming with working stdout returned the original revision 4.
The local journal bytes, coordinator value and receipt confirmed that the
retry performed no second write. Initialization with a closed stdout likewise
left a readable journal. The argument tests also verified lease errors,
connection setup errors, invalid slots and refusal to overwrite an existing
journal for another slot.

All 24 unit tests and 16 ordinary process tests passed per profile in debug
and release on macOS arm64 and Docker Linux arm64. The extended tests remained
opt-in in these runs. The [archive manifest](decisions/journal-output-24f7900.sha256)
covers all four suites, the reconciliation and the source bundle. Of the 861
unclassified runtime decisions, three are in the journal: printing the second
and third status lines, and propagating a failed initial state commit.

### Interrupted journal creation and partial status output

At `fd37a1b`, the simulator failed each I/O operation during journal
creation, then reopened after dropping or persisting the pending writes.
The two root barriers distinguish revision 0 (no collection, journal load
returns NotFound), revision 1 (empty collection, UnsupportedFormat) and
revision 2 (exact initial identity, slot and empty receipt). The
[operator guide](../apps/write-coordinator/README.md#durable-client-journal)
covers a partially initialized file. The status test bounded its output
at each line boundary and verified the exact prefix, propagated write error
and unchanged durable image. All 26 unit tests and 16 ordinary process tests
passed per profile in debug and release on macOS arm64 and Docker Linux
arm64. The [local archive manifest](decisions/journal-initial-fd37a1b.sha256)
covers these runs and source. Reconciliation at `7ea6e28` leaves zero
unclassified journal records, 858 runtime gaps and 7,398 tooling gaps.
Compiler measurement, delegated cases and off-machine custody remain open.

### Native Windows compact dispatch

The Windows job ran the same-arity unknown command and the unsupported
compact command in both debug and release. Each returned its expected error
and preserved its input. The tested merge commit `afcdb16` has the same
Git tree as PR head `c8beb0e`. The [job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45635931513/job/139281231969)
and [archive manifest](decisions/windows-admin-c8beb0e.sha256) identify the
runner logs and checkout metadata for both outcomes.

### Shared service diagnostics

At `8c3c76a`, both the study peer and snapshot CLI exercised the shared
diagnostic formatter at every available buffer size through exact fit for
four layouts. They preserved the reserved terminator byte and reported
insufficient capacity. Tests also checked the operator-visible command and
error names, maximum counters, TLS errors passed directly or wrapped in I/O
errors, and diagnostic propagation for successful and failed operations with
capture enabled or disabled. Shipping failures retained the unconfirmed
follower outcome.

In each profile on macOS arm64 and Docker Linux arm64, 27 study-peer unit
tests, 37 snapshot CLI unit tests and two diagnostic process tests per CLI
passed (68 per run). The [source ledger](decisions/service-diagnostics-current.md)
reconciles 50 records per binary. The [local archive manifest](decisions/service-diagnostics-8c3c76a.sha256)
covers all four runs and source. There are 758 unclassified runtime decisions
and 7,398 tooling decisions. Generated code and compiler MC/DC remain open.

### Core compiler coverage refresh

The November 25 nightly on macOS arm64 rejected MC/DC instrumentation and
passed the three condition-calibration controls. At `36c065d` the core
library ran 234 tests and measured 1,384 of 1,553 branch outcomes. Both
coverage report paths now reject missing, unbound and duplicate files.
The [measurement and scope](coverage.md#core-library-measurement-on-november-25-2026)
record the toolchain, source checks and denominators. Compiler MC/DC remains
open. Reconciliation lists 758 runtime gaps and 7,400 tooling gaps.

At `df5edc2`, the [compiler capability check](coverage.md#distinguishing-an-unavailable-mode-from-a-failed-probe)
distinguished a clean rejection of the requested flag from an unrelated
compiler failure with the same exit code. Both real compiler rejections and
the synthetic failure were exercised through xtask; the condition fixture
passed. Reconciliation leaves 758 runtime and 7,415 tooling gaps.

### Local capture descriptor and Windows coordinator controls

The [capture-record ledger](decisions/capture-record-current.md) binds the
88-byte golden record, independent length and magic checks, and six cases
that change one field of a valid saved descriptor. The genuine descriptor
reopened the exact local export. At `4fda1a4` the 39 snapshot binary tests
and three ordinary CLI tests passed in debug and release on macOS arm64.
Docker Linux arm64 passed those and its additional ordinary process test in
both profiles. The opt-in Linux exhaustion case was outside these runs.
All three descriptor mutations failed their intended regression on both
platforms in both profiles.

PR CI on `c7b3271` exposed an obsolete whole-file hash in the Windows
coordinator oracle. The four journal functions exercised by its eleven
journal mutations were unchanged from the reviewed fixture. The oracle now
pins the updated file and still checks all 32 coordinator controls. The eleven
journal mutations failed with their exact expected assertion messages in
both macOS profiles; native Windows verification belongs to the new PR run.
Twenty mutation-runner regressions passed on macOS and Docker Linux. The
[archive manifest](decisions/capture-record-4fda1a4.sha256) identifies the
suites, mutation evidence and reconciliation. There are 746 unclassified
runtime decisions and 7,415 tooling decisions.

### Windows coordinator oracle source check

At `ccfd5d5`, source reconciliation checks that the Windows coordinator
oracle covers the exact files named by the coordinator mutation registry.
Each oracle hash must agree with the reviewed source hash. This uses the
existing reconciliation step before CI runs the mutations. A copy of the
candidate with the old oracle from `c7b3271` was rejected at the journal
source pin even after updating the outer reference hash.

The 35 inventory tests passed in debug and release on macOS arm64 and
Docker Linux arm64. Both platforms returned the same source hashes and
decision dispositions. The [archive manifest](decisions/windows-oracle-ccfd5d5.sha256)
includes the rejected input diff and the accepted reports. The 746 runtime
gaps remain open. The new validation adds 13 tooling records, bringing
the tooling gap count to 7,428.

### Snapshot output and follower recovery

At `ce977b3`, capture and send report a closed stdout as an I/O error.
The sender writes and flushes the local capture announcement before
contacting the follower. A failed capture announcement left the saved
export and descriptor readable in a new process. After a successful
install, failure to print or flush the follower receipt preserved its
durable revision, digest and retained data. Authenticated polling returned
the original receipt. Replaying the same export kept the manifest size
unchanged. The [decision ledger](decisions/snapshot-output-current.md)
and [operator instructions](replication-operations.md#restartable-captures)
record the two output boundaries.

The new closed-pipe process case reproduced a panic before the fix.
Afterward all 45 tests per profile on macOS arm64 and 46 per profile on
Docker Linux arm64 passed in debug and release. The opt-in Linux
exhaustion test remained outside these runs. Strict macOS Clippy passed.
The [archive manifest](decisions/snapshot-output-ce977b3.sha256) binds the
baseline, four test runs and reconciliation. The inventory now has 745
unclassified runtime decisions and 7,428 tooling decisions.

### Native Windows coordinator oracle rerun

Native Windows x64 ran all 32 coordinator mutations against the Git tree
of PR head `0940c22` using Rust 1.100.0. Both debug and release passed their
64 combined baselines and detected all 64 mutant runs at their expected
test assertion. Independent inspection matched the input and mutated
source bytes, all 128 saved executable hashes and the retirement evidence
for 265 commands. The [Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45645362115/job/139315064362)
and [local archive manifest](decisions/windows-coordinator-0940c22.sha256)
identify the artifacts. This run confirms the refreshed oracle pin on the
native platform.

### Snapshot command dispatch and preparation

At `4829f65`, the CLI exercised each recognized verb against an
unrecognized verb at the same argument count. A recognized command reached
its expected phase. A bad verb, bad option, or rejected input preserved
the directory. The preparation tests verified the first diagnostic for
missing or corrupt inputs and an existing destination. The accepted paths
preserved the original descriptor and export bytes.

All 48 ordinary tests per macOS arm64 profile and 49 per Docker Linux
arm64 profile passed. The opt-in Linux exhaustion test was excluded.
Both help aliases and both bounds operands have named mutations. Each
was detected in debug and release on both platforms. The
[archive manifest](decisions/snapshot-dispatch-4829f65.sha256) covers 16
detections, 72 supervised commands and the test and reconciliation logs.
The [decision ledger](decisions/snapshot-dispatch-current.md) reduces the
runtime gap count to 717. There are 7,428 tooling gaps.

### Follower maintenance output and full-storage reopen

At `b433500`, follower initialization, status, inactive-file cleanup and
manifest compaction report a closed stdout pipe as a structured I/O error.
The native test reproduced a panic before the change. With the fix, a new
process reopened the initialized follower and reported it empty. On an
installed follower, cleanup removed only the inactive file and compaction
reduced the manifest. Reopen recovered the same durable receipt and verified
current and retained data. An inactive directory produced a maintenance-phase
error and stayed in place.

All 48 ordinary tests passed per macOS arm64 profile and 49 per Docker Linux
arm64 profile in debug and release. Both Linux profiles also passed the
separate 8 MiB tmpfs exhaustion test. Staging and selection failures in
plain and structured CLI modes reopened revision 4 while the device was
full. Freeing space allowed the exact captured image to install at revision
5. Replaying returned the same receipt. The
[archive manifest](decisions/maintenance-output-b433500.sha256) covers the
before and after logs, source bundle and reconciliation. The
[decision ledger](decisions/snapshot-maintenance-output-current.md) leaves
715 unclassified runtime records and 7,428 tooling records.

### Timed soak evidence replay

At `4474f27`, the soak driver writes per-round compaction, reopen, backup,
restore and concurrent-write timings. The controller checks those timings
against both round and workload clocks and reports nearest-rank percentiles.
The eight soak-related tests passed in debug and release on macOS arm64 and
Docker Linux arm64. One-hour runs on the same development host are collecting
the timed workload evidence separately.

At `c5b671f`, `cargo xtask soak-verify` rechecked a nine-round macOS
capture after fresh extraction. The verifier checked the archived payloads
and recomputed timing summaries from raw records. Changing only the
reported restore p99 caused rejection. The nine macOS debug controls passed.
The [archive manifest](decisions/soak-replay-c5b671f.sha256) binds both
checks and the tested evidence. The verifier supports timed proofs, and
the deployment-device run and agreed service budgets remain open. The
source inventory has 715 runtime gaps and 7,447 tooling gaps.

### Replica envelope, build identity and Windows path decoding

At `1a9cb6b`, the replica recovery test changed the expected identity,
revision, end and witness independently. Each failure preserved the
image, and the read-failure sweep propagated Io without an acknowledgment.
All five mutations failed their named tests in debug and release on
macOS arm64 and Docker Linux arm64.

The same two platforms loaded ordinary and stamped base shared libraries.
The C ABI reported `unknown` for the ordinary build and the exact frozen
revision for the stamped build. The mismatched expectation failed on both.
Native Windows ran the UTF-8 path tests in debug and release on the Git
tree of `0940c22`. The FFI source matches the current revision. The
[archive manifest](decisions/replica-envelope-1a9cb6b.sha256) covers 20
mutation catches, 84 command receipts, the shared libraries, Windows logs
and both reconciliations. There are 708 unclassified runtime decisions
and 7,447 tooling decisions.

### Native compaction setup and observer failure

At `dfa1618`, four indexed allocation failures rejected compaction setup
before calling the observer or touching the file. Each returned the
allocator to baseline and preserved the exact source image. Valid setup
compacted the file and reopened the original revision. The poisoned-hook
test returned Panic before its operation could run. The held-file test
reported Busy at Lock on Linux and at Open on macOS.

All 41 native and integration tests passed per macOS arm64 profile and
43 per Docker Linux arm64 profile. All six named mutations failed the
intended tests in both profiles on both platforms. The
[archive manifest](decisions/native-setup-dfa1618.sha256) covers 24
mutation detections, 96 process receipts and reconciliation. That
reconciliation leaves 699 runtime gaps and 7,447 tooling gaps. Linux also
replayed the nine-round macOS soak proof and returned the same verified
summary.

### Unix unlock failure and retry

At `2f999cd`, a separate invalid descriptor supplied EBADF to the unlock
result path while the store's owned descriptor remained valid. The adapter
reported the Unlock diagnostic, disabled I/O and kept the lease available
for cleanup. Explicit retry and drop both released it. The next opener
saw the original bytes while a duplicate descriptor remained open.

All 42 macOS arm64 and 44 Docker Linux arm64 native and integration tests
passed per profile in debug and release. The two unlock mutations failed
their named tests in all four runs. The
[archive manifest](decisions/unix-unlock-2f999cd.sha256) covers eight detections,
44 process receipts and reconciliation. There are zero unclassified
source decisions in the shared Unix file adapter, 698 runtime gaps overall
and 7,447 tooling gaps. The device and platform residuals remain tracked.

### Study roster policy and cutover admission

At `2956dd8`, the roster policy reads an actual configuration file. The
syntax test distinguishes missing and oversize files, malformed UTF-8,
wrong version, missing or trailing words, invalid identities, and an
overflowing generation. The configuration returns the original I/O,
encoding or parse error where appropriate.

| Decision | One-predicate change from the accepted row | Result |
| --- | --- | --- |
| Identity text | Length differs from 32, or a byte is nonhexadecimal | Rejects each identity position with the same identity diagnostic. |
| Parsed policy | Zero collection, zero generation, zero first actor, or unordered actors | Each independently returns Invalid. |
| Roster change | Same collection, same generation, or an overlapping actor | Each independently returns Invalid before creating either destination. |

The stage test holds the same old database pair throughout, with a
retained root in each. It compares both original files byte-for-byte
after each refused change and after a valid change. Both new files
reopen under their assigned actors and policy. The existing CLI suite
also runs the full checkpoint, staged-pair and resumed-sync workflow.

Rust 1.100.0 passed all 37 Study tests per profile on macOS arm64
and Docker Linux arm64/ext4. Strict Clippy passed on both. All 17
named mutations failed their intended test in debug and release on
both platforms. A fresh extraction checks all 930 source hashes,
68 detections and 232 supervised command receipts against the
[archive manifest](decisions/study-roster-2956dd8.sha256).
Reproduce the controls with `cargo +1.100.0 xtask mutations --case
r1-study-roster- --toolchain 1.100.0` and repeat with `--release`.

The reconciliation classifies 16 decisions in this batch. It leaves
57 roster decisions, including receipt construction and stage error
propagation, among the 682 runtime and 7,447 tooling gaps.

### Study roster receipt binding and guarded cutover

At `860d149`, an independent byte layout checks both receipt variants
with distinct store identities and revisions. The layout binds the
receipt tag, collection, little-endian generation, actor order, store
order, record format and encoded state. A checkpoint binds both
revisions. A staged receipt stays valid after a retention-only commit
to the same pair and payload. Exact comparison also rejects a missing
line terminator, and a volatile store preserves the identity error.

| Decision | Observed alternatives |
| --- | --- |
| Compare enrolled states | Matching states proceed. Different states return Conflict. Absence of either enrolled record preserves NotFound. |
| Checkpoint argument at stage | Absent and current receipts allow a valid stage. A receipt from before a retention-only commit returns Conflict with neither destination created. |
| Staged argument at verify | Absent and matching staged receipts allow verification. A checkpoint receipt supplied here returns Conflict. |

Rust 1.100.0 passed all 40 Study tests and strict Clippy on macOS arm64
and Docker Linux arm64/ext4. Each platform detected all 20 mutations in
debug and release. A fresh extraction verifies the 931 source hashes,
80 detections and 268 supervised command receipts against the
[archive manifest](decisions/study-receipt-860d149.sha256). Reproduce with
`cargo +1.100.0 xtask mutations --case r1-study-receipt- --toolchain
1.100.0` and repeat with `--release`.

The reconciliation classifies 15 source decisions here. The other
controls verify receipt fields and ordering. The outstanding queue
has 42 roster decisions, including stage storage and seeding errors,
among 667 runtime and 7,447 tooling gaps.

### One-hour native lifecycle soaks

Frozen `4474f27` completed the requested hour on macOS arm64/APFS and
Docker Linux arm64/ext4, with 3,696 and 10,700 complete rounds respectively.
Fresh extraction independently reproduced the latency tables and checked
the current root and all eight retained roots in both final database
images. The [soak report](soak.md#same-source-one-hour-runs-at-4474f27)
records p50/p95/p99 for contention, compaction, reopen, backup and restore,
plus measured memory and disk use. The same-host four-key workload closes
this duration check. Deployment service budgets, hardware and representative
per-operation queue latency remain R3 requirements.

### Study roster storage failure and retry

At `c269449`, checkpoint, stage and verify preserve the NotFound result
from either missing source and Conflict when both files open but their
causal states disagree. Staging creates neither destination in those
cases. An occupied first destination prevents creation of the second.
An occupied second destination leaves an empty revision-zero first file
with no retained roots. The occupied bytes and both source files are
unchanged. Removing that empty fixture allows a successful retry and
reopen of the new pair.

All 42 Study tests and strict Clippy passed on macOS arm64 and Docker
Linux arm64/ext4. Both debug and release detected all 11 controls on
each platform. Fresh extraction checks 933 inputs, 44 detections and
156 process receipts against the
[archive manifest](decisions/study-pair-io-c269449.sha256).
Reconciliation leaves 31 roster gaps among 656 runtime and 7,447 tooling
gaps.

### Hosted R1 and TSan evidence at 0a5f7f0

PR #82's [engine run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45651468063)
passed its 27 scheduled checks, with release-only compatibility skipped.
The [bounded fuzz run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45651468124)
also passed. The hosted merge `c6e39e9` and pushed head `0a5f7f0`
have the same tree.

Twelve original downloaded ZIPs match the GitHub byte lengths and
SHA-256 digests. Their [archive manifest](decisions/hosted-r1-0a5f7f0.sha256)
includes the source bundle and independent verifier. The verifier checks
all 927 copied files, matches eleven reconciliation reports byte-for-byte,
and recomputes the Linux nine-shard selection of 1,178 cases per profile
and the 128 Darwin cases per profile. It verifies 10,032 Unix process
receipts. For the native Windows coordinator it checks 128 baseline and
mutant results against the corresponding executables and exact test
reports, as well as 265 process receipts. The TSan proof passes its
runtime calibrations and full workspace run. These artifacts qualify
their tested tree and platforms.

### Study roster seeding and counter admission

At `7dd2c5b`, a converged old pair at `u64::MAX / 2` stages
successfully. Actor A reopens with that total in its own counter
component, the completed topic, both live plans and the two effective
register values. The removed plan stays absent. Actor B reopens with
the default record and reaches A's exact state after an exchange.
Both source images remain byte-for-byte intact during staging.

One extra minute in the second old actor's component makes the
converged total exceed the single-component limit. Staging returns
Limit before either destination exists and preserves both source
files. Independent seeder cases vary minutes, goal and session limit
one at a time and distinguish an unset register from a value of zero.
A direct seeding attempt at limit plus one also preserves the counter
error and leaves its value zero.

Rust 1.100.0 passed 44 Study tests, 14 core CRDT tests and strict
Clippy on macOS arm64 and Docker Linux arm64/ext4. Both profiles on
both platforms detected all nine controls. Fresh extraction checks
935 inputs, 36 detections and 132 process receipts against the
[archive manifest](decisions/study-seeding-7dd2c5b.sha256).
Reproduce with `cargo +1.100.0 xtask mutations --case r1-study-seeding-
--toolchain 1.100.0` and repeat with `--release`.

Nine source decisions reconcile here. The roster retains 22 open
decisions, including failure propagation from enrollment, staging
publication and output, among 647 runtime and 7,447 tooling gaps.

### Study roster output errors

With the new CLI regression applied to `8fb9152`, a closed stdout
pipe reproduced the panic exit 101. At `7a9a209`, checkpoint,
stage and verify exit 1 and report the structured `local_command`
I/O error `broken_pipe` on stderr. The staged pair reopens and
verifies after the failed report. The test compares both source
images and both newly staged images with their original bytes.

The writer fixture separately refuses the stage heading, visible
state, receipt and final flush. Report generation stops at the
first rejected write. A rejected final flush returns an error
even when all report bytes reached the writer. Each failed stage
report leaves an openable pair with the expected seeded state.
The same fixture verifies that a failed verify heading stops the
report. Guarded staging emits the exact selected receipt, and
unguarded staging emits the two summary lines.

Rust 1.100.0 passed all 46 Study tests per profile and strict Clippy
on macOS arm64 and Docker Linux arm64/ext4. All eight named controls
were detected in every campaign. Fresh extraction checks 936 inputs,
32 detections and 124 supervised process receipts against the
[archive manifest](decisions/study-output-7a9a209.sha256).
Six earlier receipt and cutoff controls also detected their mutations in both macOS profiles.
Eight decisions reconcile, including the new write and flush
propagation and the two receipt-selection records. The ledger
contains 646 runtime and 7,447 tooling gaps.

### Fixed-window reader load sweep

At `40fe1d5`, macOS/APFS and Docker Linux/ext4 each pass the
4,000, 8,000 and 16,000 scheduled reads/s profile across the same
768 ms window. The six restored proofs verify current revision 517,
all 64 retained roots and 344,064 observed reads. Read response,
queue wait, commit and maintenance measurements are recorded in the
[load sweep](compound-resource-envelope.md#three-offered-read-rates-on-a-fixed-window).
The [writer arrival sweep](compound-resource-envelope.md#scheduled-writer-arrivals-under-the-fixed-reader-load)
extends this workload with fixed writer arrivals. Intended deployment
hardware and approved service budgets remain R3 requirements.

The reconciliation records 17 additional tooling decisions and leaves
646 runtime and 7,464 tooling gaps.

### Scheduled writer load sweep

At `caadea6`, four runs complete 62.5 and 375 offered writes/s with
8,000 offered reads/s on macOS/APFS and Docker Linux/ext4. The replay
checks writer queue, dispatch, draft, commit and response times, as
well as causal ordering between writer acknowledgments and reader
observations. Fresh extraction verifies every final image at revision
517 and all 64 retained roots. The [writer sweep](compound-resource-envelope.md#scheduled-writer-arrivals-under-the-fixed-reader-load)
records the observed response and throughput. Production hardware,
representative workloads and accepted budgets remain R3 gates.

This source adds 21 tooling decisions. Reconciliation leaves 646
runtime and 7,485 tooling gaps.

### Fixed writer arrivals against SQLite

At `b07977a`, [matched single-writer workloads](sqlite-baseline.md#fixed-writer-arrivals-with-64-retained-roots)
compare 40 and 1,000 offered writes/s on macOS/APFS and Docker Linux/ext4.
The 1,000/s macOS weekend-db burst recorded 1,561 ms p99 arrival-to-completion
with 1,543 ms p99 queue delay and a 10.098 ms p99 durable commit. On Docker
Linux the same checkpoint recorded 1.915 ms p99 completion for weekend-db and
1.753 ms for SQLite. Fresh native replay verified all current and retained
values in 84 compacted, backup and restored images, including the unpaced
controls. R3 still requires sustained tests on the intended deployment and
accepted budgets.

Reconciliation covers 10,770 decisions across 223 files and leaves 646 runtime
and 7,514 tooling gaps.

### Resolution derive admission and propagation

At `9813c75`, the [Resolution derive ledger](decisions/resolution-derive-current.md)
accounts for 16 runtime records covering crate overrides, marker selection,
declaration shape and parser diagnostics. All 14 named controls pass on
macOS and Docker Linux in debug and release, and the macOS compiler records
both outcomes of ten conditions. Fresh extraction verifies the exact
mutation results and compiler profile. Reconciliation leaves 630 runtime and
7,514 tooling gaps. The other derives, separate fuzz context and native
Windows execution remain open.

### Record derive admission and option parsing

At `db36b40`, the [Record derive ledger](decisions/record-derive-current.md)
accounts for 26 runtime records covering option dispatch, propagation and
wire-list admission. All 23 named mutations are detected on macOS and
Docker Linux in debug and release. Fresh extraction checks the named
assertions and exact propagation diagnostics, and the macOS compiler profile
reproduces both outcomes at all 12 recorded conditions. Reconciliation leaves
604 runtime and 7,514 tooling gaps. Native Windows and other compilation
contexts remain open.

### Model derive schema admission and propagation

At `31a39cf`, the [Model derive ledger](decisions/model-derive-current.md)
accounts for 54 runtime records. All 51 mutations pass the detection
controls in macOS and Docker Linux debug and release. The golden descriptor
matches after reopen. Fresh extraction verifies the diagnostic pairs, the
dependency parser invariants and the compiler profile's 28 conditions.
The proc-macro target's individual runtime queue is empty. The project
inventory has 550 runtime and 7,514 tooling gaps. Native Windows execution
and separately compiled contexts remain open.

### Study roster enrollment and seed publication

At `cacdacb`, the [roster seed ledger](decisions/study-seed-pair-current.md)
records simulator faults during either enrollment, at the first seed I/O
and at the final seed sync. An error before seed publication reopens both defaults at
revision 2. A final sync that persists all pending writes and reports an
error returns `OutcomeUnknown`. A reopens at seeded revision 3 and B at
default revision 2. All 72 roster mutations were detected on macOS and
Docker Linux in debug and release. Reconciliation accounts for the remaining
21 roster gaps and leaves 529 runtime and 7,514 tooling gaps across the
project. Native late-sync injection remains open.

### Study local command admission

At `60b973a`, the [Study command ledger](decisions/study-cli-admission-current.md)
accounts for 27 runtime records covering flag uniqueness, receipt handling,
local dispatch, configuration errors and initialization. All 23 mutations
were detected on macOS and Docker Linux in debug and release. Tests confirm
that rejected preflight inputs preserve the source bytes and leave both
stage destinations absent. Compiler evidence observes both outcomes at
12 conditions. The project now has 502 runtime and 7,514 tooling gaps.

### Study interactive command I/O

At `dab1210`, a closed readiness pipe reports a local command I/O error.
A closed reply pipe after a successful practice edit preserves the edit
at revision 3. The [interactive I/O ledger](decisions/study-interactive-io-current.md)
records both outcomes and the unchanged revision 2 on refused replies to
read-only or rejected commands. All 15 mutations were detected on macOS
and Docker Linux in debug and release. The macOS compiler records both
outcomes for all four selected command conditions. The final
reconciliation leaves 486 runtime and 7,514 tooling gaps. Worker startup,
native worker failures and the full peer status outcome matrix remain open.

### Study service startup

At `1d4bb13`, both Study startup modes observe the same reopened state.
The failure probes check the exact errors, preserved database bytes and
immediate lease reacquisition. After a peer-address parse failure, the
listener port can be bound again immediately. All 18 mutation controls
were detected in debug and release on macOS and Docker Linux.
Reconciliation leaves 468 runtime and 7,514 tooling gaps. The startup
ledger keeps worker lifecycle and the peer status outcome matrix open.
[Study service startup ledger](decisions/study-service-startup-current.md)

### Study outgoing retry and shutdown

At `cc7d291`, the paired peer test observes a local edit, failed connection,
successful retry, and repeat acknowledgment while B stays at revision 3
after its first commit. The failed connection reports zero text-mode
acknowledgments, and the JSON mode reports the native refusal. Both
workers quit after pushing is disabled, and B reopens with the acknowledged
state. All seven mutation controls were detected in debug and release on
macOS and Docker Linux. Reconciliation leaves 461 runtime and 7,514 tooling
gaps. Native join failures and incoming admission remain open.
[Outgoing peer status ledger](decisions/study-peer-status-current.md)

### Study incoming worker shutdown

At `2d87db3`, listener retry tests verify the three transient errors and
return the original fatal error. If a worker panics during shutdown, a
prior listener I/O failure keeps precedence. A worker panic during
active admission also stops the listener. The archive verifies nine
mutation controls in debug and release on macOS and Docker Linux.
Reconciliation leaves 445 runtime and 7,514 tooling gaps. Native thread
creation failure remains open.
[Incoming worker ledger](decisions/study-incoming-worker-current.md)

### Study session worker launch refusal

At `edc0ae4`, a scripted refusal at the session thread builder closes the
newly accepted socket and stops admission. The active session finishes
before return, and the original error survives. All ten incoming-worker
controls were detected in debug and release on macOS and Docker Linux.
Reconciliation records scoped evidence for all 17 admission decisions
and leaves 444 runtime and 7,514 tooling gaps. Native OS thread exhaustion
remains unobserved.
[Session worker launch ledger](decisions/study-worker-launch-current.md)

### Study service worker startup

At `2b3420f`, the two service workers start through the fallible thread
builder. If the outgoing launch fails, startup signals, wakes and joins the
receiver before returning the original error. The worker test also covers a
receiver panic during cleanup. Four new launch controls and seven existing
outgoing controls pass on macOS and Docker Linux in debug and release.
Reconciliation accounts for three new source records and leaves 444 runtime
and 7,514 tooling gaps. [Service worker launch ledger](decisions/study-service-launch-current.md)

### Study service worker shutdown

At `d7d0bf8`, shutdown joins both service workers before returning any
error. A receiver I/O error retains its original diagnostic when the
outgoing worker also panics. With a healthy receiver, an outgoing
panic reports a shutdown error. The prior ordering failed the focused
test with a scoped-thread panic. The five shutdown controls and all four
launch controls passed debug and release on macOS and Docker Linux.
Reconciliation leaves 439 runtime and 7,514 tooling gaps.
[Service shutdown ledger](decisions/study-service-shutdown-current.md)

### Study Windows fixture corrections

The two Windows jobs at PR #82 head `e990a9f` found the same failures.
The startup fixture had assumed Unix credential creation, and the
outgoing fixture had assumed a closed-port probe always returned
connection refusal. At `45ad8f2`, the test verifies the Windows keygen
refusal. The retry probe uses one retained listener and a controlled EOF
before retrying with normal authenticated exchanges. Both local platforms
passed the tests and eight selected controls in both profiles. The
Windows tests also cross-linked in both profiles. Native Windows on PR
#82 head `fc05d80` confirmed that both previously failing tests pass in
debug and release with the minimum Rust toolchain.
[Windows fixture ledger](decisions/study-windows-fixtures-current.md)

### Study authenticated receive interruption

At `32a232d`, an authenticated disconnect before the offer preserves
the receiver's revision 2 bytes and reports the original replication
error. The same service accepts a later authenticated retry and
acknowledges seven minutes at revision 3. Reopening confirms that state.
Both receive controls and all seven existing outgoing controls were
detected on macOS and Docker Linux in debug and release. The Windows
debug tests cross-linked. Reconciliation leaves 438 runtime and 7,514
tooling gaps. [Authenticated receive ledger](decisions/study-receive-current.md)

### Coordinator connection handoff

At `c4bab48`, closing the request queue, missing the admission deadline,
losing the admission sender and losing the reply sender each preserve
their I/O outcome and send no reply. A live dispatcher can still deliver
one complete response. The existing queue capacity test continues to
verify the `Busy` response and preserves the pending requests.

Both coordinator profiles passed all 43 ordinary tests and seven
selected controls on macOS and Docker Linux. The Windows oracle still
checks the 32 established controls. Both new Windows debug test targets
cross-linked. Reconciliation leaves 434 runtime and 7,514 tooling gaps.
[Connection handoff ledger](decisions/coordinator-connection-handoff-current.md)

### Credential-file admission and Study listener retirement

At `3dc33ce`, both network CLIs preserve missing-file errors and
exercise the regular-file, exact-size and Unix private-mode rules.
The Study shutdown test observes the disposition of a pending client
already queued on its own listener. A controlled competing listener
reproduces the former macOS ephemeral-port assertion failure.

macOS and ext4 Docker Linux pass debug and release, including 28
selected mutations per campaign. Both apps' Windows debug targets
cross-link. The final source ledger preserves the eight prior Study
admission decisions and leaves 422 runtime and 7,514 tooling gaps.
[Credential-file ledger](decisions/credential-file-admission-current.md),
[listener retirement ledger](decisions/study-listener-retirement-current.md)

### Snapshot follower startup diagnostics

At `350591c`, a closed readiness pipe returns a local-command I/O error
before the server accepts a connection. An occupied address reports
the native listen error. After either failure, status reopens the
same durable receipt and the manifest and selected image match byte
for byte. A healthy restart returns the same receipt to an authenticated poll.

The snapshot CLI and core replication suites passed both profiles
on macOS and ext4 Docker Linux. Both hosts detected seven controls
in each profile. Windows debug targets cross-linked. Reconciliation
leaves 420 runtime and 7,514 tooling gaps.
[Snapshot startup ledger](decisions/snapshot-readiness-current.md)

### Study receive and Windows file lease

PR #82 at `f513546` failed the online raw-file comparison on Windows
with sharing violation 32 while the receiver held its exclusive lease.
At `bbe1fcd`, the fixture compares bytes after shutdown and independently
verifies that the live receiver accepts an authenticated retry.
macOS and Docker Linux/ext4 passed the application tests and six selected
controls in both profiles. Windows debug and release targets cross-linked.
The runtime ledger remains at 420 gaps.
[Study receive ledger](decisions/study-receive-current.md#windows-lease-regression)

The full native Windows workspace job reproduced the same test and
sharing violation on that head.
[Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45704523143/job/139522941821)

### Snapshot command output and receipt reporting

At `23f1b30`, help, describe and poll use the fallible report writer.
A failed local poll report stops before dialing. A failed receipt flush
preserves the verified receipt, which a fresh read-only poll recovers.
The regression observes local revision 5 and follower revision 4 in
separate lines and compares the follower manifest byte for byte.
Both profiles passed on macOS and Docker Linux/ext4 with twelve controls,
and the Windows debug targets cross-linked. The ledger has 419 runtime
and 7,514 tooling gaps.
[Command output ledger](decisions/snapshot-command-output-current.md)

### Snapshot retry and notice output

At `10151aa`, a failed retry notice leaves the authenticated transfer
and its attempt limit intact. The retry predicate has independent
permanent-error and exhausted-attempt controls. An interrupted
authenticated exchange reconnects with the same export, and the
receiver reopens with the exact durable receipt and retained root.

Both profiles passed on macOS and Docker Linux/ext4, including 15
selected controls. Five Windows debug targets cross-linked.
Reconciliation leaves 414 runtime and 7,514 tooling gaps.
[Retry ledger](decisions/snapshot-retry-current.md)

### Native Windows receive and readiness confirmation

PR #82 head `06fb27c` passed the minimum-Rust Windows job. Artifact
logs confirm the revised Study receive and listener-retirement tests
and the snapshot readiness regression in debug and release at the
exact tested merge. [Windows proof checksums](decisions/windows-msrv-06fb27c.sha256)

### Snapshot listener setup faults

At `0e633ce`, injected nonblocking and address-lookup failures retain
their listen diagnostics. Both close a queued TCP client, leave
readiness empty and preserve the selected image and manifest bytes.
Reopening confirms the same durable receipt and retained root.
macOS and Docker Linux/ext4 passed both profiles and 17 controls per
campaign. The Windows debug targets cross-linked. Reconciliation
leaves 412 runtime and 7,514 tooling gaps.
[Listener setup ledger](decisions/snapshot-listener-current.md)

The earlier Windows fix at `06fb27c` passed both the full workspace
and minimum-Rust jobs. The workspace log independently confirms the
Study receive, queued-listener and snapshot readiness tests in both
profiles. [Native workspace proof checksums](decisions/windows-native-06fb27c.sha256)

### Study listener setup faults

Study at `002973f` reports nonblocking setup and bound-address failures
under the listen phase with their original I/O errors. The regression
checks connection retirement, readiness and local command input, exact
database bytes and an independent reopen at revision 2. Debug and release
passed on macOS and Docker Linux/ext4, with 21 controls caught in each
campaign. Nine Windows x64 targets cross-linked in each profile. The
listener regression and its snapshot counterpart also passed both native
Windows profiles at PR #82 head `9e660e4`. Reconciliation leaves 410 runtime and 7,514
tooling gaps. [Study listener ledger](decisions/study-listener-current.md)

PR #82 head `06fb27c` finished with 28 passed checks and one skip.
The verified listener batch then pushed at `9e660e4`.
[Prior engine workflow](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45706498857)

### Study protocol in the standalone fuzz workspace

At `8b33e8c`, the mutation runner selects exact library tests under
the locked standalone manifest. The tests cover enrollment bytes,
native argument encoding, original command errors and atomic rollback
after a partial draft edit, including register exhaustion. The Study
application and standalone fuzz library passed on macOS and Docker
Linux/ext4 in debug and release, with all 17 controls caught per
campaign. Windows x64 cross-linking passed for both targets and profiles.
Four standalone protocol records remain open, and reconciliation leaves
410 runtime and 7,498 tooling gaps overall.
[Study protocol ledger](decisions/study-protocol-current.md)

### Coordinator legacy receipts in both test targets

At `de72035`, the coordinator and standalone fuzz library exercise
the same request ID, receipt shape, revision, binding, stale retry and
capacity controls. The malformed cases preserve the current revision,
counter and receipt bytes. macOS and Docker Linux/ext4 passed both
profiles and caught all 26 named controls in each. Three Windows x64
test targets cross-linked in both profiles, with native execution open.
Reconciliation closes 12 records in each source context and leaves
398 runtime and 7,486 tooling gaps.
[Coordinator receipt ledger](decisions/coordinator-legacy-receipts-current.md)

### APFS busy image cleanup

The hosted macOS maintenance job at `9e660e4` exhausted five ordinary
detach attempts with status 16. At `087f4a9`, the private-image probe
reproduces the old failure and succeeds after releasing the holder.
Both local profiles pass the retry and ballast tests. The local
near-cap copy, exchange and cleanup workflows pass and retire all
three images. On hosted macOS at `d6feb73` the exchange image returned
busy once during detach, then detached successfully and was removed.
The near-cap and cleanup artifacts also confirmed image removal and
the expected state after kernel ENOSPC.
Reconciliation leaves 398 runtime and 7,485 tooling gaps after removal
of the superseded retry guard.
[APFS detach ledger](decisions/apfs-detach-current.md)

### Coordinator legacy commit failure and recovery

At `29286d9`, both legacy write commands preserve their original
lookup, parse and draft-limit errors. The identified write sweep fails
each recorded commit I/O under both simulator crash policies. Fresh
opens see revision 4 with neither change or revision 5 with both the
new counter and receipt. Retrying reaches revision 5 exactly once
and preserves the original receipt in the retained revision 3 root.

Both profiles on macOS and Docker Linux/ext4 detected all 34 named
controls across the two Cargo targets. Three Windows x64 test
binaries cross-linked in both profiles, with native execution open.
Reconciliation leaves 381 runtime and 7,468 tooling gaps.
[Coordinator commit ledger](decisions/coordinator-legacy-commit-current.md)

PR #82 head `9e660e4` finished with 27 passes, one skip and the
known APFS cleanup failure. The APFS repair and coordinator proof
were pushed together at `d6feb73`. The full check rollup at that head
finished with 28 passes and one skip, including native macOS, native
Windows, ThreadSanitizer and bounded fuzzing.
[Earlier CI run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45714156600)
[Repair CI run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45720630585)

### Snapshot follower offline maintenance

At `16ad28e`, a manifest metadata failure reports `storage_verify`
from `status` or `storage_maintenance` from compaction. Pre-compaction
failure skips replacement. Post-compaction failure suppresses the CLI
receipt even after the manifest is successfully shortened. The
regressions verify exact current image bytes, the revision 4 durable
receipt and retained revision 2 after reopening.

macOS and Docker Linux/ext4 passed debug and release, with all 22 named
controls caught in each campaign. Five Windows x64 test binaries
cross-linked in each profile. Native Windows execution remains open.
Reconciliation leaves 362 runtime and 7,468 tooling gaps.
[Snapshot offline maintenance ledger](decisions/snapshot-offline-maintenance-current.md)

### Snapshot network command admission

At `32c695e`, the tests cover 25 propagation sites across `serve`,
`ship`, `ship-captured`, `poll`, and their shared credential loader.
Identity, native address encoding, socket syntax, option, credential,
pin and storage failures preserve their expected diagnostics. Fresh
open verifies the same durable receipt at revision 4 and retained
revision 2, with exact manifest and selected image bytes.

The macOS and Docker Linux/ext4 debug and release campaigns caught
all 25 controls in each profile. Five Windows x64 binaries cross-linked
per profile. Native Windows execution remains open for this source.
Reconciliation leaves 337 runtime and 7,468 tooling gaps.
[Snapshot network admission ledger](decisions/snapshot-network-admission-current.md)

### Snapshot capture, poll and delivery results

At `f9ba262`, capture reuses the shared report writer and preserves both
output lines and I/O error phases. The regression covers an occupied
descriptor and a reopenable export with both roots, refused connections,
interrupted authenticated polls and the two delivery diagnostic modes.
Reopening after a lost reply verifies the original durable receipt.

macOS and Docker Linux/ext4 passed debug and release and caught all
10 controls in each campaign. Five Windows x64 executables cross-linked
per profile. Native Windows execution remains open for this source.
The review accounts for all 103 source records in the native CLI
dispatcher, including two caller invariants. Reconciliation leaves
326 runtime and 7,468 tooling gaps across the repository.
[Snapshot command effects ledger](decisions/snapshot-command-effects-current.md)

### Snapshot listener admission scheduling

At `1662c2f`, deterministic cases exercise readiness and accept retries,
preservation of native errors, launch refusal, bounded handshake and ready
queues, and panic precedence during worker retirement. The tests verify
socket closure and join real threads. macOS and Docker Linux/ext4 passed
debug and release and caught all 18 controls per campaign. Five Windows
x64 executables cross-linked per profile. Native execution remains open.

The review reconciles 18 of the 29 listener admission records. The remaining
11 track specific scheduler interleavings and the native follower recovery
path. Reconciliation leaves 308 runtime and 7,468 tooling gaps across the
repository. [Snapshot listener admission ledger](decisions/snapshot-admission-scheduling-current.md)

### Snapshot admission drain and recovery exit

At `f2eaaa6`, real scoped threads exercise follower exit during readiness,
accept-loop and drain panic propagation, and the independent conditions
for draining, pausing and cancellation. Both macOS and Docker Linux/ext4
profiles caught all 28 portable controls. A separate native Linux ENOSPC
run caught the omitted recovery exit in both profiles. It verified exact
bytes and the retained root at the old revision 4 receipt, then retry and
repeat delivery at revision 5 after space was freed.

All 29 listener admission decisions have a source disposition. The full
snapshot CLI runtime group has no individually unclassified records.
Across the repository, 297 runtime and 7,468 tooling gaps remain.
[Snapshot admission retirement ledger](decisions/snapshot-admission-retirement-current.md)

### Portable snapshot credentials in the Windows test fixture

The `4f6359c` batch reached PR #82 after the preceding head cleared its
checks. Its Windows MSVC job exposed a Unix-only keygen call in the
network admission fixture. The repair at `718f8f5` uses the existing
portable fixture helper. macOS and Docker Linux/ext4 passed in both
profiles and caught all 25 affected controls per campaign. Five Windows
x64 test executables cross-linked per profile. Native execution on the
corrected source remains open.
[Snapshot network admission ledger](decisions/snapshot-network-admission-current.md#windows-fixture-correction)

### Shared TLS deadlines and cancellation

At `88e202c`, the snapshot and Study CLIs independently exercise their
shared transport's absolute cutoff, cancellation, polling slices and
retry guard. The tests verify both retryable errors, preservation of a
terminal error and its message, and the cutoff for already buffered
plaintext. Both macOS and Docker Linux/ext4 profiles passed and detected
all 26 controls, 13 for each binary. Both Windows x64 unit-test
executables cross-linked per profile. Native execution remains open.

The review reconciles 24 runtime records. The native timeout setters
and the monthly-workload example retain their own open records.
Repository reconciliation leaves 273 runtime and 7,468 tooling gaps.
[Shared TLS deadline ledger](decisions/shared-tls-deadline-current.md)

### Shared TLS configuration and credential loading

At `4255b32`, both CLIs verify credential creation and loading errors,
preservation of Rustls configuration errors, propagation of socket refusal,
and rejection when the pinned certificate is present behind a different
leaf. macOS and Docker Linux/ext4 passed debug and release and caught all
16 controls per campaign. Both Windows x64 unit-test executables
cross-linked per profile. Native execution remains open for this source.

The review accounts for 20 runtime records. The later entropy-dependent
server key setup and unmeasured native file and socket failures retain
their open records. Repository reconciliation leaves 253 runtime and
7,468 tooling gaps. [Shared TLS configuration ledger](decisions/shared-tls-config-current.md)

### Sequenced coordinator startup and admission

At `e9e3c34`, every simulated initialization I/O failure checks the original
error, the acknowledged revision and the durable revision after reopen.
Startup accepts revision 3 with both seeded rows. Revisions 0–2 and invalid
markers or counters preserve specific errors and exact durable bytes. Three
independent limit failures leave both collections empty at revision 2.

Each macOS and Docker Linux/ext4 profile passed 33 unit tests, 16 integration
tests and all 12 named controls. The standalone coordinator replay also passed
15 tests per profile on macOS. Two Windows x64 unit and integration executables
cross-linked per profile. Native execution remains open for this source.
Reconciliation covers 12 runtime records and leaves 241 runtime and 7,468
tooling gaps. [Sequenced startup ledger](decisions/coordinator-sequenced-startup-current.md)

### Native snapshot export overlap under delayed writes

The Windows minimum-Rust run at `6f0b013` reached the first destination
sync pause and timed out awaiting four source publications. The `f7d1db3`
fixture uses a bounded watchdog and records source progress before release.
A delayed writer reproduces the old timeout and passes with the revised
fixture. A deliberately held source lock still makes the overlap assertion
fail. Both macOS and Docker Linux/ext4 profiles passed 11 replication tests
and caught all nine controls. The Windows x64 test executable linked per
profile. At `0f15e45`, the hosted Windows minimum-Rust job passed and
its archived debug and release logs confirm the overlap test ran.
[Native overlap qualification](replication-operations.md#native-overlap-watchdog)

### Sequenced submission failures and retry

At `8ac7503`, a sequenced write at the maximum acknowledged revision
returns `Exhausted`. A selected allocator refusal and four separate draft
limits preserve the prior rows and allow a later retry. Forks of the same
durable image verify unchecked, matching and mismatching predecessors.
The earlier retirement fault sweep continues to verify complete reopened
counter and receipt pairs.

Each macOS and Docker Linux/ext4 profile passed 54 coordinator, four
logical and 48 standalone fuzz-library tests. All 26 controls were caught,
including both compilation contexts for the same source. Three Windows
x64 test executables linked per profile. Native execution remains pending.
Reconciliation covers another 15 runtime and 10 tooling records and leaves
226 runtime and 7,458 tooling gaps.
[Sequenced submission ledger](decisions/coordinator-sequenced-submit-current.md)

### Sequenced request parsing and receipt lookup

At `11a32db`, invalid operands and foreign storage identities preserve the
specific errors at each command boundary. Lookup distinguishes a missing
collection, an empty slot and a corrupt receipt. A refused initial counter
allocation leaves both collections empty at revision 2 after reopen.

Each macOS and Docker Linux/ext4 profile passed 59 coordinator and 53
standalone fuzz-library tests. The coordinator caught all 28 new and six
existing receipt controls. Three Windows x64 test executables cross-linked
per profile, with native execution pending. The sequenced source file has
no unclassified runtime decisions. Repository reconciliation leaves 192
runtime and 7,458 tooling gaps.
[Sequenced request and lookup ledger](decisions/coordinator-sequenced-requests-current.md)

### Coordinator command line and native startup

At `2b204c9`, the coordinator verifies command and flag pairs, error
precedence at startup, configuration parsing and client line framing.
Both initializers preserve an existing image on rejection. A failed
profile check or bind emits no readiness line. Expired reply input remains
available to a later read with a live deadline.

Each macOS and Docker Linux/ext4 profile passed 64 tests and all 44 mutation
controls. Two Windows x64 test executables linked per profile. Native
execution of this batch remains pending. Another 48 runtime records have
source dispositions, leaving 144 runtime and 7,458 tooling gaps.
[Coordinator native CLI ledger](decisions/coordinator-cli-native-current.md)

### Coordinator connection lifecycle and shutdown

At `b3a2a18`, the coordinator tests readiness and accept retries,
shutdown before and after readiness, worker reaping and join error
precedence, and capacity and framing boundaries. A closed readiness pipe
returns the original error and releases the database lease. The next
writer reopens revision 2 with the same image bytes.

Each macOS and Docker Linux/ext4 profile passed 71 coordinator tests and
caught all 24 named controls. Both Windows x64 test executables linked
per profile. The nine scoped lifecycle tests later passed on native
Windows at PR #82 head `908f3c5`. The audit accounts for 20 runtime
records, including three introduced by the
refactor, and leaves 127 runtime and 7,458 tooling gaps.
[Coordinator lifecycle ledger](decisions/coordinator-service-lifecycle-current.md)

### Legacy coordinator protocol boundaries

At `e25f2f9`, the coordinator verifies frame termination, partial read
errors, command shape and the identifier alternatives. Three selected
allocator refusals preserve the prior receipt and the exact durable image.
A retry commits once and replays after reopen. An imported maximum
revision rejects a new ID with Exhausted and still replays an existing
receipt.

Each macOS and Docker Linux/ext4 profile passed 73 coordinator tests,
55 standalone fuzz-library tests and all 40 mutation controls across
both targets. Three Windows x64 test executables linked in each profile.
The five scoped coordinator protocol tests later passed on native
Windows at PR #82 head `908f3c5`. Standalone native execution remains
pending. The audit closes 15 runtime and 17 tooling records, leaving
112 runtime and 7,441 tooling gaps.
[Legacy protocol ledger](decisions/coordinator-legacy-boundaries-current.md)

### Coordinator initialization and incomplete image admission

At `8040d89`, both commands use a shared native create-file boundary.
The legacy simulator faults every observed I/O operation in collection
creation and counter seeding. Fresh recovery sees revision 0 with no
collection, revision 1 with an empty collection or revision 2 with one
counter. A refused allocation and a zero-write draft budget each leave
the exact collection-only image. The native CLI rejects both incomplete
roots before binding and preserves their bytes.

Both macOS and Docker Linux/ext4 profiles passed 131 tests and caught
all 48 startup and CLI mutations. Three Windows x64 test executables
linked per profile. Native execution remains pending for this source.
The audit leaves 107 runtime and 7,441 tooling gaps.
[Initialization ledger](decisions/coordinator-initialization-current.md)

PR #82 head `0f15e45` completed 28 successful checks and one skip before
the legacy protocol batch was pushed.
[Engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45739241636)
and [bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/45739241641).

### Coordinator credential and client I/O

At `bce6c3b`, open, opened-handle metadata, bounded read, write-timeout
setup and both request writes preserve the injected native error kind
and diagnostic. A handle reporting a directory is refused before
reading. A real closed stdout pipe stops the client before its second
command reaches the server. The exact database bytes reopen at revision 2.

Each macOS and Docker Linux/ext4 profile passed 133 tests and caught all
57 named mutations. Three Windows x64 test executables linked per profile.
Native execution for this source remains pending. All native CLI source
records now have dispositions. The audit leaves 99 runtime and 7,441
tooling gaps across the repository.
[Coordinator I/O ledger](decisions/coordinator-client-io-current.md)

### Coordinator service setup, listener faults and shutdown

At `9a403fa`, injected registration, setup and launch refusals preserve
their diagnostics. The listener closes and joins live workers after an
accept error, a worker panic or a refused connection launch. A failed
nonblocking setter skips the Busy response. A deadline expiring after
framing disconnects admission. The native process logs a malformed
request, continues to serve, and preserves the exact database image.

Each macOS and Docker Linux/ext4 profile passed 141 tests and caught
all 35 service mutations. Three Windows x64 test executables linked
per profile. Native execution remains pending. All source records in
the service module have dispositions. The audit leaves 87 runtime and
7,441 tooling gaps across the repository.
[Service error ledger](decisions/coordinator-service-errors-current.md)

### Platform stop and shared listener readiness

At `6855f58`, each listener binary verifies native idle and ready sockets
and both poll status decoders. The coordinator's Unix registration tests
verify rollback after a failed second install and removal of both real
handlers after a normal drop. Portable tests cover detached and attached
console registration, both supported events and conditional removal.

Each profile passed 166 tests on macOS and 167 on Docker Linux/ext4.
Both hosts caught all 12 mutations. Seven Windows x64 test executables
linked per profile. Native Windows execution is pending. The audit leaves
76 runtime gaps in shared TLS and Windows storage, with 7,441 tooling gaps.
[Platform signals ledger](decisions/coordinator-platform-signals-current.md)

### Shared TLS credential file I/O

At `c6869a2`, certificate generation, both credential reads and Unix
key creation preserve injected errors. An opened nonregular handle is
rejected before reading. Creation stops at the first failed file stage
and leaves the verified on-disk prefix. The Study binary, snapshot binary
and live-month example exercise the shared source independently.

Each profile passed 175 tests on macOS and 176 on Docker Linux/ext4.
Both hosts caught all 54 mutations. Ten Windows x64 test executables
linked in both profiles. Native Windows execution is pending.
The batch reconciles 18 runtime and 18 tooling records. The audit leaves
58 runtime and 7,423 tooling gaps.
[Credential I/O ledger](decisions/shared-tls-credential-io-current.md)

### Shared TLS handshake admission

At `0fe8b54`, both endpoints preserve the original first I/O failure.
The unfinished handshake and pending-write conditions reject independently.
A finished connection with the wrong application pin or absent ALPN returns
the corresponding diagnostic. Each of the three TLS targets exercises both
endpoint roles.

Each profile passed 181 tests on macOS and 182 on Docker Linux/ext4.
Both hosts caught all 30 mutations. Ten Windows x64 test executables
linked per profile. Native Windows execution is pending. The batch
reconciles 20 runtime and 10 tooling records. The current audit leaves
38 runtime and 7,413 tooling gaps.
[Handshake admission ledger](decisions/shared-tls-handshake-current.md)

### Shared TLS session and socket setup

At `0cd752b`, both roles preserve errors from the Rustls constructor, socket
I/O before the handshake and the final deadline after the handshake. The
server also preserves configuration and blocking-mode errors. Read and
write use the same tested timeout setup before their socket operation.

Each profile passed 196 tests on macOS and 197 on Docker Linux/ext4.
Both hosts caught all 46 mutations. Ten Windows x64 test executables
linked per profile. Native Windows execution is pending. The audit
reconciles all shared TLS source records and leaves 18 runtime gaps in
Windows storage and 7,384 tooling gaps.
[Session and transport ledger](decisions/shared-tls-transport-current.md)

### Windows parent and leaf open flow

At `ee67459`, the Windows adapter calls the tested open sequence for
parent lookup, canonicalization, directory lease, volume admission and
exclusive leaf open. Scripted cases preserve each stage error, record
which calls run and release every handle acquired before the failure.
The healthy paths check the access and share modes for all three factories.

Each profile passed 291 tests on macOS and 301 on Docker Linux/ext4,
including the two golden images. Both hosts caught all 12 mutations.
Three Windows x64 test executables linked per profile. The six native
path-entry records remain open until their tests run on Windows. The
audit also retains 7,384 tooling gaps.
[Windows open-flow ledger](decisions/windows-open-flow-current.md)

### Supervisor result classification

At `24b6e34`, ordinary success, expected failure and clean stop
each have independent predicate checks. Each profile passed 22 tests
and detected all 17 mutations on macOS and Docker Linux/ext4.
The audit closes 14 tooling records and leaves 7,370 tooling gaps.
[Supervisor result ledger](decisions/supervisor-result-pairs-current.md)

### TLS connection-refusal fixture

The Ubuntu job at `c44c26d` received ConnectionReset after the
refusal test released its port. Rebinding the same port reproduced
the failure locally. At `9e50334`, the fixture supplies a refusal at
the socket-opening boundary and checks its kind, diagnostic, address
and timeout. Existing loopback tests cover native dialing.

The corrected source passed 196 macOS and 197 Docker Linux tests per
profile, including each binary and the live-month example. Both
platforms caught all three refusal mutations in both profiles.
[Socket-refusal ledger](decisions/tls-connect-refusal-current.md)

The native Ubuntu follow-up at `9e5ebee` passed the refusal test in both
Study and snapshot binaries in both profiles. The captured job log and
its checkout identity verify those four results.
[Hosted socket-refusal checksums](decisions/hosted-tls-refusal-9e5ebee.sha256)

### Native Windows path entry

The exact `c44c26d` tree passed the drive-prefix and early-path
regressions in debug and release on the hosted Windows x64 system.
This closes the six open native path-entry records and reconciles all
runtime source records. The remaining assurance gates include tooling,
compiler MC/DC, generated code and release qualification.
[Windows path-entry ledger](decisions/windows-native-path-entry-current.md)

### Supervisor output and Study retry diagnostics

The supervisor output and trace batch exercises initial and final
reports, shared and distinct output paths, spawn errors and trace
qualification. All 12 controls pass in both profiles on macOS and Docker
Linux. The source reconciliation leaves 7,357 tooling gaps.
[Supervisor output ledger](decisions/supervisor-output-flow-current.md)

The separate Study batch records socket and storage context when an
authenticated retry fails. Both Unix test matrices and all six named
controls pass. The original Windows minimum-Rust release failure still
requires native follow-up.
[Study retry ledger](decisions/study-retry-diagnostic-current.md)

### Linux supervisor process identity

The process-identity batch verifies the first malformed-field diagnostic,
each reaped-identity condition and the observer's live procfs identity.
Docker Linux caught all 23 mutations in both profiles. The reconciliation
closes 14 tooling records and leaves 7,343 tooling gaps.
[Process-identity ledger](decisions/supervisor-proc-identity-current.md)

### Supervisor response delivery and Windows retry follow-up

The supervisor CLI now detects failures delivering its JSON response even
when the child succeeded and cleanup was verified. macOS and Docker Linux
caught both response-delivery mutations in debug and release.
[Supervisor response ledger](decisions/supervisor-cli-response-current.md)

The targeted Windows rerun passed debug and release on the original
tree. The initial retry error's operation remains unresolved.
[Windows rerun evidence checksums](decisions/windows-msrv-retry-c44c26d-attempt2.sha256)

### Trace log evidence and hosted fuzz smoke

The trace runner rejects a missing output digest while preserving the
recorded exit and process cleanup. Both Unix hosts caught all six directed
mutations in both profiles, including either missing log and the original
admission error. The audit now has 7,340 tooling gaps.
[Trace log evidence ledger](decisions/trace-log-evidence-current.md)

The hosted `9e5ebee` smoke run passed all 22 fuzz targets and 55 debug
replay tests. Its restored evidence independently reproduces all 20,842
observed executions. Release candidate fuzz qualification remains open.
[Hosted fuzz evidence checksums](decisions/hosted-fuzz-9e5ebee.sha256)

The same pushed head passed its Windows x64 minimum-Rust job. The
restored artifacts bind all four package masks, the 30-case trace and
Odin publication and NTFS exhaustion reports to the exact DLL. The
Study retry regression passed in both profiles.
[Hosted Windows MSRV evidence checksums](decisions/hosted-windows-msrv-9e5ebee.sha256)

### Near-cap cache forks and fresh opens

The [cache checkpoint](serialization-cache-forks.md) verifies all 64 data
revisions for two DAG shapes at 90.59% and 99.19% of the image cap on macOS
and Docker Linux/ext4. Fresh opens build 193 or 1,601 VALUE index entries
and 64 DATA entries. Metadata publication copies neither cache. Reusing an
existing value forks only DATA, and an equal newly allocated value forks
both. Twelve opposite-platform replays from identical seeds reproduce the
same file bytes through reopen. The workload records 84 clean timing
samples and all 20 debug/release engine regression results.

The new example adds 28 tooling decisions. The audit reconciles 10,802
source decisions, with 7,368 tooling gaps and zero unresolved runtime
source records. Representative deployment workloads and accepted budgets
remain R3 gates.
[Restored archive checksums](decisions/cache-forks-7aebd5d.sha256)

### Linux primary and restored macOS follower

The [reverse snapshot lane](live-replication-month.md#linux-primary-and-macos-follower-at-9f942db)
runs 66 authenticated exchanges, including four lost-reply reconciliations
and three commands against a fresh copy of the follower. The restored
macOS service returns the same revision-93 receipt before and after a
duplicate shipment. Both native filesystems verify all 31 retained views
and the exact exported image. The rehearsal covers the proposed direction
on one development host. Intended operator accounts, deployment hardware
and off-machine evidence custody remain open.
[Restored archive checksums](decisions/snapshot-linux-primary-9f942db.sha256)

### Same-source arm64 delivery and archive restore

At `1f3f42a`, all eight macOS/arm64 and Docker Linux/arm64 packages pass
the four feature profiles. Their combined packages pass the 134-cell trace,
and all 24 restored C, C++ and Odin consumers load the exact extracted
library. The source, package and notice hashes verify from a portable archive.
All 14 lock blobs match the prior R6 review. R7 still requires the final
same-source x64 lanes and an off-machine restore.
[Private delivery and hosted CI evidence](delivery-checkpoint-1f3f42a.md)

### Compatibility and stable replay at 1f3f42a

The [five compatibility profiles](compatibility-1f3f42a.md) pass native
macOS and Docker Linux with the selected old endpoints. The Study source
guard now admits the reviewed protocol file pair whose changes are confined
to the test module. Both hosts detect three guard mutations in both
profiles. Fresh extraction verifies 1,110 profile artifacts and the four
55-test stable replay runs with 253 unchanged seeds. Exact native Windows
compatibility and the production version window remain R4 requirements.

### Extended ASan at 1f3f42a

The [extended campaign](fuzz-qualification-1f3f42a.md) exercises all 22
targets on the same commit as the arm64 delivery and compatibility runs.
It completed 1,425,865 executions. Fresh extraction verifies all 22
binaries, the 253 original seeds and each terminal count. The final
release source and off-machine recovery remain R7 requirements.

### Four-platform private delivery at 2596c57

The [same-source delivery checkpoint](delivery-checkpoint-2596c57.md)
verifies sixteen packages across macOS and Linux arm64, Linux x64 and
Windows x64. Both restore verifiers agree on the package, trace, bounded
fuzz and benchmark results. Fresh x64 recovery evidence identifies the
exact delivered libraries and verifies retained state and retry after
real full-storage errors. The final release freeze, deployment acceptance
and off-machine proof custody remain open.

### Custom ByteStore conformance

The [public adapter test](bytestore-conformance.md) runs the same lifecycle
against an independent short-transfer adapter and the native file adapter.
Six failed-flush schedules and a successful commit verify the current and
retained data from durable bytes. Both profiles passed on macOS/APFS and
Docker Linux/ext4, and both affected integration targets cross-checked for
Windows. Native Windows execution of this batch and conformance for each
additional adapter and deployed device remain R5 requirements.

### R1 compaction drain failures

The simulator test in [packed_blobs](../tests/packed_blobs.rs) exercises two
error-propagation sites in the fresh-copy encoder on base `291a9be`.

| Ledger control | Pending bytes | Next operation on success |
| --- | ---: | --- |
| COMPACT-DRAIN-BLOB | 12,288 | Relocate the second external BLOB |
| COMPACT-DRAIN-PUBLICATION | 20,480 | Publish the image containing COMMIT |

At each site a 19-byte short write resumes and matches the entire direct-write
image. A durable 4,115-byte tear returns `Io` at the last destination I/O.
After a crash that persists all writes, the incomplete destination fails to
open. The reopened source and a fresh, byte-identical retry preserve current
revision 4, retained revision 2, the bookmark ID and both 8,000-byte payloads.

Rust 1.100.0 on macOS detected all four `r1-compact-drain-` mutations in
debug and release. Skipping either drain made the healthy copy return
`Corrupt`. Ignoring either error made the torn copy return `Corrupt` instead
of `Io`. These are source-level propagation controls. R1 remains open for
other decisions and compiler coverage.

### R1 compaction write-window boundaries

The encoder uses one guard to drain a pending prefix and another to decide
whether the next object can be buffered. With an 8,192-byte window, the
following pairs exercise equality and the first byte beyond each boundary.

| Pending prefix | Object size | Bytes written before the final drain | Bytes still pending |
| ---: | ---: | ---: | ---: |
| 4,096 | 4,096 | 0 | 8,192 |
| 4,096 | 4,097 | 4,096 | 4,097 |
| 0 | 8,192 | 0 | 8,192 |
| 0 | 8,193 | 8,193 | 0 |

Each case checks the concatenated bytes after draining. The first pair keeps
the object eligible for buffering while varying its size against the remaining
space. The second starts empty and distinguishes buffering from a direct
write by checking the cursor and pending byte count. The two
`r1-compact-window-` mutations change the equality behavior independently.
Rust 1.100.0 on macOS caught both mutations in debug and release. The
existing tight-budget fallback, torn-write recovery and direct-versus-batched
image comparison also passed.

### R1 compaction buffer admission and allocation fallback

The fresh-copy tests bind seven source decisions across buffer setup, draining,
and writing directly. The window cases cover a 4,096-byte hint, a 4,097-byte
hint, and a hint above the 64 KiB cap. Both an empty drain and a drain with
pending data check the resulting cursor and bytes.

| Condition | Observed result |
| --- | --- |
| Selected allocator refuses the first reservation | Return `OutOfMemory` with the cursor, prefix and window intact |
| A second object exceeds the live-byte budget | Drain the first object, release its allocation, disable batching and write the second directly |
| Draining fails at the budget limit or when rolling over a full window | Return `Io` with the original cursor and prefix available |
| The second nonempty direct write fails | Return `Io` with the cursor immediately after the first successful write |

The existing torn-write and fresh-retry fixture independently checks exact copy
bytes and reopens both current and retained roots. The two checked cursor
increments following successful `write_all` share its offset bound: that helper
checks every increment before returning success. The fixed three-part loops
and allocator result match have behavioral coverage; they carry no compiler
MC/DC claim. The registry prefixes are `r1-compact-buffer-` and
`r1-compact-fallback-`.

### R1 shared BLOB relocation during compaction

The shared-BLOB fixture reopens the current and retained roots and compares
their 8,000-byte values. It also counts BLOB headers in the compacted image:
two distinct leaves referencing one source extent must produce one stored
BLOB. Forcing every relocation lookup to miss causes backup verification to
return `Corrupt` before the physical count is checked. The complete buffering, fallback and shared-BLOB batch has twelve
named mutations, each checked in debug and release on macOS with Rust 1.100.0.

### R1 packed leaf and branch relocation

The shared-page fixture exercises a cache miss on first copying each page and a
hit when a retained root refers to the same source offset. After one edit to
1,152 keys, the compacted graph has exactly one additional leaf and one
additional branch. The total image grows by four 4 KiB regions, including the
DATA and retained-catalog pages. Reopen checks every value under both roots,
including the old and replacement values of key 550. Independently forcing
every leaf lookup or every branch lookup to miss makes backup return
`Corrupt` during its own verification.

A simulator fixture locates each page type from a healthy compacted image and
injects a destination I/O error at its header write. The failed trace ends at
that write and the persisted partial destination fails to reopen. A fresh retry
matches the entire healthy image and reopens with current revision 4 and
retained revision 2, including both 8,000-byte BLOB values. The four named
`r1-page-reuse-` controls cover the two lookup decisions and the two write
error propagation sites.
Rust 1.100.0 on macOS caught all four mutations in debug and release. The
regular tests in both affected integration targets passed in both profiles.

### R1 packed-tree compaction and BLOB validation

The six commits based on `cb4cfe1` cover packed-tree allocations, relocation
indexes, source and destination I/O, and three stages of BLOB validation. Each
commit ran its affected baseline and named mutations on macOS with Rust 1.100.0
in debug and release.

| Control prefix after `r1-packed-copy-` | Mutations | Observable outcome |
| --- | ---: | --- |
| `nodes-` | 6 | Failure to allocate branch or leaf lists, key bounds or shared nodes propagates as `OutOfMemory`. |
| `index-` | 4 | Pointer serialization and insertion into the leaf, branch and BLOB relocation indexes preserve allocation errors. |
| `io-` | 9 | A failed source read or destination tail write stops the copy with `Io` at the selected call. |
| `header-` | 8 | A malformed streamed header yields no callback. Nonzero padding is rejected before forwarding it. A final digest mismatch is detected after visiting the last chunk. |
| `bounds-` | 7 | The descriptor tag and length, inline threshold, checked header addition, alignment and source/destination capacity errors take their specified paths. |
| `read-` | 5 | Materialization checks object kind, payload length, stored digest, computed digest and padding independently. |

The allocation sweep counts allocations in a healthy operation, opens a fresh
source for each refusal, and includes success at the exact allowance. Each
failure preserves source bytes and live allocator usage. A fresh destination
retry matches the healthy copy byte for byte and returns both 8,000-byte values
at their current and retained revisions. The I/O sweep derives its schedules
from the healthy trace. At every selected failure the destination has issued
zero syncs and fails to reopen after all pending writes are persisted.

For the streamed header and materialized read, each five-condition OR decision
has one clean row and five rows with exactly one predicate true. The
materialization fixture reseals selected changes to keep the computed CRC
valid while testing a different field. For streamed padding, nonzero payload,
zero padding and nonzero padding independently exercise both conditions.
The source-level tables and propagation controls are in
[current-scope.json](decisions/current-scope.json).

The runtime gap count fell from 1,499 to 1,466. The ledger also lists
182 driver and 7,378 tooling gaps. R1 remains open. The engine library and
three affected integration targets passed 282 tests per profile, with six
opt-in tests skipped.

### R1 packed decoding, recovery and paged reads

This batch starts at `cd5f0b2`. Each group ran its unmodified baseline and
its named mutations with Rust 1.100.0 in debug and release on macOS.

| Group | What the test observes |
| --- | --- |
| Cursor errors | Every proper prefix of six valid value fixtures and one complete record returns `Corrupt`. Complete inputs succeed. An extra byte after a complete value is rejected. |
| Decoder limits | Test equality and first overflow for byte length, nesting depth and container arity. Check boolean values 1 and 2, map versus list, increasing keys, duplicate keys and descending keys. |
| Page cache | Vary lower bound, parent bound, alignment and region count independently. Exercise dense initialization, reuse, sparse lookup, saving and allocation refusal. |
| Nested encoding | Refuse each allocation during decode and encode. At the exact successful allowance, bytes, maps and nested lists reproduce the input wire bytes. |
| Leaf and branch recovery | Preserve failures when reading objects, validating inline values and BLOBs, copying key bounds, allocating nodes and inserting verified pages into the cache. |
| Collection recovery | Exercise both owned records and on-demand tree construction. Check row values, collection maps, recovered representations and retained roots. |
| Catalog recovery | Recover two bookmark IDs in separate catalog leaves. Exercise the recursive child read, child list, row list, retained head, referenced DATA and root. |
| Paged access | Check keys before, between and after stored keys, and verify point reads and ordered scans. Read and visitor errors stop the operation. Retrying a read returns the original value. |

The recovery sweep counts the actual allocations and simulator events before
injecting faults. The compacted fixture contained an 8,000-byte BLOB and an
inline unsigned row. Materialized recovery used 83 allocations and 37 reads.
On-demand recovery used 60 allocations and 31 reads. On each refused allocation
the engine released its temporary memory. On each read failure the trace
ended at the selected read. Both paths preserved the image bytes and recovered
the expected values at the full allocation allowance. These counts describe
this fixture and build. The tests derive their bounds from a healthy run.

All 87 named mutations were caught in each profile. The runtime gap count fell from 1,466 to 1,380, closing 86 records. The engine library and four storage integration targets passed 296 tests per profile, and the mutation registry check passed in both. Eight opt-in capacity workloads were skipped.

### R1 logical snapshot import and export

| Scope | Controls | Local checks |
| --- | ---: | --- |
| Logical wire reader and writer | 80 | Stop the writer at each byte allowance. Interrupt a nested row at every input byte using both EOF and an I/O error. Refuse every allocation in a successful decode and encode, check the live-byte balance, and reproduce the canonical bytes at the full allowance. |
| Streaming and file entry points | 36 | Refuse each write, checksum write and flush. Refuse each read through the final EOF probe for both V2 and extended restoration. Check staging cleanup after failure, retry the import, and compare the re-export against the original bytes, including the retained root. |
| Admission and trailer decisions | 24 | Exercise independent collection, row, bookmark, version, checksum, EOF and resource-limit conditions. Check the parser position on early rejection and independently exercise the final DATA membership check. |

The DATA membership regression supplies two valid DATA sections, at revisions 6 and 8. Both the current root and the bookmark reference revision 8. The declared count passes admission, so removing the unreferenced-DATA check admits the image and fails the test.

The reconciled inventory moves from 1,380 to **1,233 open runtime records**. The 140 named controls account for 140 records directly and cover seven overlapping short-circuit records. The driver and tooling inventories still have 182 and 7,378 gaps respectively. These are source-level decision pairs and error-propagation controls. Compiler-measured MC/DC remains a separate qualification step.

There are 65 open records in `src/storage/logical.rs` and 29 in `src/storage/logical/stream.rs`. They include paging and staging errors, platform-specific publication paths, and iterator and match decisions. The largest remaining groups are the physical codec (243) and packed writer (142).

On macOS with Rust 1.100.0, the three code commits caught 80, 36 and 36 named mutations respectively in both debug and release. The runner required a passing exact baseline and a failing exact test for each mutation. To repeat a group, run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-logical-wire-` and repeat with `--release`. The other two prefixes are `r1-logical-stream-` and `r1-logical-guards-`.

The engine library and the logical, logical stream, compaction and packed BLOB integration targets passed 297 tests per profile. All 12 mutation-registry tests passed per profile. The native paging benchmark and greater-than-1-GiB round trip were skipped. Formatting, strict Clippy and inventory reconciliation passed.

### R1 physical recovery, serialization and traversal

| Group | Named controls | Evidence |
| --- | ---: | --- |
| Physical recovery | 54 | Shorten each reachable one-region V2 VALUE, DATA and COMMIT payload at every byte, clear its padding and repair its checksum. Repeat for packed leaves, branches, DATA, catalog pages and COMMIT. Both materialized and paged recovery reject the images. A separate checksum test exercises an error reading the underlying value object. |
| Serialization and page copying | 72 | Encode current and retained roots into fresh V2 and extended images. For each source format, use both owned and paged recovery. Refuse each allocation, require the original error and live-byte count, then retry at the full allowance. Verify identical append bytes and reopen the rebuilt database for a canonical logical export. Path-copy, staged import and BLOB tests cover additional read and write errors. |
| Traversal | 66 | Suppress individual loops over checksum words and tails, rows, pages, catalog children and logical values. Golden bytes, point reads, scans, retained roots and mismatched witnesses distinguish a complete traversal from skipped work. |

The fixtures exercised 335 V2 payload prefixes and 480 packed payload prefixes. The eight healthy cross-format encode paths requested 41–78 allocations each, giving 464 individual allocation refusals and eight exact-allowance retries. The tests derive their bounds from each healthy run.

The batch closes **192 runtime records**, reducing the open inventory from **1,233 to 1,041**. These comprise 126 error-propagation sites, 53 iterator decisions and 13 while-loop decisions. Driver and tooling gaps remain at 182 and 7,378. Compiler-measured MC/DC remains a separate qualification step.

On macOS with Rust 1.100.0, all 192 named mutations produced the intended test failure in debug and release at their respective code commits. The engine library and six integration targets passed 313 tests per profile, and all 12 mutation-registry tests passed in each profile. Four opt-in capacity benchmarks were skipped. Formatting, strict Clippy and decision reconciliation passed.

To repeat the mutation groups, run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-runtime-prefix-` and repeat with `--release`. The other prefixes are `r1-runtime-encode-` and `r1-runtime-visit-`. The largest remaining runtime groups are the physical codec (174), engine pages (95), follower (90) and packed writer (88).

### R1 follower manifest recovery and native admission

At `9cd9d5c`, 32 named mutations cover 28 previously open decisions in the follower. The reconciled runtime queue falls from 1,041 to **1,013**, including 62 in the follower. The inventory still has 182 driver gaps and 7,443 tooling gaps. These counts describe source-level controls. Compiler-measured MC/DC and release qualification remain open.

| Boundary | Observed result |
| --- | --- |
| Recover the manifest | The active record accepts either valid slot in exactly 49 bytes. A malformed offer, width or slot yields `Corrupt`. Changing either enrollment identity yields `ForeignStore`. A missing selected image yields `Corrupt`, while an unavailable image preserves its underlying error. |
| Create or reopen a follower | Invalid enrollment and invalid limits reject before filesystem access. A missing directory, a regular file, a missing manifest and a nonempty enrollment directory produce their specified errors. A pre-existing sentinel survives refusal. |
| Admit a transfer | The setter accepts both endpoints. Rejected settings preserve the prior limit. A valid offer one byte over that limit returns `Limit` before creating a slot or issuing a receipt. At the exact limit it installs, and the receipt survives reopen. |
| Maintain the follower | Exact reserved manifest headroom admits the next selection. Cleanup verifies the selected image before removing inactive regular files, accepts an absent slot, and rejects an inactive directory. |

On macOS arm64 with Rust 1.100.0, all 32 mutations were caught in both debug and release on the clean code commit. Each profile also passed 265 engine tests, 12 replication integration tests and 13 mutation-registry tests. The opt-in release manifest-growth drill completed 81 installations: the capped follower reopened at revision 84 (1,044,480 manifest bytes), and the reseeded follower reopened at revision 85 (73,728 manifest bytes). The drill verified both retained roots. The optional paging benchmark was skipped. Formatting, strict Clippy and source reconciliation passed.

To reproduce the exact mutation selection in a clean checkout of the code commit:

```sh
mkdir -p target/r1
jq -r '.cases[].name | select(test("^r1-follower-(manifest|native|factory)-"))' xtask/tests/mutations.json > target/r1/follower-cases.txt
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file target/r1/follower-cases.txt --output target/r1/follower-debug
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file target/r1/follower-cases.txt --release --output target/r1/follower-release
cargo +1.100.0 test --release --offline --locked --all-features -p weekend-db --test replication native_manifest_growth_and_reseed_preserve_receipts -- --ignored --exact --nocapture
```

### R1 follower installation, enrollment and staging recovery

The reconciled inventory at `fc154d5` has **973 open runtime decisions**, down from 1,013. Of those, 22 remain in the native follower adapter. They cover directory enumeration and manifest creation, headroom and status queries, cleanup of owned and paged images, and manifest compaction and reopen. The driver and tooling queues remain at 182 and 7,443.

| Code commit | Mutation prefix | Named mutations caught per profile | Evidence |
| --- | --- | ---: | --- |
| `65c8a5b` | `r1-follower-install-` | 24 | Record a healthy installation with a retained root, then fail each staged image operation in turn. The trace ends at the injected failure, the manifest receives no I/O, and reopening recovers the previous receipt, current value and bookmark. Retrying with fresh staging installs the expected revision. Separate cases distinguish missing, invalid-budget and busy image acquisition. |
| `53997fe` | `r1-follower-enroll-` | 6 | A manifest I/O error, a 31-byte value limit or a zero-write limit stops enrollment. After simulated interruption each incomplete manifest rejects reopen. Healthy enrollment reopens with empty progress. An incomplete selected record rejects reopen. |
| `fc154d5` | `r1-follower-slot-` | 9 | A nonempty directory at the reserved staging path survives a refused installation, and progress is still empty after reopen. A subsequent attempt can replace a stale regular file and recover the new durable receipt. Existing cleanup and headroom cases distinguish both physical slots and preserve the selected image. |

Each code commit passed its named mutations in debug and release on macOS arm64 with Rust 1.100.0. At the final code commit each profile passed 268 library tests, 13 replication integration tests and 13 mutation-registry tests. The optional paging benchmark and manifest-growth drill were skipped in these suites. Formatting, strict Clippy and inventory reconciliation passed. These results qualify the named source decisions and simulated failures.

To repeat one row, check out its code commit and run the command below with its prefix in both profiles:

```sh
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-follower-install-
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-follower-install- --release
```

### R1 native follower maintenance

On `da95f9d` the runtime queue fell from 973 to **954**. Seventeen additional decisions have mutation controls. Two error paths were removed: status now samples manifest health once, and compaction transfers the previously validated admission ceiling when reopening the same follower. The range check at the public setter still applies. Driver and tooling gaps remain at 182 and 7,443.

Cleanup checks differ for packed images, which hold a source lease, and owned images, which reopen the selected slot. Tests remove the selected pathname, contend on the owned file, and inject metadata errors during open and subsequent lease claim. They verify that the inactive bytes survive each refusal, restore the selected path, retry cleanup and reopen with the original receipt. The original contention test missed the lease-claim mutation because file open rejected first. The revised test fails metadata reads at each stage independently.

Enrollment now has a child-process test that exhausts a 64-descriptor table. It checks the exact error, verifies that the enrollment directory is empty, releases the descriptors, enrolls again and reopens. The compaction test verifies that an oversized new offer still rejects after compaction, a missing selected image fails reopen, and a missing manifest fails the compaction itself. Restoring the files recovers the prior receipt.

Rust 1.100.0 on arm64 macOS caught all 20 selected mutations at `ea4f57b` and the descriptor mutation at `da95f9d`, in both debug and release. At the latter commit, each profile passed 270 engine, 16 replication and 13 mutation-registry tests. Docker Linux arm64 passed 280 engine and 16 replication tests per profile. It also caught the four directory-descriptor, owned-lease, manifest-create and manifest-initialize mutations in both profiles. Docker's writable disk filled during the initial build, so the successful Linux runs used tmpfs for build and runtime files. The opt-in paging and manifest-growth benchmarks were skipped. Formatting, strict Clippy and inventory reconciliation passed on macOS.

To reproduce the macOS mutation selections together at `da95f9d`, run the following and repeat with `--release`:

```sh
cargo +1.100.0 xtask mutations --toolchain 1.100.0 \
  --case r1-follower-maintenance- --case r1-follower-maintained- \
  --case r1-follower-install-recovery-required --case r1-follower-descriptor-
```

Three native follower decisions remain open: an error returned while iterating an already opened directory, allocation of the backend box for a verified packed source, and failure to unlink a regular inactive slot after metadata inspection. Opening a directory, verifying the packed binding and rejecting an inactive directory have separate evidence.

### R1 follower error propagation and snapshot commands

The runtime queue fell from 954 to **909**. All three previously open decisions in `src/replication/follower.rs` and 42 of the 46 outstanding decisions in the native replica CLI now have source-level evidence. The inventory at `0f2e68d` reconciled 11,991 decisions across 239 files with zero failures. Driver and tooling gaps remain at 182 and 7,443.

| Code commit | Selection for `cargo +1.100.0 xtask mutations --toolchain 1.100.0` | macOS controls caught per profile |
| --- | --- | ---: |
| `a26bb0b` | `--case r1-follower-last- --case r1-follower-descriptor- --case r1-follower-factory-nonempty` | 5 |
| `d69a658` | `--case r1-replica-command-` | 39 |
| `0f2e68d` | `--case r1-replica-verb- --case r1-follower-last-` | 17 |

Run each selection once in debug and again with `--release`. The three commits add 56 distinct mutation controls. The follower tests distinguish failure to open a directory from failure to read its first entry, and refusal of the packed backend allocation from refusal of its budget allocation. Another test replaces the inactive regular file with a directory between inspection and unlink. It verifies that cleanup reports the error, the directory survives, the manifest remains unchanged, and retry and reopen recover the expected follower receipt. Docker Linux arm64 caught the same five first-row controls in both profiles.

The CLI tests cover command dispatch, configuration, error propagation and receipt reporting. Unknown commands at argument counts zero through ten exercise guard fallthrough without creating files. Separate checks distinguish an unsuccessful transfer from receipt delivery and exercise a successful retry. Four native CLI inventory entries remain open: the top-level slice match, hexadecimal conversion after input validation, applying the validated transfer limit, and primary construction in the poll path.

At `0f2e68d`, macOS arm64 passed 271 engine tests, seven allocator-routing tests, 16 replication tests, 80 replica CLI tests and 13 registry tests in each profile. The opt-in paging benchmark and manifest-growth drill were skipped. These results cover the named decisions and failure cases. Compiler-generated branches and deployment qualification remain separate roadmap items.

A clean Docker Linux arm64 checkout of the same commit passed 281 engine, seven allocator-routing, 16 replication and 80 CLI tests per profile, and caught the successful-retry mutation in both profiles. Build and runtime files used tmpfs. Strict Clippy and formatting passed on macOS.

### R1 snapshot arguments, file capacity and storage rejection paths

The snapshot CLI test checks all 128 ASCII bytes at each of 32 positions against independently constructed identity bytes or the exact validation error. A separate test compares CLI and follower admission immediately below, at and above each transfer boundary, then reopens and confirms that the follower has no durable receipt. The process-level test rejects an oversized transfer before staging and permits it under the default limit. The CLI dispatch record has a directed control. The fallible conversion after hex validation, primary construction during poll and the setter after range validation remain open residuals.

The format test checks both directions against literal wire versions and byte ceilings, including the largest aligned signed file offset. Unknown versions and the neighbors of each extended capacity code reject. The header reader test provides only the first region and advertises a logical length. It accepts the exact persisted ceiling, rejects one byte beyond it, distinguishes malformed extended capacity from an unsupported version, and checks each format's object-count field after recomputing the checksum. This tests admission without allocating a capacity-sized image.

For the nested storage expressions, the existing fixtures already vary one field at a time. Each new table selects the original all-valid row and the rows for its own terms, with all later terms held false. The tests and mutations are shared with the enclosing decision. Counting the additional source records does not add independent executions to the evidence.

| Commit | Debug and release mutation selection | Cases per profile |
| --- | --- | ---: |
| `8648301` | `--case r1-replica-boundary-` | 3 |
| `3821dbc` | `--case r1-storage-format-` | 9 |
| `7b63351` | `--case r1-metadata-header-` | 10 |
| `b824aa2` | `--case r1-header-profile-` | 4 |
| `4b4b33d` | New ledger rows for metadata, graph, catalog and collection checks | 21 |
| `0ea03af` | New ledger rows for compaction, paths, replica verification, packed reads and logical import | 28 |

For either ledger-only selection in the last two rows, check out the indicated commit. The following command extracts the exact case list from the newly bound rows. Repeat the xtask command with `--release`.

```sh
git show HEAD^:docs/decisions/current-scope.json > /tmp/wdb-previous-ledger.json
jq -r --slurpfile prev /tmp/wdb-previous-ledger.json '
  ($prev[0].controls | map(.name) | INDEX(.)) as $old |
  [.controls[] | select($old[.name] == null) | .mutations[]] | unique[]
' docs/decisions/current-scope.json > /tmp/wdb-prefix-cases
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file /tmp/wdb-prefix-cases
```

The final inventory reconciled 11,991 decisions with zero failures. The open runtime count fell from 909 to **861**, with 182 driver and 7,443 tooling gaps still open. On arm64 macOS the engine passed 273 tests per profile, including the serialization golden fixtures, and the registry passed 13 tests. The snapshot CLI passed 82 tests per profile. At `0ea03af`, Docker Linux arm64 passed 283 engine and 82 CLI tests per profile. The opt-in engine paging benchmark was skipped. These checks exercise source-level decisions and named workloads.

Each of the six clean macOS commit checkouts caught every selected mutation in both profiles, for 75 detections per profile. Sixteen cases were new and 59 reused existing tests and mutations.

### R1 campaign selection for historical controls

Ten mutations referenced by the decision ledger predate the `r1-` name prefix. The planner found changes to those cases, then discarded them while building the job lists. Both the affected plan and full campaign now take the union of explicitly named R1 mutations and ledger-bound mutations. The original mutation names continue to work with xtask. The ten reinstated cases cover eight configuration predicates, shared refcount overflow and failure at each namespace publication barrier.

The full plan at `a352431` produced 88 profile jobs. An independent comparison with the registry found exactly 2,706 Linux, 2,645 macOS and 32 Windows cases in each profile, with no repeated cases on a platform. For the registry and ledger change at `18bbc40` alone, the plan produced four jobs. Both profiles select ten Linux cases and the native namespace replacement case on macOS. Windows retains its coordinator-only mutation campaign. Changing the planner itself selects the full plan.

The ten cases now pin a single test and a single production occurrence. For the six nested limit expressions, the existing allocation test starts at the inclusive limits, then varies one input at a time. The projected decision tables reuse the exact test and its existing mutations. To replay the ten cases at `18bbc40`, run the commands below and repeat the xtask command with `--release`.

```sh
jq -r '.controls[].mutations[] | select(startswith("r1-") | not)' \
  docs/decisions/current-scope.json | sort -u > /tmp/wdb-historical-cases
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file /tmp/wdb-historical-cases
```

Rust 1.100.0 caught all ten controls in debug and release on arm64 macOS and Docker Linux at `18bbc40`. At `680d66f`, each macOS profile passed 261 xtask tests. The two opt-in APFS drills and the delivered replica-progress fixture were skipped. Formatting and strict xtask Clippy passed. The source inventory reconciled 11,998 decisions across 239 files with zero failures. Open runtime decisions fell from 861 to **855**. The seven new planner decisions are recorded under tooling, bringing that queue to 7,450. Driver gaps remain at 182.

### R1 paged collection overlays and scan budgets

The test fixtures reopen real simulated images in both the legacy paged reader and the packed reader. One fixture edits a private copy of the reopened collection. It inserts keys before, between and after backing keys, overwrites one backing value, and deletes another. Stopping the visitor at each key must return the original error, expose precisely the expected prefix and leave the durable image and original snapshot intact.

At the four-key limit an independent ordered map supplies expected keys, values and per-record revisions after each edit. Overwriting a present key succeeds. Adding a fifth key rejects. Deleting, deleting again, reinserting and finally removing a disk-backed key exercises the difference between a deleted backing row and a new in-memory row.

Materializing four one-byte keys succeeds at the exact scan budget. At one byte less, both row APIs fail before copying any keys. A caller-supplied key copy can fail at any of the four positions. The caller sees its original error, copying stops there and the scratch charge returns to zero. An empty logical collection with a backing directory succeeds at a zero transaction-byte budget.

A separate legacy image has values A, A, B, A at four successive keys. The simulator records exactly three value-object reads at offsets A, B, A. Failing each read separately yields zero, two and three delivered keys respectively. Clearing the fault restores the complete scan with identical durable bytes. This exercises the one-value scan cache and records which I/O errors reach the caller.

| Code commit | Mutation prefix | Cases per profile |
| --- | --- | ---: |
| `0f5c069` | `r1-paged-merge-` | 11 |
| `158fe2c` | `r1-page-edit-` | 14 |
| `f781e6d` | `r1-page-materialize-` | 8 |
| `634e3e5` | `r1-page-alias-` | 7 |

To reproduce a row, check out its commit and run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case PREFIX` in debug and again with `--release`. The final test module is at `src/engine/pages/tests.rs`.

The full hosted plan for the preceding planner correction at `5d014eb` was compared with the local plan. The matrix and all shard case lists matched byte for byte across the 88 profile jobs. This comparison covers the selection artifact. Execution results belong to the [hosted engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48063321261).

All 40 selected mutations were caught in debug and release on clean arm64 macOS checkouts. At `a5bd4f8` the inventory reconciled 11,998 decisions with zero failures. The open runtime queue fell from 855 to **814** and the page module from 95 to **54**. The driver and tooling counts remain 182 and 7,450. Remaining page decisions include streaming BLOB operations, allocation and I/O residuals, and compound edit and alias conditions.

At that same commit each macOS profile passed 277 engine, six paging, seven storage-capacity and 13 mutation-registry tests. Each Docker Linux arm64 profile passed 287 engine, six paging and seven storage-capacity tests. Both platforms skipped the opt-in native paging benchmark and five native capacity workloads. Formatting and strict engine Clippy passed.

### R1 streaming BLOB admission and publication

The public BLOB tests exercise the 4,032-byte inline boundary, disk-backed reads, short input, partial output, file-format selection, collection capacity and the remaining persisted extent. A declared 64 MiB payload cannot fit in a nonempty 64 MiB file. That refusal preserves the input cursor, durable image and current revision. A smaller retry succeeds.

The simulator interrupts each of the three flushes during replacement of an 8,000-byte value. The original handle still shows its previous revision and requires recovery. After reopening, the tests compare the current and bookmarked values byte for byte and retry from the recovered revision.

| Failed flush | Caller receives | Pending writes dropped | Pending writes persisted |
| --- | --- | --- | --- |
| Appended objects | Io | Previous revision | Previous revision |
| Root slot | OutcomeUnknown | Previous revision | Replacement revision |
| Witness | OutcomeUnknown | Replacement revision | Replacement revision |

The retained root survives all six outcomes. A separate sweep fails each I/O operation before the first flush and checks that the trace stops at the failed operation.

The selected allocator makes 60 requests to replace a 12-byte inline value, 47 to replace an 8,000-byte value and 42 to insert the first 8,000-byte value into an empty collection. Each sweep refuses allocation from one request onward, verifies the returned error and previous data after reopen, and retries successfully. The provider has zero live allocations after the handles are dropped. Two initial staging mutants survived the populated-collection sweep because patching an existing tree had already finished its leaf and branch. First insertion exercises both outstanding page writes.

At `9f5536d` each arm64 macOS profile passed 279 engine, six allocation, 25 durability and 13 packed BLOB tests. Each Docker Linux arm64 profile passed 289 engine tests and the same three integration suites. Both profiles skipped the opt-in paging benchmark on each platform.

| Code commit | Mutation prefix | Caught per profile on arm64 macOS |
| --- | --- | ---: |
| `7b5750a` | `r1-snapshot-blob-` | 18 |
| `9f5536d` | `r1-blob-allocator-` | 6 |
| `9f5536d` | `r1-blob-stage-` | 9 |
| `cf4f4a9` | `r1-blob-append-` | 6 |

At each listed commit, run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case PREFIX` and repeat with `--release`. All 39 controls were caught in both profiles on clean checkouts. The local affected plan against `a7b5920` also selected earlier controls sharing modified fixtures, for 118 cases in each of the two Linux profile jobs.

The source inventory at `cf4f4a9` reconciled 11,998 decisions in 239 files with zero failures. Open runtime decisions fell from 814 to **775**. The driver queue remains at 182 and the tooling queue at 7,450. The inventory separately reports 5,179 blind spots. Compiler-measured MC/DC remains open.

### R1 BLOB transfer windows and cached object verification

With a store that advertises 1 MiB writes, a 4 MiB upload takes five payload writes under a 64 MiB engine budget and 68 under a 128 KiB budget. The two durable images match byte for byte. With only 32 KiB available, both a 64 KiB upload and the 4 MiB upload return `Limit` before reading their input or writing to the store. The same open handle can immediately commit a small value.

On reads, a 65,537-byte payload and a 64 KiB buffer produce a header, 65,536 payload bytes, one more payload byte, then padding. Reducing the live budget by one byte allows the header callback but refuses the buffer before any payload callback. Reducing the declared value limit rejects both streamed and materialized reads before any storage I/O. A materialized read also preserves a backend I/O error and succeeds on retry.

The verification fixture first fails a cold object read. It checks that the failure leaves the cache empty, then reads the object successfully. On subsequent cache hits the descriptor digest, parent extent and row revision must each match their independent bounds. Each mismatch rejects without reading the object again. Separate rows cover format, offset and minimum BLOB length using a restricted value budget so the order of the admission checks is observable.

On a reopened reader, a sink ending three bytes into the second transfer window receives precisely that prefix of the current or retained value. Both copies retry successfully. The inline row is also tested with a partial sink. Integer and missing rows leave the sink untouched. Logical export reuses the canonical round trip and per-call sink-failure sweep to verify payload-only delivery and error propagation.

| Code commit | Mutation prefix | Controls |
| --- | --- | ---: |
| `e4982f7` | `r1-blob-window-` | 5 |
| `2d4e871` | `r1-blob-reader-` | 7 |
| `8884232` | `r1-blob-verify-` | 9 |
| `7d903d1` | `r1-blob-copy-` | 6 |
| `938cc51` | `r1-blob-logical-` | 3 |

Run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case PREFIX` at the listed commit and repeat with `--release`. The cache admission and reuse controls also bind the nested short-circuit decisions to the same independent condition pairs.

All 30 mutations were caught in both profiles on clean arm64 macOS checkouts with Rust 1.100.0. At `7d903d1`, each macOS profile passed 281 engine, six allocation, 25 durability, 14 packed BLOB and 13 mutation-registry tests. Docker Linux arm64 passed 291 engine tests and the same three storage integration suites per profile. At `938cc51` the seven default logical-stream tests passed in both profiles on both platforms. These runs skipped the opt-in paging benchmark and the native greater-than-1-GiB logical round trip. Formatting and strict engine Clippy passed.

At `938cc51` the inventory reconciled 11,998 decisions across 239 files with zero failures. The runtime gap count fell from 775 to **743**, with 13 still open in the packed BLOB module. These include length conversions, cache insertion and malformed row decoding. The driver and tooling queues remain 182 and 7,450. The local PR plan against `762eb14` selected 95 cases for each Linux profile.

### R1 offset-index insertion failures and packed row decoding

Refusing an allocation during the first insertion into an empty offset index exposed a panic. The index had published an empty block before reserving space for its first entry. A subsequent lookup indexed the nonexistent first element. The fix constructs the populated block privately and links it only when the directory has space. If either allocation fails, the empty index can immediately be searched and retried.

The regression refuses every allocation on first insertion, ordinary growth, and insertion into either half of a full 128-entry block. After refusal it checks every prior entry and the candidate's absence, retries on the same index, and checks duplicate and overlap rejection. A separate sweep verifies that a cold BLOB read never caches an incompletely verified object and that destroying the reader releases its allocation charges. A warm hit needs no allocation.

A two-row leaf with a valid payload checksum isolates row decoding from leaf checksum validation. Logical traversal returns the first row and stops on a truncated entry, an undersized BLOB descriptor or a malformed inline value. Point copy preserves the original sink on each failure. A separate I/O failure rejects the leaf before delivering a row.

On 64-bit hosts the materialized read test passes the largest BLOB payload whose aligned extent fits the signed file-offset ceiling to a refusing allocator. The allocator sees exactly one request. One more payload byte returns `Limit` before any allocation or I/O.

| Code commit | Mutation prefix | Cases per profile |
| --- | --- | ---: |
| `3133b14` | `r1-packed-invalid-row-` | 6 |
| `58cf36b` | `r1-packed-cold-cache-`, `r1-offset-insert-` | 10 |
| `f74dce6` | `r1-packed-read-extent-` | 1 |
| `7bd791e` | `r1-offset-early-publication` | 1 |

Run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case PREFIX` at the listed commit and repeat with `--release`. The last control restores the original first-insertion code.

Five packed BLOB error exits still lack runtime pairs. On the qualified 64-bit hosts, every `u64` fits in `usize`, so three descriptor-length conversions succeed for every input. The aligned extent also fits in `usize` because its ceiling is `i64::MAX`. The remaining checked addition of a 64-byte header follows the value-weight check, which has already established that payload length plus 16 fits the configured signed-size limit. These bounds explain why the failure outcomes cannot be exercised on those hosts. The ledger keeps the five records open for a reviewed static disposition.

At `73bbd03` a public strict reopen of a database with two 8,000-byte BLOB revisions made 61 selected-allocator requests. Refusing each in turn returned `OutOfMemory`, released the lease and all provider allocations, and allowed immediate reopen of the same disk. The fixture checked the current and bookmarked revisions and payload bytes after each retry, and verified that the durable image still matched the starting image. The sweep passed in debug and release on arm64 macOS and Docker Linux.

At `f74dce6` both profiles passed 285 engine tests on macOS and 295 on Docker Linux. Each also passed six allocation, 25 durability, seven logical-stream, 14 packed BLOB and seven storage-capacity tests, including both serialization golden fixtures in the engine suite. One paging benchmark, the greater-than-1-GiB logical round trip and five opt-in native capacity workloads were skipped per profile. Each platform subsequently passed all seven allocation tests with the public reopen sweep.

The separate native macOS release run of `dense_over_four_gib_with_bounded_reader` passed at `73bbd03`. Its 4,328,771,584-byte file opened in 3.89 ms and fully checked in 2.77 s. Peak engine memory was 1,068,181 bytes under the 64 MiB limit. It verified all 4,096 records were counted in the bookmark, sampled four retained values including the replaced key, checked the current replacement, and rejected migration to a 64 MiB file. These timings are from one run.

All 18 named mutations were caught in both profiles on clean macOS checkouts. Docker Linux also caught the mutation restoring the original panic in both profiles. The inventory at `73bbd03` reconciled 11,999 source decisions across 239 files with zero failures. The extra decision accounts for reserving storage for the first block before publication. Open runtime decisions fell from 743 to **727**. The driver and tooling queues remain 182 and 7,450. The affected plan selects 123 cases for each Linux profile.

### R1 packed directory verification and offset lookups

An independent sorted interval list checks every queried offset around 385 disjoint extents inserted out of order. Four query lengths exercise gaps, exact endpoints, overlap with a predecessor and overlap across block boundaries. The empty index accepts the full free range.

The packed-page fixtures use complete checksummed objects. A leaf rejects duplicate keys, zero revisions and revisions newer than its birth. A two-row payload fits at 4,032 bytes and rejects at 4,033. A single row of 4,033 bytes remains valid. A branch accepts its 128th child and rejects its 129th, an empty child list, overlapping child key ranges and a child born after the branch. Dense and sparse verification caches both reject a wrong page type or a parent bound one byte too small without another storage read.

The collection fixture uses two branches with three rows. Both the owned and page-backed reader validate the row sum, branch ordering and branch birth, and the test checks which representation contains the records. Format 3 and format 4 apply their respective branch-count limits before consuming an offset. Point reads, scans and logical visits reject a modified leaf before delivering its first otherwise-valid row. A malformed second row preserves the prefix already delivered to scan visitors.

Explicit byte fixtures cover every inline value tag, including a negative integer, a high-bit unsigned value, negative floating-point zero, a map and a list. Unknown inline tags are rejected. Encoding each decoded value reproduces the original bytes. The four-byte length writer accepts its maximum and rejects the next length without modifying its output.

| Code commit | Mutation prefixes | Cases per profile |
| --- | --- | ---: |
| `3a5fc2f` | `r1-offset-search-` | 3 |
| `70e2129` | `r1-leaf-admission-` | 5 |
| `f11fcbf` | `r1-branch-admission-`, `r1-branch-cache-validation-`, `r1-leaf-cache-validation-` | 12 |
| `55f37ab` | `r1-packed-directory-count-`, `r1-packed-directory-{revision,range,accumulate,total,graph}` | 7 |
| `5659adc` | `r1-packed-row-read-`, `r1-packed-load-format-` | 7 |
| `f823c9c` | `r1-packed-wire-` | 15 |

For each row, run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case PREFIX` at the listed commit and repeat with `--release`. The five directory suffixes in braces are separate case names. The local affected plan against `5c55456` selects 233 cases, split into Linux shards of 117 and 116 cases in each profile.

The hosted selection artifacts for [PR #108](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48065108148) and [PR #109](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48067680064) matched the local matrices and case lists byte for byte, with 44 and 118 cases per profile respectively.

A separate LLVM condition campaign on clean `f823c9c` used `cargo +1.100.0 xtask coverage --mode condition --scope library --toolchain nightly-2026-11-25` on arm64 macOS. The partial, branch-complete and complete calibration fixtures passed. The all-feature core run passed 294 unit tests with one opt-in benchmark skipped. LLVM 23.1.6 reported the following totals, including in-source unit tests.

| Measured scope | Branch outcomes | Lines |
| --- | ---: | ---: |
| Core library | 2,021 / 2,349 | 21,813 / 23,540 |
| `codec/extents.rs` | 22 / 22 | 158 / 158 |
| `codec/packed.rs` | 115 / 118 | 902 / 904 |
| `codec/packed/blob.rs` | 88 / 104 | 719 / 752 |

In `packed.rs` the three unobserved outcomes were the natural loop exit in point lookup, the rejection of a leaf whose maximum row revision exceeds the collection revision, and the failure arm of a unit-test fixture's packed-backing assertion. For a verified nonempty leaf, point lookup either finds the key or encounters a greater key by the last row. The verifier bounds each row by the leaf birth, the leaf by the branch birth and the branch by the collection revision. These observations identify candidates for static review. LLVM's condition export reported zero MC/DC entries.

On macOS, all 49 controls were caught in debug and release on the clean code commits above. At `f823c9c` both profiles passed 294 core tests on macOS and 304 on Docker Linux. Both platforms also passed seven allocation, 25 durability, seven logical-stream, 14 packed BLOB and seven storage-capacity tests per profile; the opt-in paging, large logical-stream and native capacity workloads were skipped. Formatting and strict Clippy passed. Reconciliation at `fd25a49` selects the nested decoder by its qualified owner and reports zero failures across 11,999 decisions. Runtime gaps fell from 727 to **686**, with no open source decisions in the offset index. Driver and tooling gaps remain 182 and 7,450.

The consolidated review branch contains the original commits from PRs #102 through #111 and this batch. Against main `6a4824b`, the planner selects one full 94-job R1 campaign because the combined changes include the planner itself.

### R6 dependency refresh after the consolidated checkpoint

A fresh RustSec scan of all fourteen locks at `c8cd173` found three advisories for the locked versions of `serde_json` and a yank warning for `pin-project-lite` in the standalone Loom workspace. The refresh selects `serde_json` 1.0.157 in xtask, the SQLite comparator and the decision inventory, and `pin-project-lite` 0.2.19 in the Loom lock. Seven Cargo input hashes changed in the R1 ledger. [Frozen advisory database](https://github.com/RustSec/advisory-db/tree/35cac1c5054654c38bccc4e77818412dd03f1f3d)

To reproduce, check out that database revision and run `cargo audit --db "$db" --no-fetch --json --deny warnings --file "$lock"` for every path in `git ls-files '*Cargo.lock'`. With cargo-audit 0.22.2, all fourteen updated reports recorded 1,629 advisories scanned, zero vulnerability findings and zero warnings. Registry yank status can change after this check.

On macOS arm64, both debug and release passed 270 xtask tests (three ignored) and 35 decision-inventory tests. The SQLite comparator ran 16 commits in each profile and restored four history points with matching oracle digest 13124110062413060252. The Loom ownership, budget and FFI campaign passed its positive and fail-required controls. The final private release still needs a fresh dependency scan and delivered-notice review.

On Docker Linux arm64, clean dependency-update commit `02485ae` passed 302 xtask tests (one ignored), 35 decision-inventory tests and four SQLite comparator tests per profile in debug and release. The offline build used vendored locked dependencies and tmpfs because the Docker disk was full.

### R1 snapshot digest length ceiling

At `a4845eb`, the new boundary test passes the exact transfer ceiling and one byte above it to the snapshot digest function with a locked, empty backend. At the ceiling, the request reaches the backend length check and returns `Corrupt`. Above the ceiling, it returns `Limit`. This exercises the admission boundary without creating a maximum-size file. On arm64 macOS and Docker Linux, debug and release caught both mutations (excluding the ceiling and bypassing the guard). To repeat, run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-snapshot-digest-ceiling` and repeat with `--release`. Reconciliation found zero failures and 685 open runtime decisions, down from 686.

### R1 explicit salvage

At `364bc68`, 13 mutation controls cover 12 decisions in explicit salvage. The read cases cover backend errors, overreported byte counts, offset overflow and the intersection used to mask the unselected root and witnesses. The recovery cases exercise admission, source leasing and sizing, choosing between two verified roots in either revision order, rejecting an image without a verified root, and errors during destination creation, copying and final verification. The final-read regression derives its fault position from a successful copy and checks that it occurs after the last destination sync.

Run `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --case r1-salvage-` and repeat with `--release`. Both macOS arm64 and Docker Linux arm64 caught all 13 controls in each profile. Reconciliation reports zero failures across 11,999 decisions and 673 open runtime decisions. The salvage module still has four open records covering two loops, recovery result dispatch and opening the native source file.

At `195c7fb`, the native salvage test also checks that an absent source returns `NotFound` and leaves the requested destination absent. Debug and release on macOS and Docker Linux both caught `r1-salvage-native-source-open`, which substitutes a different error. Reconciliation leaves 672 runtime decisions open, including the three salvage loop and dispatch records.

The complete workspace at clean `3c4eb00` passed `cargo +1.100.0 test --offline --locked --workspace --all-features` in debug and release. Each profile passed 1,234 tests on arm64 macOS and 1,281 on arm64 Docker Linux, with 18 ignored per platform. The first Linux run placed test data on tmpfs, which returned EOPNOTSUPP when the compaction tests set POSIX ACLs. Both complete Linux runs subsequently used an ext4 volume for test data and tmpfs for builds. macOS also passed workspace formatting and all-target, all-feature Clippy with warnings denied. Hosted R1 results remain bound to their tested PR head.

### R7 native package inputs and release uploads

On PR #112 test merge `811d5df`, independent restoration matched all payload hashes in the combined-feature Linux x64 (45 files) and Windows x64 (52 files) private packages. The Linux source inventory matched all 1,120 committed inputs byte for byte. In the Windows inventory, 858 input hashes matched after LF-to-CRLF conversion and the remaining 262 matched directly. The native job now disables automatic Windows checkout conversion before fetching the source, consistent with the package-recovery job. A clean checkout with that configuration reproduced all 1,120 committed input hashes locally. Native Windows execution of the revised job remains pending.

The separate raw-library uploads had also included Rust procedural macro libraries from workspace builds on both systems. The new selection step explicitly requires the engine shared library and C header, plus the Windows import library. The extracted Linux and Windows uploads and a local macOS release build produced the intended path lists. All 14 missing-file and empty-file controls failed before exporting paths. Actionlint 1.7.12 passed. These checks cover the named CI artifacts. The final four-platform release package matrix remains open.

At clean `a0484ab`, all four feature masks passed private packaging with Odin on arm64 macOS and Docker Linux. The combined-feature package also built its Rust-source consumer. Fresh extraction matched all 1,120 source inputs for each package. Payload counts per platform were 22 files for base, 42 for replication, 33 for CRDT and 1,205 for both with Rust source. All 24 restored C, C++ and Odin consumers ran successfully. The Linux replay used an ext4 volume for its database files.

To reproduce each platform, run `cargo +1.100.0 xtask package --odin --output <new-dir>` for the base package. Repeat in new directories with `--features replication`, `--features crdt`, and `--features crdt,replication --rust-source`. Check the exact source, feature mask, payload hashes and relocation result in each manifest. This eight-package checkpoint leaves the two x64 lanes and the isolated Rust-source profile open for same-source qualification.

The macOS combined-feature package at `a0484ab` also passed the maintained `--rust-source-isolated` profile using the pinned Linux Rust 1.100.0 image. Separate offline builds of the extracted macOS and Linux source packages ran in read-only containers with networking disabled and the checkout absent. With the four locked registry dependencies provided separately, both produced the same arm64 release consumer (SHA-256 `404d39075775c5e1f5c3034a03dbca0b2301beff104803ded7cf203fb1a127a9`). Both consumers passed typed index/update, committed CRDT resolution, repeat-sync and wire round trip. An empty-cache control failed on the missing `proc-macro2` dependency. Registry dependencies remain external to the delivered source.

### R1 read-only admission and full verification

At `bbc165b`, read-only open preserves errors from invalid options, lease contention, missing paths and damaged images. Existing current/retained BLOB corruption tests cover propagation from full verification. An additional full-check fixture substitutes independently verified sources with the same identity and slot, a different identity only, and a different slot only. Only the first passes. Both macOS arm64 and Docker Linux arm64 caught all eight `r1-read-only-` mutations in debug and release. Reconciliation found zero failures and 664 open runtime decisions, with no open source decision in `src/engine/read_only.rs`.

Compared with the hosted plan at `c8cd173`, the local full campaign at `bbc165b` retains every original case and adds the 24 snapshot, salvage and read-only controls on Linux and macOS. Each profile selects 2,906 Linux, 2,845 macOS and 32 Windows cases across the same 94 jobs.

### R6 dependency notices in restored arm64 packages

For the eight restored packages built at `a0484ab`, each dependency manifest and notice was compared byte-for-byte or by SHA-256 with its source. For registry dependencies, the check opened the original 14 distinct Cargo archives after matching their checksums against both Cargo.lock and the delivered inventories. Local manifests and notices were checked against the frozen checkout or the delivered Rust source tree, according to the inventory scope.

On each of macOS and Linux the base, replication, CRDT and combined profiles accounted for 2, 22, 13 and 57 notice files respectively. All 188 comparisons passed, including file lengths and recorded digests. These counts include the separate Rust-source inventory in the combined package. Windows packages, toolchain attribution and release-owner legal review remain separate R6 gates.

For the same eight packages, all ten copies of Rust’s `COPYRIGHT-library.html` matched the corresponding arm64 Rust 1.100.0 sysroot byte-for-byte, including both combined Rust-source packages. All eight packaged Odin LICENSE files matched the corresponding installed Odin distribution. Linux reference files came from the read-only qualification toolchain volume. This verifies the shipped notice bytes on these two platforms. Windows and release-owner approval remain open.

### R1 native maintenance admission

Inspection with options, backup and format migration each propagate two distinct errors. With a missing source and an invalid depth limit they return `Invalid`. Correcting only the limit changes the result to `NotFound`. Both calls leave the directory empty. The successful native paths inspect revision 4 and retained revision 2, restore a verified backup, and migrate retained history between formats.

All seven inspection tests passed in debug and release on arm64 macOS and Docker Linux. Six named `r1-maintenance-admission-` mutations changed the propagated error at one call site apiece. All 24 mutant runs reached the expected assertion and failed on the changed error. macOS ran the mutations at `6e006d6`; Linux repeated them at `54ed7e1`, which also adds the successful inspection assertion and ledger selectors. A Linux release build on a host bind mount failed while writing a compiler archive. Rebuilding in container tmpfs with test files on a Docker volume passed. The source inventory at `54ed7e1` reconciled 11,999 decisions with zero inventory failures. Runtime gaps fell from 664 to 658. Native Windows execution on the combined head remains pending.

### R1 root-slot and witness layout

At `664d6aa` recovery checks descriptor alignment once. With a 4,096-byte region, an aligned descriptor and a successful checked addition equal to the recorded end imply end alignment. If addition overflows or the sum differs from the recorded end, recovery rejects the record. A Z3 5.3.3 check over two unrestricted 64-bit offsets found no counterexample to removing the separate end-alignment test. The query compared the two acceptance predicates with the same unsigned non-overflow condition on both sides.

The recovery test covers both slot and witness metadata. Shifting both offsets down one byte preserves their distance and stays within the physical file, isolating the alignment check. Six mutation controls cover parity, predecessor, physical length, descriptor floor, descriptor alignment and the checked end relation. All 24 runs on macOS and Docker Linux in debug and release failed at the expected recovery assertions. Both golden codec tests passed in all four runs. All 53 codec unit tests also passed on macOS in both profiles.

The reviewed inventory at `dbed814` has 11,998 decisions and 653 remaining runtime gaps, down from 11,999 and 658. The six-condition guard and its four- and five-condition prefixes have directed pairs. One redundant decision was removed.

The full workspace run caught a stale mutation selector after removal of the redundant alignment check. The value-cache mutation had selected the fifth of six occurrences of an alignment expression. At `72a7acf` it selects the unique cache lookup directly. Its baseline passed and the mutant failed on both platforms in both profiles. The full offline all-features workspace then passed with 1,241 tests per profile on arm64 macOS and 1,288 on Docker Linux, with 19 ignored in each run. The source inventory still reports 653 runtime gaps. Windows MSVC type checks passed for all core library test targets in both profiles. Native Windows execution on the combined head remains pending.

### R1 witness comparison during root selection

At `5eedf70` the existing four recovery cases also qualify the outer OR and inner AND separately. An older witness or an exact match reopens revision 2. A newer witness or a witness with the selected revision but different descriptor and end returns `Corrupt` and preserves the image. The same three mutation cases ran on macOS and Docker Linux in debug and release. All 12 reached the expected assertions. Reusing these controls adds no cases to the CI matrix. The inventory reports 651 remaining runtime gaps and zero inventory failures.

### Extended follower and coordinator maintenance replay

At `5eedf70` three opt-in release tests passed on arm64 macOS and Docker Linux. After 81 installs the old follower manifest occupied 1,044,480 bytes against its 1,048,576-byte limit. Reopen, poll and duplicate delivery returned its durable receipt for revision 84. The primary committed revision 85 locally, and the capped follower refused it without changing its files. The reseeded follower then returned its own durable receipt for revision 85 with a 73,728-byte manifest. Both platforms verified the selected image digest and retained revision 2.

Both coordinator workloads reached revision 1,155 after 1,152 writes and nine maintenance cycles. Restoring the coordinator and its two client journals preserved receipts and duplicate retry behavior. In the ninth cycle the verified coordinator copy shrank from 2,142,208 to 45,056 bytes and each journal from 1,605,632 to 32,768 bytes. Journal write latency including the client process had p50/p95 of 38.172/43.823 ms on macOS and 4.336/9.451 ms on Docker Linux. These measurements describe the development host and its Linux VM. Native Windows and deployment-account qualification remain open.

### Retained capacity after root metadata simplification

At `5eedf70` the release-mode capacity test checked every bookmark ID, retained revision and value after reopening the original and again after compaction. With zero bookmarks, 10,000 bookmarks sharing one root, and 20,000 distinct retained revisions, the same one-key edit appended exactly 16,384 bytes on both platforms. The 20,000-revision compacted image was 248,446,976 bytes. Peak charged memory was 40,257,764 bytes on macOS and 40,257,748 on Linux, within the 67,108,864-byte cap. Publication kept three syncs per operation and compaction kept three destination syncs.

The shared/distinct workloads took 72.7/608.7 seconds on arm64 macOS and 402.1/257.2 seconds on Docker Linux. The Docker data volume was full, so the Linux test used a fresh 6 GiB ext4 filesystem on a host-backed loop image. The image was unmounted and removed after verification. These timings include the development host’s storage and overlapping runs.

### R1 multiway dispatch evidence

An audit of 24 match expressions with named source controls at `5eedf70` found 13 runtime expressions with three or more arms. Their two-row Boolean tables did not identify a control for every arm. At `7fbcfe8` the inventory retains the existing references and counts these partially evidenced decisions as gaps until a reviewed mapping lists every source arm in order with its own named mutation. The checker verifies labels, distinct names and registry references. Semantic correspondence between a mutation and its arm requires source and execution review.

The persisted format version is the first completed mapping. V2, packed and extended return 2, 3 and 4 respectively. Changing each result independently failed the expected version assertion in debug and release on macOS and Linux (12 mutant runs at `e4c1002`). The inventory checker's 36 tests passed on both platforms in both profiles, including omitted, reordered and duplicate controls. The audit now reports 663 runtime gaps, comprising the earlier 651 and 12 newly exposed partial matches. The full campaign still plans 94 jobs.

At `b363bb5` three further format matches have mappings for all 13 source arms: four in capacity selection, four in version decoding, and five in extended-capacity decoding. The existing golden test checks all six supported version/capacity combinations, unknown versions, and invalid capacities around each accepted value. Seven existing controls and six new ones changed each arm independently. All 52 mutant runs reached a format assertion in debug and release on macOS and Docker Linux. The inventory reports 660 runtime gaps, including nine partially evidenced multiway matches. The campaign remains at 94 jobs.

At `cb4e5c8` the packed-value codec maps all eight encoding arms, six tag-decoding arms and three numeric-kind arms to distinct controls within each match. The existing wire fixture checks decoded types and values as well as the exact encoded bytes. Three new controls change the decoded null, numeric payload and byte payload independently. In all four macOS/Linux debug/release runs the baseline passed and all 17 mutants failed in the wire test. The container-tag swap made a valid fixture return `Corrupt`; the other 16 failed equality assertions. The reviewed inventory has 657 runtime gaps, six of them previously named multiway matches with partial arm evidence. All 13 registry checks passed and the full campaign still selects 94 jobs.

At `069d477` the packed point-lookup fixture distinguishes all three comparisons against a requested key. With rows `b` and `d`, dropping the equal row or stopping at the lesser row loses the hit for `d`. Returning the greater row incorrectly reports a hit for the absent key `c`. All 12 mutant runs reached these expected failures in debug and release on macOS and Docker Linux. The separate reversed-comparison control remains registered. The reviewed inventory has 656 runtime gaps, including five partially evidenced multiway matches.

At `615a487` all three outcomes of removing a stale follower slot and all four outcomes of checking inactive-slot metadata are mapped to existing controls. The tests distinguish an absent path, a removable regular file, a directory and a metadata I/O failure. They verify that refusing a directory preserves it, retry installs the intended snapshot, and cleanup of the inactive file preserves the selected receipt across reopen. All 28 mutant runs failed in the expected follower tests on macOS and Docker Linux in debug and release. The inventory now reports 654 runtime gaps, including three partially evidenced multiway matches. This mapping adds no mutation cases or CI jobs.

At `08c89bf`, six controls exercise all three count-option arms and all three transfer-option arms. The count tests distinguish the default, an explicit count and the usage error. The transfer tests check the default byte ceiling and verify that a ceiling at either end consumes only its own two arguments, leaving the exchange count intact. All 24 mutant runs reached their expected test assertions in debug and release on macOS and Docker Linux. The inventory now reports 652 runtime gaps, including one partially evidenced multiway match in replication command dispatch.

At `6314953`, the replication CLI dispatch maps help, eleven command verbs and the unknown-command fallback to thirteen individual controls. The fallback control makes an unknown invocation succeed and is caught by the command-shape test. The other controls reuse existing help, credential, follower-maintenance, capture and network admission tests. All 52 mutant runs reached their intended assertions on macOS and Docker Linux in debug and release. This closes the last partially mapped runtime match from the 13-expression audit. The inventory still lists 651 runtime gaps, 182 driver gaps and 7,463 tooling gaps. The full R1 campaign plan remains at 94 profile jobs.

### R1 follower replies before and after upload

At `6103c53`, eight arm controls cover the three reply decisions in `Primary::poll` and `Primary::ship`. A poll can report an empty follower before any progress. An installed receipt goes through the sender's identity, revision and previous-receipt checks. Before upload, an exact or newer verified receipt may finish the exchange immediately. A ready reply starts the transfer. After upload, only the exact expected receipt succeeds. The tests compare bytes sent, rejected replies and the last accepted follower receipt. Five new controls and three existing controls reached their expected test assertions in all 32 debug/release runs on macOS and Docker Linux. The reviewed inventory at this source has 648 runtime gaps.

### R1 explicit salvage candidate selection

At `9f20050`, six controls exercise the last three open source decisions in `src/storage/salvage.rs`. Removing the final witness mask or extending it into the following region changes the bytes returned by the candidate view. Ending the slot scan early loses the later verified revision. The result-dispatch tests check both reported revisions, recover the other complete root after corruption, and reject an unsupported image without creating a usable destination. All 24 debug/release mutant runs reached their expected assertions on macOS and Docker Linux. At this source, the inventory has zero open runtime records in this file and 645 across the project.

### R1 native compaction setup and CRC table generation

At `fe4d975`, six existing controls distinguish successful native compaction from invalid limits, allocator refusal while constructing the observer or copy budget, and a poisoned observer. Setup failure preserves the original bytes, directory contents and allocator balance. A successful retry reopens at revision 1. The poison control changes the returned error from `Panic` to `Io` and fails the return-value assertion after the deliberate test panic has been caught.

The seventh control moves the CRC table generator's polynomial decision from bit 63 to bit 62. The independent bit recurrence checks every one-byte input, every byte at each of the eight word positions, and incremental splits. All 28 debug/release runs on macOS and Docker Linux caught the intended mutation. Linux used ext4 for native compaction. This mapping reused the registered cases, and the full campaign plan remains at 94 profile jobs. The reviewed runtime gap count is 638.

### R1 V2 value encoding and cache lookup

At `a6f6f3d`, ten existing mutations cover all eight VALUE payload kinds and independent hits in the VALUE and DATA encoder caches. The scalar and byte cases check reopened values; the map and list controls change encoded counts and fail the golden lifecycle check. The cache controls disable reuse at each lookup independently. All 40 mutant runs reached codec test assertions on macOS and Linux in debug and release. Inventory reconciliation initially rejected the stale release-contract hash. After refreshing that reference at `dcd3460`, it reported 635 runtime gaps.

### R1 packed transaction reads and saved replica recovery

At `5eec742`, a failed packed record observation returns the underlying I/O error. A concurrent edit to that key leaves the draft's earlier write committable. A second draft that retries the read successfully observes the key and conflicts with that same concurrent edit. Both committed values are checked. The saved-export controls force the wrong error during header read, graph recovery and propagation to the replica caller. The existing read-failure sweep checks exact I/O prefixes, unchanged source bytes, the sender's revision bound, and the absence of a new follower receipt. All 16 mutant runs reached the expected assertions on macOS and Docker Linux in debug and release. The inventory at this source has 631 runtime gaps.

### R1 reconciliation runtime

The checker previously parsed a Rust file for each referenced test. At `a674efa`, the same 2,538 test references span 82 files. Reconciliation parses each referenced file once per invocation, checks test names within that file and uses the source bytes validated against the manifest. A regression checks repeated references, a same-named test in a different file, duplicate names and stale pins across invocations.

Running the old and new debug checkers consecutively on the same clean macOS checkout took 112.65 and 33.47 seconds (93.37 and 31.80 seconds of user CPU). These are single development-host measurements. Both reports contained the same 12,014 decisions, 239 source files, 5,180 blind spots, zero discovery failures and identical per-decision reconciliations. Only the checker identity and resulting report hashes differed. All 37 checker tests passed in debug and release on macOS and Docker Linux. The mutation registry tests and strict checker Clippy also passed on macOS.

An independent Docker Linux build at `a674efa` produced byte-identical inventory and review JSON to the macOS build at that source. Their SHA-256 hashes are `8d605118e960dc77f6d0746075beeeb401de2e14a86ee22023ad50d840a783fd` (inventory) and `f9106c57a5e802e56545dd04a66d3a0ce7fcdc11baf6731416e284ee78c8b3ae` (review).

At the clean integrated source `1084944`, the full workspace with all features passed in debug and release. Each macOS arm64 run passed 1,242 tests and each Docker Linux arm64 run passed 1,289, with 19 ignored in each profile. The Linux runs used ext4 for runtime files. Workspace formatting and strict all-target, all-feature Clippy passed on macOS. This checkpoint includes the packed observation retry regression and the cached inventory checker. The later FFI changes have a separate test scope.

### R1 C capacity selection and status translation

At `655bc90`, both C creation functions persisted the requested capacity for all four valid codes. Zero selected the signed-offset ceiling aligned to 4 KiB. Tests closed each handle, checked the literal version and capacity bytes, and independently reopened and verified revision zero. Unsupported capacity codes returned `Invalid`, cleared the output handle and left the path absent. Separate exported transaction calls returned success, contained an adapter panic, and preserved the subsequent recovery-required status.

All 32 mutation runs reached the expected header or status assertions in debug and release on macOS and Docker Linux. The Windows MSVC target compiled the engine library and tests; native execution of these new tests remains pending. The inventory has 629 open runtime decisions, including Windows UTF-8 path error propagation. The full planner now emits 96 profile jobs.

### R1 physical append position and preparation failures

At `b35a613`, the publication test adds a 37-byte unpublished tail to a V2 or packed file, then commits an edit. The first append begins at the next 4 KiB boundary after the physical end. The sentinel tail is unchanged, publication uses three flushes, and reopening returns the new value and the bookmarked old value. Substituting the last committed end for the physical length fails the offset assertion. A separate length-error control checks writer poisoning.

The creation allocation sweep now covers packed and V2 files. Refused packed source ownership, wrapper allocation and empty graph encoding preserve the original error, write no bytes and release the lease. Creation interruption checks all four protected regions and the caller's final status. A packed commit allocation sweep verifies failed candidate construction preserves the prior image, then retries successfully. All 36 debug/release mutation runs reached their expected assertions on macOS and Docker Linux. Five controls per profile reached the shared allocator's assertion that an actual refusal must produce `OutOfMemory`. The inventory at this source records 621 runtime gaps.

### Shared append-offset validation

At `ec46316`, the space report and publication use the same physical length and region rounding. Each caller retains its length-read error policy. For each of six format/capacity profiles, the tests exercise the last full region, a partial final region, the exact ceiling and one byte beyond. A write that cannot fit returns `Limit` and leaves the writer healthy. A physical length above the ceiling returns `Corrupt` and poisons the writer. The current and retained roots remain verifiable.

The durability, headroom, packed-directory and storage-decision suites passed 51 tests per profile on macOS and Docker Linux in debug and release (two ignored per profile). All eight selected mutation controls were caught in each run, 32 results total. An independent release-mode comparison against `b35a613` produced 18 byte-identical database images across three formats and unpublished tails of 0, 1, 37, 4095, 4096 and 4097 bytes. Each image reopened with its expected current and retained values. For unsigned 64-bit lengths bounded by a 4 KiB-aligned ceiling no greater than the signed file-offset maximum, Z3 found no rounding overflow, backwards offset or offset beyond that ceiling. The reconciled inventory records 619 open runtime decisions.

### Packed reopen allocation and lease recovery

At `c0cabe3`, opening the two-revision BLOB fixture took 61 allocator requests with default reads and 60 with explicit paged reads. Each mode refused every request in turn, then exercised the first successful open. Every refusal returned `OutOfMemory` and released the lease and all selected-allocator allocations. Immediate retry reopened the expected current and retained revisions, each with its own 8,000-byte payload. Closing left the durable image byte-identical to the fixture.

The sweep passed in debug and release on macOS and Docker Linux. Two controls change the error returned from acquiring the initial paged source or sharing the recovered packed source. All eight mutant runs failed at the allocator's refusal-status assertion. The reconciled ledger has 617 open runtime decisions.

### Hosted plan, inventory and library coverage at `e27e376`

For [engine run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667), the downloaded plan, inventory and coverage archives matched GitHub's SHA-256 digests. A clean checkout of the PR head reproduced the entire plan against base `6a4824b` and all four inventory/review files byte for byte. There are 48 distinct shard lists. Each profile selects 2,962 Linux controls, 2,901 macOS controls and 32 Windows controls. No control repeats within a platform/profile. The combined debug and release plan comprises 96 jobs. These are selection counts. Worker execution is tracked separately. The inventory at the hosted head has 619 open runtime decisions.

The Linux library coverage job passed 310 tests with one ignored. LLVM measured 22,600 of 24,300 lines (93.00%) across 48 files in this library-only test invocation. The tested merge commit and PR head share Git tree `10dd9ff73ec2c121ac9dcbdbf6041859e5a30d08`; all 393 source hashes in the artifact matched the independent checkout. Integration-suite and MC/DC outcomes have separate evidence.

### Native recovery evidence at `e27e376`

Six Linux x64 and Windows x64 recovery archives from [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667) matched GitHub's SHA-256 digests. The delivered coordinator source package used merge commit `3d48cf6`, which has the same tree as the PR head. Every manifest-listed file matched its digest (1,197 Linux files and 1,204 Windows files). Each platform's post-download manifest matched the one exercised before upload. The retained CLI, driver and recovery logs also matched their evidence hashes.

All 32 coordinator observations matched the expected results across two platforms, debug/release, before/after download and four interruption schedules. With prefix 0, both forwarding schedules recovered revision 5, value 42 and receipt sequence 1. With prefix 1, both recovered revision 6, value 99 and sequence 2. Losing the second reply and replaying locally preserved two retained roots and the originals.

The four operator rehearsals exercised frozen engine binaries from `2bc8e79` with the current consumer. Physical recovery returned revision 4/value 21 and retained revision 2/value 11. Coordinated handoff rejected a stale server and mixed journals. Local acknowledgments 6 and 7 survived and the recovered value reached 111. Running this operator rehearsal against the final release binaries on all three native platforms remains a release gate.

### PR-head operator recovery on ARM64

Both the engine binaries and the operator consumer were built from `e27e376` on native macOS ARM64 and Docker Linux ARM64. The Linux database and journals ran on an ext4 volume. All 85 observations per rehearsal passed in debug and release, including intentional refusals and service interruptions. Each of the four evidence records matched 286 artifact hashes, including the selected admin, coordinator and consumer binaries.

Physical restore recovered revision 4/value 21 and retained revision 2/value 11. The coordinated handoff restored writer slots 0 and 1023 at revision 5, preserved both local acknowledgments through revision 7/value 111, and rejected a mixed journal set, a stale server and the retired credential. The Linux container ran as root, so its read-only checks establish byte preservation only. Intended-account acceptance, native Windows execution with these engine binaries and final release qualification remain open.

An additional Docker Linux ARM64 run used the identical `e27e376` admin and coordinator executables on ext4 as UID/GID 65534, with no supplementary groups, no effective capabilities and no privilege escalation. All 85 operator observations passed per profile. After recovery, both `O_WRONLY` and `O_RDWR` opens of the owned mode-0400 original returned `EACCES`. The original and its backup still shared SHA-256 `8f5e84945f6e4ce9bbe76a621c71b5f9c6652b33f4ec0a5b36f96d4a0713b2d5`. Evidence hashes are `8e21f4833db8892fb152e677a52d6d2ceb381b97080a1d91fe92c204b37aa3f7` (debug) and `ed9e8aeaabe4a053be6923c02eacb1b8b0f8c64a1eda84684c91158d81bc6b46` (release). Deployment acceptance still requires the intended account and filesystem.

### Bounded fuzz campaign at `e27e376`

[Linux x64 ASan run 48103813984](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813984) passed all 22 targets and 55 debug seed/model regression tests. Of 20,707 libFuzzer executions, 20 targets completed 1,000 each. The 20-second time budget ended schema/index migration at 355 and adversarial tree keys at 352. The archive matched GitHub's SHA-256 `d94789098a3ccd9b12b4d928d07006f3294560b6a069a3c4b79652f62604f53c`. Restoring its tarball and rerunning `xtask verify-fuzz` against merge commit `3d48cf6` reproduced the hosted verification JSON byte for byte, including the input inventory (393 files, 257 seed hashes) and target log hashes. On separate copies the verifier rejected an inflated completed count and an unexpected file in the crash-artifact directory.

A supplementary macOS ARM64 ASan run on PR head `e27e376` used pinned nightly-2026-11-12, the corresponding restored Linux corpora and committed seeds. Both time-limited targets completed 1,000 runs with empty crash-artifact directories. Migration took 14 seconds and tree keys took 22 seconds, excluding compilation. Extended release-candidate fuzzing remains a separate gate.

### Windows maintenance quota images reopened on macOS

The NTFS owner-quota artifact from [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667) matched GitHub's SHA-256 `6d2e816601441ec7f2a65b6137487b57ad6a98d19aa889f5b30e423992c476e0`. All 112 retained artifact hashes and six fixture inputs matched. Backup, restore and compact-copy each stopped at 8 MiB with native write error 112. The physical volume still had space. Fresh processes reopened the source and backup at revision 212 with all 64 bookmarks while the quota remained full. After raising the limit, each retry preserved and rejected the partial destination and produced an output matching the backup at a fresh path.

Fresh macOS ARM64 processes built from `e27e376` opened copies of the two actual Windows images. The advanced source recovered revision 213 and the backup recovered revision 212. Both verified every bookmarked revision, bulk payload, nested value and writer cell against the fixture. All four logical digests per image matched the Windows observations, and both files remained byte-identical to the downloaded images after reopen.

### Linux quota, inode exhaustion and writeback at `e27e376`

The Linux x64 quota archive from [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667) matched SHA-256 `c7cbc333abdb0fea993c2f058908b7cc12d73f21a65776952c29f6382bc969a7`. Its 14 reports passed cleanup. All 4,409 artifact digest entries matched their archived bytes, and the 1,120 source entries in every report matched the PR-head tree.

During a user quota refusal (errno 122), a data sync failure (errno 5), or a root-slot sync failure (errno 5), the writer reported revision 3. The first fresh observer reopened revision 3. Retry advanced to revision 4. With a witness sync failure (errno 5), the caller received an error but a fresh observer already recovered revision 4, which remained stable on the next open. The bookmark stayed at revision 2 in every case.

The 12 maintenance campaigns exercised 24 operations across block and inode quota, inode exhaustion, namespace publication and writeback boundaries. Fresh macOS ARM64 processes reopened copies of all 24 archived final source/backup images with the PR-head fixture. Each source reached revision 213, each backup remained at 212, and all 64 retained revisions and four logical digests matched the Linux observations. Every image remained byte-identical to its recorded artifact hash after reopen.

### Hosted Windows mutation evidence at `e27e376`

Both Windows coordinator shards in [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667) completed their exact 32 selected controls. An independent archive check matched both GitHub digests, the PR commit/tree, each selected case name and all 128 baseline/mutant executable hashes. In both profiles, each baseline transcript contained the exact named passing test and each mutant transcript contained the exact failing test and one occurrence of its registered assertion. The command records matched the transcript hashes, recorded the expected exit (0 or 101) and confirmed process cleanup. This closes the Windows portion of this particular 96-job campaign.

### Recovered COMMIT extent and birth revision

At `5b7d052`, recovery uses the already validated slot and object bounds to establish the COMMIT extent. Slot admission requires checked `descriptor + 4096 == slot.end`. An object with a 64-byte header occupies at least one whole region, and its checked end must be at or below the supplied slot end. Therefore a successful COMMIT read ends exactly at the slot end. Z3 found no counterexample over integer offsets and positive region counts. Removing either the slot equality or the read bound admitted a counterexample. The separate birth-revision check remains necessary: a valid revision-3 root opens, while changing only its birth revision to 2 and repairing the checksum returns corruption before DATA is read.

The 26 durability tests per profile passed in debug and release on macOS and Docker Linux. The three serialization tests passed in both macOS profiles. All 16 runs of the four controls for slot end, object bound, read error propagation and birth revision detected the mutation. The inventory reconciled 12,011 decisions and records 615 open runtime decisions.

### Hosted address sanitizer and atomic model at `e27e376`

In [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667), the Linux x64 all-features workspace under ASan passed 1,292 tests across 73 result summaries, with 19 ignored. The separate C/Rust job exercised the memory, threads and file C consumers against an instrumented Rust library. Its valid calibration cases exited successfully; both invalid calibrations emitted an AddressSanitizer report and exited 86.

The atomic model passed its shared-ownership, FFI-handle and budget baselines. All five deliberately broken variants exited 101 and reached the expected assertions for final-owner visibility, reservation or rollback, budget admission and peak sampling. The two archived bundles matched GitHub's digests. Across their three reports, all 33 process records matched their retained logs and cleanup results, and all 393 reported source hashes per report matched the PR-head checkout.

### Native Windows workspace and delivered DLL at `e27e376`

The [native Windows x64 job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667/job/147610311165) passed 1,050 workspace tests per debug/release profile with 17 ignored. The per-profile logs confirm native execution of both C capacity factories, adapter panic and recovery status, UTF-8 path handling, and append headroom at all format ceilings. This supplies the native execution previously pending for those C factories and status checks.

The C and Odin publication fault archives matched GitHub's digests. Independent verification matched 132 C artifact hashes and 1,300 Odin fault-campaign hashes. In each campaign, the DLL actually loaded before and after each operation matched the relocated package DLL, source, feature mask and ABI. Both consumers reproduced the six cases: the healthy commit used three flushes and reopened revision 4. In the five failure cases the writer still showed revision 3, and fresh processes reopened revisions 3, 4, 4, 3 and 3 respectively in mode order. Every case finished at revision 4 with retained revision 2.

The Odin full-NTFS report independently matched its 1,245 artifact hashes. A write failed with native code 112. At zero free bytes a fresh observer recovered revision 3, and after removing ballast retry reached revision 4 with retained revision 2. The private volume was detached and removed.

### Lost follower response and manifest reseed at `e27e376`

The Windows x64 authenticated progress and manifest archives from [run 48103813667](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48103813667) matched GitHub's digests. All 68 progress artifact hashes matched. After the proxy discarded 79 TLS response bytes, the sender still reported local revision 3 and unknown follower progress. A fresh poll after restart reported durable revision 3. When the primary advanced to revision 4, the follower still reported 3 until a later poll confirmed 4. A subsequent refused poll returned unknown and preserved 4 as the last observed durable revision.

After 81 installations, the capped Windows manifest occupied 1,044,480 bytes. Fresh macOS ARM64 CLI processes built from `e27e376` reopened the downloaded directories before and after cleanup, reporting revision 84 in slot 0 in both cases. The replacement directory reported revision 85 in slot 1 with a 73,728-byte manifest. Each reported digest matched the complete selected slot file, and all ten archived files remained byte-identical after inspection.

### Local Darwin ThreadSanitizer at `e27e376`

The hosted macOS ThreadSanitizer job was cancelled before runner acquisition. The local macOS ARM64 run built the workflow's pinned runtime and used nightly-2026-11-12 with instrumented std. Errno reuse exited cleanly; both deliberate race cases produced ThreadSanitizer data-race reports. The clean PR-head workspace, including xtask, then passed 1,245 tests with 19 ignored across 73 result summaries and no sanitizer warning. All eight supervised commands verified cleanup. Runtime SHA-256 was `76318c98e02db32dd62889ce3b1aff11434f3f210bd7cc7f16d05c957838f568`; evidence SHA-256 was `6d3a3724a6c0c3140c15e1a9788ef7212305cdf21ade5c39bc2856c459ccf3fc`. Hosted rerun status is tracked separately on the PR.

### Recovery of cached DATA referenced by a retained catalog page

At `54580c4`, the current root and a retained catalog leaf can share a DATA object when its end precedes or equals the referring page and its revision matches. One regression copies DATA beyond the catalog leaf but before COMMIT, points both references at the copy, and recomputes all affected checksums. The current root successfully reads the copy. Recovery then rejects the retained reference with `Corrupt` before any write or sync, preserving the image. Clearing only the invalid newest slot reopens the intact revision 0. A separate existing case keeps the extent valid and changes the expected revision to isolate the second rejection condition.

All 27 durability tests passed per profile in debug and release on macOS and Docker Linux. All 16 runs of the cache-hit, miss, parent-bound and revision controls detected their mutations. Removing the parent bound specifically caused the corrupted database to open in all four runs. The inventory now has 612 open runtime decisions.

### Retained catalog page admission at `178aed6`

Recovery opened revision 34 with 34 bookmarks at each of the twelve legal nonzero radix shifts from 5 through 60. The fixture checks the complete ID list and reopens revision 0 through the first and last IDs in each leaf. A root shift outside the allowed range or radix returned `Corrupt` before either child was read. An empty left leaf and a child newer than its parent also returned `Corrupt` before the right leaf was read. The durable bytes survived each rejected open unchanged.

The root starts with a parent shift of 64. Every admitted shift must be a multiple of five and strictly less than its parent's shift, so the largest reachable shift is 60. Removing the separate upper-bound check preserves the accepted set. Z3 found no counterexample to this implication and found one when either the parent ceiling or divisibility constraint was removed.

On macOS ARM64 and Docker Linux ARM64, debug and release each passed 27 durability tests and one bookmark-capacity test. The two opt-in capacity benchmarks were skipped. Five named controls were caught in all four runs, covering empty pages, parent shift, radix divisibility, parent birth revision and wire-width conversion. The inventory reconciled 12,010 decisions with zero extraction failures and 606 runtime decisions still open.

### Consolidated candidate checks at `d8f55e0`

The macOS ARM64 workspace passed 1,246 tests in each of debug and release with 19 ignored per profile. All five candidate compatibility profiles from the release workflow passed against its pinned historical sources. In both API transfer directions the follower reopened at revision 4 with retained revision 2 after the primary advanced locally to 5. The snapshot CLI wrong-pin case kept the follower at 3 while local capture reached 4. Typed migration recovered the unchanged precommit image after interruption, preserved unknown fields through a historical edit, and restored the old indexes and write behavior from backup.

The hosted 96-job R1 plan and all 48 case lists matched the local plan byte for byte. Both review files and both inventory files also matched. Each profile selected 2,970 Linux, 2,909 macOS and 32 Windows controls. The hosted Linux coverage report measured 22,599 of 24,299 lines across 48 files with 310 tests passed and one ignored. Every measured file hash matched the PR head. The plan, review and coverage archives matched their GitHub digests. The inventory has 606 open runtime decisions. [Engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48114136268)

The same run's six Linux and Windows operator, coordinator recovery and post-download archives matched GitHub's digests. Every file in the delivered coordinator manifests matched (1,197 on Linux and 1,204 on Windows). Both profiles on both platforms verified all four combinations of pending journal prefix and forwarded request with a second lost reply, stable local replay, two retained roots and unchanged originals. The operator checks used the workflow's frozen CLIs from `2bc8e79`.

Windows backup, restore and compact-copy each reached the NTFS owner quota at 8 MiB with native error 112. All 112 archived file digests matched. Under full quota both source and backup reopened at revision 212 with 64 bookmarks. A separate macOS release build from the PR head reopened copies of the Windows advanced source (revision 213) and backup (revision 212). Both matched the four Windows logical digests, verified all 64 bookmarks and preserved every input byte. Windows tested merge commit `8dc8aef`, which shares the PR head's Git tree.

The [bounded fuzz campaign](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48114136256) passed its 55 replay tests and completed 20,672 executions across 22 targets. The downloaded ZIP matched GitHub's SHA-256. Re-verifying its restored tar archive against the test merge commit reproduced the hosted report byte for byte. The coordinator, schema migration and tree-key targets reached their time limits at 979, 359 and 334 executions. Separate macOS ARM64 ASan runs at the PR head used the restored corpora and committed seeds. Each completed 1,000 executions with an empty crash-artifact directory.

### Retained catalog row validation

At `96ff2bb`, a two-leaf catalog exercises both the first ID of a new radix group and subsequent IDs in that leaf. Duplicating the preceding ID, using the exclusive next ID, crossing into a different group within a leaf or retaining the leaf's birth revision each makes recovery return `Corrupt`. A retained revision immediately below the birth revision opens successfully. The 28 durability tests passed on macOS and Docker Linux in debug and release. All 20 mutation runs caught their injected change.

At `27749b0`, a revision-3 database retains revision 2 and value 42. One checksum-valid edit lowers only the bookmark revision to 1. Another points the current root at genuine revision-1 DATA and preserves the revision-2 bookmark. The two cases independently establish that retained DATA cannot be newer than either its bookmark or the current DATA. Removing the corresponding bound opened each invalid image in all four platform/profile runs. The intact reader rejected both and preserved their bytes. All 29 durability tests and seven controls passed in each run. The reconciled inventory has 599 open runtime decisions.

### Retained catalog branches, page reuse and compaction

At `2b61bcf`, fresh opens accepted sibling radix groups 0 and 31 under one parent. Making the groups equal or moving the second group to 32 independently returned `Corrupt`. A branch reduced to one child was rejected before reading that child, even with a consistent descriptor count. Adding one byte to either a leaf or a branch payload also returned `Corrupt`. All 31 durability tests passed and all four mutations were caught in both profiles on macOS and Docker Linux.

At `f82015b`, the retained DATA image allowed a next collection ID below or equal to the current ceiling of 2. Raising only the retained ceiling to 3 rejected the image without changing it. The 32 durability tests passed and the page-kind, row-accounting and collection-ceiling controls were caught in all four runs.

At `d9a16e8`, a commit at revision 35 reused the complete existing catalog. Adding bookmark 35 at revision 36 reused the left leaf at the identical offset with identical bytes and appended the changed right leaf and a new root. Compaction preserved the source bytes and wrote a smaller destination. Reopening that destination recovered all 35 bookmarks, including both leaf groups and their original revisions. Both profiles passed 33 durability tests plus 15 macOS or 16 Linux compaction tests, and all five mutation controls were caught per run. The Docker Linux compaction suite used an ext4 runtime volume after tmpfs returned `EOPNOTSUPP` in its two ACL tests.

At `09a459e`, a cached DATA reference isolates two budget failures during leaf encoding. With 40 bytes of headroom the bookmark ID fits but its revision does not. With 72 bytes the DATA offset fits but its revision does not. Each refusal returned `Limit`, reclaimed all scratch charges and left the append offset unchanged. Releasing the reserved memory allowed retry at the original offset with all six expected little-endian words. Both error-remapping mutants returned `Busy` in place of `Limit` in each profile.

All 54 mutations bound to the 52 source decisions in `src/storage/codec/catalog.rs` were caught on macOS ARM64 and Docker Linux ARM64 in both debug and release (216 results). All 712 command records verified cleanup. The library and durability suites passed 334 tests per macOS profile and 344 per Linux profile with one opt-in library benchmark ignored per run. These are source-decision and mutation results; compiler MC/DC remains separately tracked.

### In-memory bookmark tree allocation failures

At `9a300f6`, a sorted model follows 20 sparse bookmark IDs from 1 to `u64::MAX - 1`, spanning all five-bit radix levels. The test refuses each successive allocation during insertion and deletion and retries against the same catalog. After each refusal, the live charge, ordered IDs, lookup results and saved root remain intact. Deletions remove alternating IDs, empty the current tree, preserve the complete saved version, and release all tree charges when that version drops. All 18 allocation and lookup error mutations were caught in both profiles on macOS ARM64 and Docker Linux ARM64.

At `4f86db0`, the sorted model also reconstructs the expected branch shift and child groups from the surviving IDs after every edit. This detects stale siblings, incorrect branch collapse, wrong lookup and traversal order, and premature or missing iterator exhaustion. All 23 additional controls were caught in debug and release on both platforms (92 mutation results, 296 supervised commands). The library and retention suites passed 313 tests per macOS profile and 323 per Linux profile with one opt-in benchmark ignored on each. The reconciled inventory now binds all 41 in-memory catalog decisions and all 52 retained-page codec decisions. Across the runtime, 548 decisions still lack individual evidence.

To reproduce the complete retained-page selection at `09a459e`, select the case names with `jq -r '.cases[] | select(.file == "src/storage/codec/catalog.rs") | .name' xtask/tests/mutations.json`. Save them one per line and pass the file to `cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file <file> --output <new-directory>`. Repeat with `--release` and a fresh output directory. The sparse in-memory model uses the `r1-bookmark-tree-` prefix at `4f86db0`.

### Storage format selection and reopen

At `dd9b315`, the same simulated disk checks cover V2, Packed and Extended (64 MiB). Creating revision 0 and copying revision 7 exercise the choice between writing the header first and streaming a packed copy. Reopening with and without a supplied page source checks which source identity the writer retains, compares the durable image before the edit, and verifies that revision 1 reopens after three syncs.

The six controls in `src/storage/mod.rs` with names beginning `r1-storage-format-` were caught on macOS ARM64 and Docker Linux ARM64 in debug and release. All 96 supervised commands verified cleanup. In each profile the library and durability suites passed 337 tests on macOS and 347 on Linux, with one opt-in benchmark ignored on each. The inventory now has individual dispositions for all seven previously open decisions in this file, leaving 541 runtime gaps across the repository.

### Native backup and migration allocation boundary

A competing database handle makes native read-only open return `Busy` before backup or migration can claim the storage lease. In the first debug mutation run at `76dbfad`, remapping an error at either later call survived that test. The allocation-refusal test at `7894ed0` uses a damaged source for backup and zero live-byte headroom for migration. It exercises refusal after the native open succeeds, checks the exact error, and retries against the original bytes with no destination present.

A separate macOS ARM64 experiment at Rust 1.100.0 exposed a process-wide allocation outside the engine budget. When migration was allowed to reach the first read of the page source, refusing the seventh Global request aborted the process. The native crash report traced the 64-byte request through `Source::length`, `Source::access` and the standard library's lazy pthread mutex initialization. The zero-headroom migration case ends before this mutex is first used. Recoverable process-wide allocator exhaustion during that first macOS lock remains an open qualification limitation.

At `7894ed0`, the seven `r1-native-inspection-` controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64. Each of the four clean-source reports matched the seven requested cases, with 27 supervised commands and verified cleanup per report. The library, allocator routing and inspection suites passed 319 tests per macOS profile and 329 per Linux profile, with one opt-in library benchmark ignored on each. Windows qualification for this batch remains pending.

At `76ec089`, eager and paged inspection returned the same two ordered bookmarks after every recoverable allocation refusal. Each refusal released the lease and all selected-allocator scratch. A damaged header with zero live-byte headroom distinguished the paths: eager inspection reached the header and returned `UnsupportedFormat`, while paged inspection returned `Limit` before reading it. All eight `r1-inspection-options-` controls were caught on macOS ARM64 and Docker Linux ARM64 in debug and release. All 120 command records verified cleanup. The library, allocator routing and inspection suites passed 320 tests per macOS profile and 330 per Linux profile, with one opt-in benchmark ignored per run.

At `387825b`, migration admitted the shared page lease and then refused the allocation that boxes its storage backend. It returned `OutOfMemory`, released the lease, and left the destination absent. Retrying reached the damaged source header and returned `UnsupportedFormat`. The error-remapping mutation was caught in all four macOS and Linux profiles. The reconciled inventory has no individually open decisions in `src/storage/inspection.rs` and 525 individually open runtime decisions across the repository.

### Value containers and positional edits

At `5e598d1`, the type tests cover all eleven map and list operations, including owned scan rows and borrowed encoder entries. The positional test compares insertion and removal against a Rust vector at every legal position in a 33-element list, crossing two radix boundaries, then rereads the previous root. All 13 `r1-value-container-` controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64. All 180 supervised commands verified cleanup.

At `715b74f`, each of the eight public kinds returned its expected discriminant. The tests verified the payload and exact wrong-kind error for each scalar accessor (including the sign bit of negative zero), plus byte, map and list lengths. All 22 `r1-value-accessor-` controls were caught in both profiles on both platforms.

At `f9fa9d6`, scalar construction preserved the signed and floating-point bit patterns, copied and owned bytes agreed at both limits, refused owned buffers returned their live charge, and list construction counted every child. All 11 `r1-value-constructor-` mutations were caught on macOS ARM64 and Docker Linux ARM64 in debug and release.

At `28e45b2`, file-origin comparison uses the existing offset lookup to reject untagged values. The regression distinguishes shared memory handles, separately decoded nodes from the same source and offset, and unequal nodes with deliberately colliding identity hashes. Both serialization golden tests and the index collision test passed. All 14 identity and equality controls (including two existing collection controls) were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

At `f316da0`, byte and list edits enforce their existing validated weight cap after saturating addition. A shared-child DAG reached a logical weight of `isize::MAX - 15` without a large physical allocation. Oversized append, insertion and replacement returned `Limit` with the original live charge. The byte-weight test admitted exactly `isize::MAX` including its 16-byte overhead and rejected one additional byte. All four arithmetic controls were caught in both profiles on both platforms.

### Retained descriptor recovery

At `15c2b23`, revision 34 reopened with all 34 bookmarks. Clearing only its slot and witness selected revision 33 with its 33 bookmarks. Keeping the newest slot in place and truncating its resealed descriptor at each payload length from 32 through 55 bytes returned `Corrupt` in both read modes, with the durable image unchanged. All eight `r1-recovery-catalog-` controls were caught in macOS ARM64 and Docker Linux ARM64 debug and release. They cover root-selection error propagation, inline and paged counts and rows, the remaining row count, and initialization of the paged recovery graph.

### Hash-tree lookup and edits

At `acf4b69`, a sparse map places siblings at all sixteen hash nibbles and stores two distinct keys with the same complete hash. Each saved version returns exactly its keys. Traversal visits every key once and propagates an error at every possible stopping position without calling the visitor again. The eight lookup and traversal controls were caught on macOS ARM64 and Docker Linux ARM64 in debug and release.

At `17acd40`, the map capacity, full-hash collision, path sharing and allocation-refusal tests caught all seven selected insertion and removal controls in the same four profiles. Six reuse existing registry cases. Both batches together produced 60 caught mutations and 232 supervised commands with verified cleanup.

At `c101e92`, the list test checks every slot in saved versions of lengths 16, 17, 256, 257, 4096 and 4097 after replacement, tail removal and append. It compares edited, shortened and restored versions independently. The older clear-path test inspects the underlying tail to detect a stale slot even when ordinary lookup would reject its index. All eight `r1-list-shape-` controls were caught on macOS ARM64 and Docker Linux ARM64 in debug and release.

### Allocator and scan-budget boundaries

At `f58298f`, all 24 controls for exact and geometric growth, fallback, provider and budget ownership, and output transfer were caught in debug and release on macOS ARM64 and Docker Linux ARM64. Each profile passed the library, allocation and allocator-routing suites with 329 tests on macOS and 339 on Linux. Each skipped one benchmark. The refusal tests checked the original contents and live charge after failed growth.

At `c90100a`, a one-byte vector with spare capacity accepted three more bytes without allocating. An injected refusal on a larger, representable request returned `OutOfMemory`. Adding `usize::MAX` to the existing length returned `Limit` and preserved the original byte and capacity. The exact test caught `memory-reservation-count-overflow` in debug and release on macOS ARM64 and Docker Linux ARM64.

At `e78923b`, the row-budget arithmetic test modeled the cached row count and visited a real key. It admitted a total of exactly `usize::MAX` bytes, then rejected both an extra header and an extra key byte with `Limit`. Debug and release on macOS ARM64 and Docker Linux ARM64 caught both error-mapping mutations. This exercises arithmetic at the word boundary without constructing a database of that size.

### File region alignment

At `17595ec`, alignment succeeded at the final representable region and for the byte immediately before it. It returned `Limit` for a capacity one byte below that region and when rounding up would overflow `u64`. The existing alignment-overflow mutation was caught in debug and release on macOS ARM64 and Docker Linux ARM64.

### Paged value graph recovery

At `971f0bd`, the eager and paged readers both reopened revision 3 of the valid nested map/list fixture. Resealed objects with duplicate map keys or a trailing scalar byte returned `Corrupt` and preserved the durable image. Clearing the newest slot after clearing its witness allowed the unchanged older graph to reopen at revision 2. All three map/list dispatch, key ordering and payload-end controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

At `c9800c9`, six resealed scalar payloads exercised the null-tag, null-bits, Boolean-tag and Boolean-bits conditions independently. Both recovery modes admitted the integer controls and valid null and Boolean values at revision 3. Both rejected a nonzero null payload and Boolean payload 2. All four mutations were caught in both profiles on macOS ARM64 and Docker Linux ARM64. The original Docker Linux release library run also reported an intermittent last-close lock failure. Its scalar mutation run was completed separately on the same source.

At `9871685`, revision 4 retained a two-region byte value reachable only from revision 2. Read-only open enforced the exact payload length under both witness states. Reducing the byte limit by one returned `Limit`. Altering a payload byte with its checksum unchanged returned `Corrupt` on lookup and full check with the witness present, and during open with the witness absent. A resealed inconsistent length prefix failed at open. All three deferred-read controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

### Linux last-close lock check

At `3e23a7a`, the kernel lock test runs in an isolated test subprocess. It holds a duplicate of the locked file description, closes the original, checks that a second open still gets `Busy`, and then acquires the lock immediately after the duplicate closes. This avoids the interval in which an unrelated test's subprocess can inherit a descriptor before exec. On Docker Linux ARM64 the parallel library and allocation suites passed nine consecutive times per profile (342 tests passed and one benchmark ignored per run).

The changed Linux test file invalidated the whole-file match for five historical runtime records. The current ledger therefore reopens the errno match, identity retry iteration, UID/GID comparison prefix, and the source and destination xattr loops. Their historical test results remain available in the Linux primitives and metadata ledgers.

The `3e23a7a` Linux run also caught the lock mutation and all seven scalar and retained-byte recovery mutations in each profile. The two reports cover 62 supervised commands with verified cleanup.

### Shared value limits during recovery

At `7b34ad0`, the first directory row introduced a list and the next row referenced the same list as a nested child. Paged recovery and full check admitted revision 2 at exactly 48 logical bytes and depth 3. Lowering only the byte limit to 47 or only the depth limit to 2 returned `Limit` and preserved the image. All three cache reuse, weight and depth mutations were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

### Linux filesystem decision requalification

At `b7c4c9f`, the current ledger binds the five reopened Linux decisions directly to exact tests. Docker Linux ARM64 debug and release caught all 12 controls covering the errno match (including all three codes in its invalid-path arm), the three-attempt identity limit, source and destination attribute iteration, and the independent UID and GID comparisons.

### Logical stream I/O boundaries

At `c7ac332`, the logical payload reader preserved its remaining length and CRC when a reader returned an error or reported more bytes than requested. A successful retry completed the CRC for the original sequence. The output sink rejected excess and overflowing counts before writing or changing its CRC. Declared lengths below 80 consumed no input, while an 80-byte frame with the wrong magic stopped after its first word. All four controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

At `a5276b3`, an occupied source returned `Busy` before export wrote any bytes. After closing the writer, zero live-byte allowance reached source acquisition and returned `Limit` with empty output. Retrying with the normal budget reproduced the golden logical stream exactly. In both legacy and extended import, an extra payload byte remained unread together with the checksum and the staging directory was removed. Both mutations were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

At `6de8bf8`, the trailer reader observed a private image containing staged data for extended format. For V2 and packed format, image creation waited until after the trailer check. Injecting a name collision at that point returned `AlreadyExists` and removed the private staging directory. Clean retries in all three formats reopened current revision 5 and retained revision 3 with their distinct byte payloads. All three staging controls were caught in debug and release on macOS ARM64 and Docker Linux ARM64.

On the hosted qualification of `d8f55e0`, macOS release shards 8 and 21 reached the 120-second baseline deadline while Cargo was still compiling xtask and the fuzz workspace respectively. Both archived stdout logs were empty. The pristine Cargo baseline now has a bounded ten-minute deadline for compilation and test execution. Mutant runs retain their two-minute deadline and still require the selected assertion to fail.

The completed hosted run reported 97 successes, two baseline compilation timeouts, 14 cancelled macOS jobs and one skip. GitHub annotated every cancelled job as unable to acquire a hosted runner. On macOS ARM64 at `e5eab89`, both affected optimized baselines completed from an isolated cold build, both named mutations were caught, and process cleanup was verified. The complete registry tests, decision reconciliation and workspace all-targets Clippy checks also passed locally.

On `c7bb206`, the native Windows job passed the RNG, compatibility, quota, maintenance and publication-fault checks, then reached its 30-minute job deadline while optimized workspace tests were still passing. The Windows C/C++ build and 20-case exact-DLL trace were skipped. The native Windows job now has a 50-minute budget. Completion of the exact-DLL trace still requires a hosted run with that workflow change.

At `5daf306`, a logical import that reaches EOF in a byte body returns `Corrupt` in all three restore formats. The extended format previously returned `Io`. The regression truncates both a 16-byte inline value and an 8,192-byte external value. Neither case publishes a destination. Debug and release on macOS ARM64 and Docker Linux ARM64 caught all five affected mutations and passed 24 logical stream and packed BLOB tests per configuration. Each skipped the separate greater-than-1-GiB capacity run.

The hosted bounded fuzz run for `c7bb206` passed 55 replay tests and completed 20,790 executions across all 22 targets. Schema/index migration completed 446 executions and adversarial tree keys completed 344 within their time budgets. The other 20 targets each completed 1,000. Independent extraction of the campaign tar and verification against GitHub's tested merge commit `b7382a1` reproduced the hosted report byte for byte. Its Git tree matches the PR head. [Bounded fuzz evidence](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48558417175)

### PR #112 Windows quota recovery on the pre-timeout-fix head

Windows artifact 16411173295 from [engine run 48558417161](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48558417161) passed independent verification of 112 file hashes and six fixture input hashes. Backup, restore and compact-copy each reported native error 112 after writing 8 MiB. Each retry preserved the partial file, rejected it as a database and produced output matching the backup.

Fresh macOS ARM64 release processes built from `c7bb206` reopened copies of the Windows advanced source at revision 213 and the backup at revision 212. Both verified all 64 bookmarks and matched the four logical digests recorded on Windows. The entire SHA-256 of each image remained unchanged after reopen. The delivered-DLL trace on the replacement PR head is still a separate gate.

### Logical import DATA revision order

On `cd99844`, logical import uses the presence of the previous row to check ordering. A directed test accepts revisions 5, 6, 8 and verifies the parser stops at the first future, duplicate or descending revision. Measuring the unread suffix distinguishes immediate rejection from a later retained-root membership failure. The decision inventory now reports 413 open runtime records, down from 416.

In clean macOS ARM64 and Docker Linux checkouts, debug and release each caught all three ordering mutations and all three existing loop mutations affected by the edit. All four configurations passed the library, allocation and allocator-routing suites. The evidence verifier checked all 24 mutation command records per configuration, including cleanup.

On the preceding PR head `2679273`, [bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350819) passed. Extracting the uploaded tar and re-running the verifier against GitHub's tested merge commit `291c86c` reproduced its report byte for byte. The merge commit and PR head had the same Git tree.

### Current DATA membership and follower manifest recovery

On `5ccab32`, logical import selects the last DATA row after checking strict order and the upper revision bound. It requires an exact revision match before marking that row as referenced. This removes a linear search and an unreachable empty-marker error. The library, allocation and allocator-routing suites passed in debug and release on macOS ARM64 and Docker Linux. Each configuration caught all six selected mutations, including accepting a missing current revision, accepting an orphan and rejecting a valid current root. The inventory reports 412 open runtime records.

The Windows follower-manifest artifact from [PR #112](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745) contains follower directories from before cleanup, after cleanup and after reseeding. Fresh macOS release CLI processes built from the hosted PR head `2679273` reopened copies of all three. Before and after cleanup the follower reported durable revision 84 in slot 0 with a 1,044,480-byte manifest requiring maintenance. The replacement reported durable revision 85 in slot 1 with a 73,728-byte manifest. All three receipts matched the SHA-256 of the selected image and the Windows report. Reading status preserved every file in each directory.

### Logical BLOB limits in retained and current DATA

On `6927e3d`, the stream test restores two distinct 8,192-byte BLOBs with exactly eight logical nodes and a value-weight limit of 8,208 bytes. It verifies the retained and current payloads after reopen. Reducing either limit by one returns `Limit` before reading the rejected BLOB body and removes the staging directory. Export at seven nodes stops before the last BLOB tag. A separate reader test under a zero-byte scratch budget distinguishes a truncated field (`Corrupt`) from a complete field requiring allocation (`Limit`).

Clean macOS ARM64 and Docker Linux builds passed the library and logical-stream suites in debug and release. Each configuration caught all seven mutation controls and verified subprocess cleanup. The inventory reports 408 open runtime records.

The [native macOS job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/job/149290564693) on hosted head `2679273` was cancelled with zero steps and an empty runner name. GitHub annotated it as unassigned after multiple acquisition attempts and reported a macOS ARM64 capacity constraint. Native macOS qualification on that head remains outstanding.

### Linux maintenance recovery on hosted PR head 2679273

The [Linux quota artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16424596021) matched GitHub's ZIP SHA-256 `5aff3f267fd2e005cde00096c6d89a6ff417655f71f945622631c9dfb4b2a35a`. All 14 campaign reports recorded qualification and cleanup. Independent verification matched 4,409 artifact hash entries, the native and maintenance fixture binaries, and 1,121 source file hashes against the archived merge source and the PR-head checkout.

The 12 maintenance campaigns covered 24 operations. Fresh macOS release processes built from `2679273` reopened all 24 Linux source and backup images. Every advanced source recovered revision 213 and every backup recovered revision 212. Each reopen verified all 64 bookmarks, reproduced the four Linux logical digests and preserved the input file's SHA-256.

The [native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/job/149290563734) completed in 29m57s with the extended deadline. A separate audit of [the delivered-DLL trace artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16426748093) matched 170 trace artifact hashes, 52 package hashes and 24 source inputs. The C and C++ DLL copies both matched the packaged DLL SHA-256 `390f5eaef2c63e3e28e92f3d8694c7e98b13f3157b248e886d056f42f54fc583`. For each language, all five accepted cases reproduced the expected transcript, including the 134-cell trace. All five rejected cases exited with status 3 and empty standard output.

### Hosted R1 plan and first Linux shard audit on 2679273

Changes to the mutation runner, planner, decision inventory and engine workflow selected the full campaign. An independent comparison against the registry and ledger at `2679273` verified the exact contents and ordering of every shard list in the [hosted plan](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16422834284). Each profile covers 3,192 eligible Linux cases in 25 shards, 3,131 macOS cases in 25 shards and 32 Windows coordinator cases in one shard.

The first 15 audited Linux artifacts cover debug shards 0, 7–11, 13 and 23, and release shards 0, 3–6, 10 and 19. All 1,023 debug and 895 release mutations produced a passing baseline and an observed failing test on the modified source. For 1,470 outcomes the registry specifies an exact test and its named output changed from passing to failing. The other outcomes used the registered test suites. The audit also matched all 1,121 copied source hashes to the checkout, checked the before/after clean commands, and reconciled 7,618 command reports with their process records and captured byte counts. These are partial results from the [engine run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745).

### Logical value wire dispatch and byte-buffer ownership

On `6f4c7f2`, the logical reader transfers its charged byte buffer directly into the decoded value. An 8,192-byte value now decodes under a 9,216-byte live budget, remains readable after dropping the input, and releases the entire charge on drop. Reinstating the second payload allocation fails this test.

Fixed wire examples verify all eight tags, little-endian scalar payloads including the exact floating-point NaN bits, and rejection of unknown tags before consuming the payload. All 13 encoder and decoder arm mutations were caught in debug and release on macOS ARM64 and Docker Linux. The library, logical-stream and logical integration suites passed in all four configurations, including the frozen logical-v1 fixture. The reconciled runtime inventory has 406 open records.

### Logical copy failure boundaries

On `aedb1f5`, the frozen logical-v1 fixture exercises both ends of a byte-store copy. With the source leased, export and import into that source both return `Busy`. After releasing the lease, a failed first length query propagates `Io`; retry reproduces the fixture and leaves the source byte-identical. An independent length failure on the empty destination returns `Io` and leaves it empty. Retrying import then re-exporting reproduces the fixture, including its retained root.

A packed preflight sweep refuses each allocator request in turn, checks `OutOfMemory` and verifies scratch usage returns to its entry level. The existing shared-value expansion test independently detects errors during final restore validation. All five propagation mutations were caught on clean macOS ARM64 and Docker Linux builds in debug and release; the library and both logical integration suites passed. The runtime inventory reports 401 open records.

The local macOS ARM64 workspace release run on `aedb1f5` exposed a fixture timing failure. A malformed replica description returned the test process deadline error before the parser rejection could be observed. On `cbdd9a1`, the shared fixture allows 30 seconds for non-timing checks. The timeout-specific tests still set their own deadlines and the CLI defaults are unchanged. The full macOS `cargo xtask check --skip-odin` rerun passed, including workspace debug and release, CLI and C consumers. Both profiles observed the expected parser rejection and timeout outcomes. Docker Linux passed the replication progress test group in both profiles. This local run supplements the still-unassigned hosted macOS check.

The follow-up audit on `2679273` reconciled 36 of the 50 planned Linux profile shards, including the 15 previously audited. The cumulative totals are 2,681 debug and 1,916 release mutation outcomes, 18,269 command records and 3,516 named assertions with both the original pass and the modified failure present in the captured output. The unaudited debug shards at this checkpoint were 1, 5, 16 and 21. The unaudited release shards were 2, 8, 9, 12, 14, 16, 17, 18, 20 and 22. [Hosted R1 plan and initial verification](#hosted-r1-plan-and-first-linux-shard-audit-on-2679273)

### Object append dispatch and segment boundaries

At `7701bdc`, a regression test appends identical three-part objects using fresh-file, contiguous-buffer and segmented-buffer writers. It checks a buffered prefix, empty parts, a payload crossing the 64 KiB segment boundary and the exact byte order in each destination. A fresh-file write error propagates to the caller. The existing budget fallback test distinguishes successful buffering, a limit-triggered prefix drain and allocator refusal.

All 11 selected mutation controls were caught in debug and release on macOS ARM64 and Docker Linux. The library, allocation and compaction suites passed in all four configurations, including byte-for-byte compact copies, retained roots and failed-copy recovery. The reconciliation now leaves 393 runtime records, including 106 in the storage codec and 31 in its object functions.

### Complete Linux debug mutation evidence on 2679273

All 25 Linux debug shards from [engine run 48585350745](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745) passed independent transcript review. The 3,192 selected cases exactly cover the planned Linux registry. The audit reconstructed each Cargo invocation from its case, matched it with a passing baseline, checked the captured failure and exit code 101, and verified cleanup. To check the retained report bytes after download, run the following from the repository root.

```sh
evidence=$(mktemp -d)
gh run download 48585350745 --repo qxuken/miniature-octo-happiness \
  --pattern 'r1-ubuntu-latest-debug-*-1' --dir "$evidence"
index="$PWD/docs/decisions/r1-linux-debug-2679273.sha256"
(cd "$evidence" && shasum -a 256 -c "$index")
```

At this checkpoint the same audit had also verified 2,426 Linux release outcomes and 378 macOS outcomes (252 debug and 126 release). Across the 47 shards, 4,584 outcomes had named assertions with matching pass/fail transcripts and 23,829 command records matched their captured process reports. These results apply to the hosted PR head. The [Linux debug checksum index](decisions/r1-linux-debug-2679273.sha256) identifies the 25 extracted reports.

### Packed directory reuse and overlay selection

At `9628699`, six new mutation controls exercised local page reuse, copying pages into another image, and application of updates and deletions. All six were caught in debug and release on native macOS and Docker Linux. The regression checks unchanged siblings, updates and deletions against both current and retained views after compaction and reopen. A byte-for-byte comparison with the preceding implementation matched both the primary image (114,688 bytes, SHA-256 `596e31fcf40fd2f0a0ab13b717af37270f32d08552f31beedf50c46101da0481`) and the compacted image (57,344 bytes, SHA-256 `3bbf899694d6eeb56f55cac9874f1d53d5e5de922f545e2888cf636f090df22a`).

Both release workloads used a 64 MiB reader budget and verified the current and retained rows. The one-key edit appended 16,384 bytes at one million keys and 20,480 bytes at ten million keys on both platforms. At ten million keys the retained and current revisions were 4884 and 4886. Timings are single observations during concurrent build activity.

| Platform | Keys | Read-only reopen | Full check | Peak charged reader bytes |
| --- | ---: | ---: | ---: | ---: |
| macOS | 1,000,000 | 134 ms | 138 ms | 4,416,216 |
| Linux | 1,000,000 | 114 ms | 113 ms | 4,416,208 |
| macOS | 10,000,000 | 1.211 s | 1.213 s | 49,456,408 |
| Linux | 10,000,000 | 1.132 s | 1.125 s | 49,456,400 |

The source inventory now records 377 open runtime decisions, down from 393 after simplifying the dispatch and adding the controls.

The local archive `target/archived-proof/packed-directory-9628699.tar.gz` contains the four mutation transcripts, captured images, capacity logs, inventory and test commands. Extraction verified the four report files and both image comparisons. The [checksum index](decisions/packed-directory-9628699.sha256) records the archive digest on the first line and selected extracted files below it. The NAS copy is pending.

### Windows coordinator mutation transcripts on 2679273

All 32 planned Windows coordinator cases passed transcript review in both debug and release. Each original executable passed its exact test. Each changed executable failed the same test with exit 101 and the diagnostic specified by the coordinator oracle. The audit reconstructed each single source replacement from the registry, compared all patch files to those bytes, and matched the 128 archived executable hashes. Across both profiles all 274 captured output pairs matched their command reports. Both reports matched the same 1,121 frozen source file hashes.

The downloaded [debug archive](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16426415985) matched GitHub SHA-256 `fdfcc124b942505a9c6be80fdad4b852361f5b8e30d5cc0bcceb2581f4029b37`. The [release archive](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16425790728) matched `a336776851b238f9c8b8f245168f402ef0c7ee959136e065f49d21b9a1e6281e`. The [report checksums](decisions/r1-windows-2679273.sha256) identify the extracted evidence files.

### Complete Linux release mutation evidence on 2679273

All 25 Linux release shards in [run 48585350745](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745) passed. Independent transcript review found every one of the 3,192 planned controls exactly once. For the 2,433 controls with a named test, that test passed on pristine source and failed on the mutant. The other 759 controls produced the registered suite's expected failing exit after a passing baseline. The audit matched 12,688 command records to captured output and process reports, verified cleanup and reconciled all 1,121 copied source hashes. Linux debug and release now account for 6,384 verified outcomes on this head.

The [release checksum index](decisions/r1-linux-release-2679273.sha256) identifies all 25 extracted reports. To replay the digest check, use the debug download instructions above with artifact pattern `r1-ubuntu-latest-release-*-1` and index `docs/decisions/r1-linux-release-2679273.sha256`.

### Fresh append completion before publication

At `024781a`, the finalization regression compares the staged candidate to a buffered file candidate before publication. Both produce the same descriptor, end offset and DATA/COMMIT bytes. Dropping the file writer after encoding releases zero additional charged bytes. Skipping the final drain caused the read at the candidate offset to return an I/O error. Rejecting staged output failed the in-memory reference encoding. Retaining the empty window through finalization held 8,192 extra charged bytes until the writer was dropped.

All three controls failed the intended named test on native macOS and Docker Linux in both debug and release. The library and five integration suites passed in each profile (383 tests on macOS and 394 on Linux, with eight ignored per run). The inventory reconciled 375 open runtime decisions. The local archive `target/archived-proof/encoder-finalization-024781a.tar.gz` contains 194 files verified after extraction. The [checksum index](decisions/encoder-finalization-024781a.sha256) identifies the archive, four mutation reports, baseline logs and inventory review.

### Pruning stale DATA offsets during encoding

At `38b10a2`, a directed encoder test starts with three bookmarks, including two for the same DATA revision. Extended format preserves the cache at exactly 72 entries and prunes at 73. Packed format preserves it at 73. On the pruned path the current revision was absent and had to be appended. The two distinct retained revisions kept their original offsets, the duplicate bookmark shared its DATA entry, and an unrelated revision disappeared from the index. The extended-format append bytes matched across the threshold.

Refusing each allocation in the pruning encode returned the expected out-of-memory error, restored live-byte accounting, and preserved the original cache for retry. Nine controls covered format selection, the threshold, iteration, hits and misses, sorting, deduplication and propagation of the two allocation errors. All nine failed the intended named test in debug and release on native macOS and Docker Linux. In each profile the library and five integration suites passed 384 tests on macOS and 395 on Linux, with eight ignored per platform. The source review now has 368 open runtime decisions.

The full local macOS `cargo +1.100.0 xtask check` also passed on this commit, including debug and release workspace tests, the renamed consumer, the native ABI checks, and both Odin examples linked to the Rust shared library and static wgpu-native. The [archive checksum index](decisions/data-cache-pruning-38b10a2.sha256) identifies the per-profile reports, platform test logs, full macOS log and reviewed inventory. The local proof archive is `target/archived-proof/data-cache-pruning-38b10a2.tar.gz`.

### COMMIT catalog layout and trailer budget

At `92246c7` the catalog layout test compares every little-endian COMMIT payload word against the expected fields. With extended format, zero bookmarks produce an inline count of zero and one bookmark produces a page reference. With v2, one and 64 bookmarks remain inline. At 65 bookmarks v2 writes the marker, count and an offset pointing to a preceding CATALOG object. The existing cache-sharing test distinguishes construction of each empty cache from reuse of its acknowledged cache. Eight controls exercise the two cache inputs, empty catalog handling, format choice and count threshold.

At `35442d0` the encoder reuses an existing catalog page. With 80 bytes of budget headroom the count word returns `Limit`. With 92 bytes the count fits and the root-offset word returns `Limit`. Translating either failure to `Invalid` failed the assertion at its respective headroom. The charged bytes return to baseline after each refusal and the successful retry reuses the original catalog offset and DATA cache.

The two batches caught all ten controls in native macOS and Docker Linux debug and release, for 40 verified mutant outcomes. All four configurations passed the library, compaction, allocation, packed-directory, packed-BLOB and storage-capacity baseline suites at both commits. Reconciliation found zero open runtime records in `encode_with_append` and 360 across the runtime. The two local proof archives are under `target/archived-proof/`. Their indexes identify the archives and the extracted reports. [Catalog layout checksums](decisions/commit-catalog-layout-92246c7.sha256) · [Trailer checksums](decisions/commit-trailer-35442d0.sha256)

### December 10 lockfile and crate checksum review

All 14 tracked lockfiles at `ced9fd6` passed cargo-audit 0.22.2 against 1,640 advisories on December 10, 2026. Every report recorded zero vulnerabilities and zero warnings, with empty ignore, target-architecture and target-OS lists and no severity filter. Each of the 141 distinct locked registry package versions had a cached crate archive matching its lockfile checksum. [Frozen RustSec database](https://github.com/RustSec/advisory-db/tree/b6bd079d7ce4e1ea314929f0f34728f9a4bef488)

Fresh extraction of `target/archived-proof/dependency-scan-ced9fd6.tar.gz` restored the scanner, database, lock inputs and reports. All 14 reruns reproduced stdout and stderr byte for byte. The [checksum index](decisions/dependency-scan-ced9fd6.sha256) identifies the archive and its contents. The release gate still requires review of the final source, package notices and approvals.

### Paged value materialization and cache integrity

At `c637d61`, the test recovers an actual v2 directory and materializes the same map with a preallocated and an initially empty value cache. A standalone byte value leaves the cache empty. Both map reads share the byte node also referenced by the nested list. Re-reading either cached object issues zero backend operations with an I/O failure armed. An unaligned request for the same region still returns `Corrupt`. Dropping the cache releases exactly the allocation for its slots in both paths.

At `ced9fd6`, directed tests distinguish an absent index, an unmapped region, an interior-region marker, an unknown shape and an end before the requested offset. Each returns `Corrupt` before I/O. An intact boolean from the v2 fixture loads successfully. Changing only the stored digest or only the boolean payload fails the respective digest check. Independently resealed fixtures with an oversized payload length or nonzero padding also fail.

Across both batches all 14 controls failed their named tests on native macOS and Docker Linux in debug and release, for 56 verified mutant outcomes. Both commits passed the library, compaction, allocation, packed-directory, packed-BLOB and storage-capacity baseline suites in all four configurations. No runtime decisions in `load_cached` remain open in the ledger. The inventory has 346 open runtime decisions overall. The [cache checksum index](decisions/paged-value-cache-c637d61.sha256) and [integrity checksum index](decisions/paged-value-integrity-ced9fd6.sha256) identify the two extracted and verified proof archives under `target/archived-proof/`.

### Combined x64 package notices and portable inventory paths

Fresh downloads of the combined replication/CRDT packages from run 48585350745 matched GitHub’s ZIP digests. Both packages identify merge commit `291c86c`, whose Git tree matches PR head `2679273`. The audit matched all 1,121 source inputs per package and all 45 Linux and 52 Windows payload hashes. On each platform the 15 package entries supplied 31 notice files. Each declared license, package manifest and delivered notice matched its source, including 13 distinct checksummed registry archives. The two standard-library notices matched the previously verified Rust 1.100.0 notice digest. These artifacts contain C and C++ consumers. [Linux x64 package](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16423179802) · [Windows x64 package](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/artifacts/16425768868)

The Windows notice inventory used backslashes for packaged file paths. Reading it directly on macOS failed to locate the first notice. Interpreting the paths as Windows paths allowed all 31 comparisons to pass. At `4a2fd62` the collector emits slash-separated paths for both destination files and source-relative references. The nested-license regression passed in debug and release on macOS and Docker Linux. A fresh private macOS arm64 combined package passed relocation and ABI checks. Independent review matched its 47 payloads, 1,132 source inputs and 33 package notices. Native Windows execution of the new producer and final release notice approval remain pending.

A fresh extraction of the local archive `target/archived-proof/x64-notices-4a2fd62.tar.gz` reproduced the three package audits. The [checksum index](decisions/x64-notices-4a2fd62.sha256) records the archive, both downloaded ZIPs, producer manifest and verification inputs.

### Restored arm64 delivery packages at 4a2fd62

The portable notice-path producer at `4a2fd62` built eight private packages on macOS arm64 and Docker Linux arm64. Each platform built base, replication, CRDT and combined feature masks, all with Odin bindings. The combined packages also included Rust source. Fresh extraction verified every payload digest, exact ABI feature mask, source identity and all 1,132 source input hashes per package. The four profiles contained 22, 42, 33 and 1,217 payload files per platform. All 24 restored C, C++ and Odin consumers ran successfully, including allocation failure and retained-file reopen checks.

The first Linux attempt stopped at the Odin link step in the plain Rust image. The successful run used the image containing Clang with the same pinned Rust 1.100.0 toolchain and Odin compiler. Independent extraction also detected AppleDouble metadata entries in the initial macOS proof tarballs. Repacking with filesystem metadata disabled produced exactly the manifest file set. All twelve macOS consumer runs passed again from those archives.

The notice audit verified 188 package notices against their source bytes, ten Rust standard-library notices against the corresponding toolchains, and eight Odin licenses and compiler hashes. Both extracted Rust source packages built in read-only, network-disabled Linux containers with four separately supplied, checksummed registry crates. Both binaries passed the typed index/update, committed CRDT policy, repeat-sync and wire checks. Their SHA-256 was `fd175b10ded3936de036de9bbfd8e73ff662c1cb5c4a87248dd580ac6a1d3c75`. Both empty-cache builds failed to resolve dependencies as expected.

Fresh extraction of the local `target/archived-proof/arm-packages-4a2fd62.tar.gz` reproduced the manifest and notice audits. The [checksum index](decisions/arm-packages-4a2fd62.sha256) identifies the eight delivered archives and isolated build logs. Native Linux x64 and Windows x64 qualification of all four profiles on this source and off-machine proof custody remain pending.

### Native x64 delivery evidence for PR #112

Both minimum-Rust controllers reported success on clean merge source `291c86c4ed0fd98832f91d074a4e008785ffe187` in [run 48585350745](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745). Each supplied a combined package and three isolated feature profiles (base, replication and CRDT). Independent replay downloaded each ZIP, compared its SHA-256 with the Actions artifact digest, then hashed every file named in the controller's `artifact_sha256` inventory. Windows inventory paths were interpreted as Windows paths.

| Native lane | Artifact ID | ZIP SHA-256 | Files present and matching |
| --- | --- | --- | ---: |
| Windows x64, NTFS | 16426800270 | `8e882a91c9055ed9fa1e7bb483a12838c541cd570b17e85ab5e8818d6f5fd214` | 2,803 / 2,803 |
| Linux x64, ext4 | 16425951407 | `bbfc0961a9e0ca900798d67806b73e110cc244f1d6e98714d800b07535c62ec8` | 5,066 / 5,066 |

These digests bind the evidence to the hosted merge source. The subsequent portable notice-path change still requires native x64 delivery qualification on the release candidate.

### Darwin TSan workspace deadline on PR #112

The [failed TSan job on main](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48016209530/job/147305772896) hit the workspace command deadline at 2,400.54 seconds. Its retained process report records verified cleanup. Compilation took 2 minutes 37 seconds. The last test output shows five of six xtask supervision tests completed and the suite still running. The [TSan job on the PR merge source](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/job/149290573224) passed calibration and the complete workspace in 37 minutes 54 seconds.

The TSan workspace now has 45 minutes inside the existing 55-minute job. Calibration, race diagnostics, workspace coverage, cleanup and artifact upload keep their existing checks. ASan keeps its 20-minute workspace deadline. The hosted pass above used the prior 40-minute deadline.

### Four-platform private delivery and bounded fuzzing at 291c86c

The maintained verifier accepted all 16 private packages against the Git archive of `291c86c4ed0fd98832f91d074a4e008785ffe187`. The macOS arm64 and Docker Linux arm64 lanes rebuilt with Rust 1.100.0. Linux built and ran the accepted campaign on ext4. The x64 lanes came from the hosted run identified above. Each lane passed debug and release workspace checks, the combined package's 134-cell trace, and package checks for base, replication and CRDT. The controller inventories contained 5,071 files on macOS arm64, 5,074 on Linux arm64, 5,066 on Linux x64 and 2,803 on Windows x64.

The same verifier invocation bound the [bounded fuzz campaign](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350819) to the source archive. All 22 targets completed, with 21,053 executions in total. Restore the four lane directories and the fuzz tar, preserving its empty artifact directories, then run:

```sh
cargo +1.100.0 xtask verify-delivery \
  --source 291c86c4ed0fd98832f91d074a4e008785ffe187 \
  --matrix "$matrix" --require-isolated --fuzz "$fuzz/ci"
```

The [checksum index](decisions/private-delivery-291c86c.sha256) covers both downloaded ZIPs, both arm64 tarballs, the fuzz tar, the JSON verifier report and their local archive. Extraction of `target/archived-proof/private-delivery-291c86c.tar.gz` reproduced every member digest. This checkpoint qualifies the hosted merge source. Final candidate qualification and the extended fuzz campaign remain open.

### Snapshot reopen mode and visitor error propagation

At `28576d4`, the same two-byte v2 value distinguishes eager and paged reopen. Arming a read failure after eager reopen still returns the exact bytes. After paged reopen the copy returns `Io` with the destination intact, then succeeds after clearing the fault. A read failure during paged reopen returns `Io` and a retry opens the image. The test caught forcing either mode and changing the paged open error to `Invalid`. All 32 packed BLOB, paging and retention tests passed in each configuration. [Reopen proof checksum](decisions/open-mode-28576d4.sha256)

At `baa6423`, visiting an empty valid collection succeeds. A collection ID from a different database returns `ForeignStore`, and an absent ID from the same database returns `NotFound`. Neither error invokes the visitor. Independently translating either error to `Invalid` failed the named assertion. All 26 engine decision and transaction tests passed in each configuration. [Visitor proof checksum](decisions/snapshot-visit-baa6423.sha256)

Both batches ran in debug and release on arm64 macOS and Docker Linux. Replaying the restored receipts verified the clean source, exact baseline tests, all 20 expected mutant failures and process cleanup. The reconciled inventory now has 342 open runtime decisions, down from 346. Driver and tooling gaps remain at 182 and 7,467 respectively.

### Darwin TSan replay at d7507bb

The updated controller ran the full instrumented workspace in 1,907.35 seconds on native macOS arm64. All 73 test summaries passed (1,296 tests passed and 19 were ignored). The supervision test still running at the deadline on main completed successfully. The errno-reuse calibration exited zero, and both deliberate races produced the expected diagnostic and SIGABRT. The controller confirmed the pinned runtime digest after execution and all four process reports confirmed cleanup. [Replay archive checksum](decisions/macos-tsan-d7507bb.sha256)

On the earlier hosted source, engine attempt 1 completed 109 jobs successfully and skipped one. Ten macOS jobs were cancelled with runner ID zero and no test steps. The 91 completed Linux and macOS R1 profile shards supplied 45,787 command receipts for independent review. Linux ran 3,192 controls per profile. The completed macOS shards ran 2,505 debug and 2,631 release controls. Nine macOS R1 shards received no runner in this attempt. [Hosted engine run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745)

The [native macOS retry](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48585350745/job/149583973056) acquired a runner and passed on the same source, including maintenance exhaustion, interruption and native consumer checks. The nine cancelled R1 profile shards still need qualification on the integrated head.

### Integrated private delivery at db6b4c9

The clean merge source `db6b4c90ae4b759cea73ba0d658af3760015106a` has the same Git tree as PR head `ac4cffc`. Rust 1.100.0 built the four arm64 package profiles on native macOS and Docker Linux/ext4. The corresponding x64 packages came from the [Windows minimum-Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48670881460/job/149596275416) and the [Linux minimum-Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48670881460/job/149596275523).

Fresh extraction and `verify-delivery --require-isolated` verified all 16 private packages, both workspace test profiles per lane and each combined package's 134-cell trace against the Git archive. Removing one notice from the extracted Windows base package rejected the inventory. Restoring its bytes reproduced the original verifier report exactly. A separate check compared all 368 notice entries across 164 package records with local source or checksum-pinned registry archives. It read Windows notice paths directly as portable relative paths.

The [bounded ASan run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48670881474) completed 20,699 executions across all 22 targets. Re-verifying its restored tar reproduced the hosted report byte for byte. Stable Rust passed the same 55 deterministic replay tests in debug and release on both arm64 platforms. The [checksum index](decisions/private-delivery-db6b4c9.sha256) covers the delivery archives, notices, fuzz artifact, replay logs and verifier reports in `target/archived-proof/private-delivery-db6b4c9.tar.gz`.

The hosted R1 plan matched the locally generated matrix and case lists byte for byte. Its registry calls for 3,279 controls per Linux profile, 3,218 per macOS profile and 32 per Windows profile. Both Windows profiles passed independent receipt verification, including cleanup and source provenance for all 137 commands per profile. A planned count grants no execution credit.

### Transaction validation at 9d67161

The existing transaction decision table catches skipping collection observations, skipping point observations and accepting the removal of a point's collection. A new packed-directory test injects an I/O failure while validation rereads an observed key. The commit returns `Io`, closes the draft as aborted, preserves the exact durable image and revision, and leaves the writer usable. Retrying the deletion in a fresh transaction publishes exactly once and reopens with the key absent. Translating the validation read failure to `Conflict` fails this test.

On macOS and Docker Linux arm64, debug and release each passed 23 transaction and packed-directory tests and caught all four mutants. Two opt-in capacity workloads were excluded by their normal ignore markers. Archive replay checked the exact named baseline and mutant results, source identity and process cleanup. All four previously open decisions in `Transaction::validate` now have directed evidence. The source inventory has 338 open runtime decisions. [Validation proof checksum](decisions/validated-observations-9d67161.sha256)

### Transaction overlays and cache reuse

At `ab5f332`, 26 transaction and engine decision tests passed per profile on macOS and Docker Linux arm64. Six existing controls distinguish first and repeat point observations, a staged read from a base read, and an update to an existing draft from the first assignment. [Overlay proof checksum](decisions/overlay-branches-ab5f332.sha256)

At `4451bc2`, the debug and release baselines each passed 298 tests on macOS and 308 on Linux, with one ignored per run. Disabling recovered-value cache reuse changed an expected allocation refusal into a corruption error. Discarding a successful cache fork left the cache borrowed and reached the owned-state assertion. Across both batches, all 32 named mutant executions failed as expected and fresh archive extraction reproduced the checks. Reusing these pairs for five outer branch decisions reduced open runtime decisions from 338 to 333. [Cache proof checksum](decisions/cache-branches-4451bc2.sha256)

### Extended campaign and microbenchmarks at db6b4c9

On macOS arm64, all 22 AddressSanitizer targets passed with seed 3 and 1,410,844 completed executions. Each target ran up to 100,000 inputs or 120 seconds with a 10-second per-input timeout and 2,048 MiB RSS limit. Ten reached the input cap. The retained corpus has 7,927 generated files. Each libFuzzer content-addressed filename matched its bytes, and a fresh extraction verified independent SHA-256 digests for every file and each of the 22 executed binaries.

Three release benchmark samples on the same source covered 17 cases. Median time per operation was 8.83 ms for a fully synchronized commit, 9.18 ms for a retained-history commit, 4.75 ms for reopening that history and 27.74 ms for compaction retaining history. The summary CSV retains every case and its observed range. The host's default Rust 1.99.1 refused the benchmark build before execution. All three recorded samples used Rust 1.100.0.

The local archive `target/archived-proof/extended-campaign-db6b4c9.tar.zst` contains the tested Git source pack, executables, corpora, process records, benchmark samples and stable replay logs. After extraction, the maintained delivery verifier checked the extended campaign and benchmarks against the four-platform, 16-package matrix. Its JSON matched the original report byte for byte. Off-machine custody and final release qualification remain open. [Extended campaign checksums](decisions/extended-campaign-db6b4c9.sha256)

### Map depth and byte-slice input invariants

Four [reviewed input invariants](decisions/value-input-invariants.md) reduce the open runtime count from 333 to 329. Three concern depth recomputation in an edited map, where traversal can propagate only callback errors and the depth callback always succeeds. The fourth concerns the maximum byte length of a valid Rust slice. Comparing all 11,995 inventory records changed only these four dispositions. They carry invariant status and earn no independent decision-pair credit. The cache batch's macOS and Linux logs also confirm that both profiles passed the nested-depth and visitor early-exit regressions.

### Hosted TSan confirmation at db6b4c9

The [macOS arm64 TSan job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48670881460/job/149596275616) passed on the PR merge source. The workspace command took 2,336.23 seconds and reported 1,296 passes, 19 ignored and zero failures in 73 summaries. Both deliberate races produced the expected TSan diagnostic and SIGABRT. The errno-reuse control exited successfully. Artifact review matched all 394 source hashes to the frozen checkout, verified all eight command receipts and checked the recorded runtime digest against the runtime build manifest. The [downloaded artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48670881460/artifacts/16470083239) matched GitHub's SHA-256. [Local archive checksum](decisions/hosted-tsan-db6b4c9.sha256)

### Page source error propagation at 639eeab

The packed-reopen allocation sweep detected the boxed backend refusal on the fourth selected-provider request and the shared lease refusal on the fifth. On each real refusal the unmodified implementation returned `OutOfMemory`, released its allocations, reopened the same disk and recovered the original bytes of both the current and retained BLOBs. A separate paged read test observed `Io` on an injected read failure, cleared the fault and read the value through the same database.

Changing any of these three propagated errors to `Invalid` failed its designated test. Both debug and release passed all 14 allocation and paging tests on macOS arm64 and Docker Linux arm64. Fresh archive extraction verified the named failures and process cleanup for all 12 mutant executions. The inventory has 326 open runtime decisions. [Paging source proof checksum](decisions/paging-source-639eeab.sha256)

### Paged backend lease ownership at 4c9b438

A second paged opener must receive `Busy` while the first database holds the backend lease. The refused opener makes zero unlock calls. Its competitor can still read the retained map. Dropping that snapshot leaves the lease active, dropping its database unlocks exactly once, and a successful reopen and close performs the second unlock. The durable image remains byte-identical.

All 15 paging and allocation tests passed on macOS arm64 and Docker Linux arm64 in debug and release. All four configurations detected each of three changes: translating lock contention to `Invalid`, unconditionally unlocking a refused lease and skipping the successful owner's unlock. Fresh archive replay verified the designated failing assertion for each change. The inventory has 324 open runtime decisions. [Lease proof checksum](decisions/paged-lock-4c9b438.sha256)

### Hosted Linux ASan and atomic models at db6b4c9

The x86-64 workspace ASan run passed 1,343 tests in 73 summaries with 19 ignored. The shared-runtime C/Rust run passed the memory, thread and file consumers; each language's valid control succeeded and its invalid control emitted an ASan diagnostic with the designated exit code 86. The ownership, FFI and budget models passed their baselines. All five broken model controls reached their designated failing processes. Independent artifact review checked all 33 command receipts, log sizes, cleanup and the 394 pinned source inputs in each report. The two downloaded ZIP files matched the digests supplied by GitHub. [Hosted archive checksums](decisions/hosted-asan-db6b4c9.sha256)

### Compatibility endpoints exercised at db6b4c9

On macOS arm64 and Docker Linux arm64, two independent builds from the candidate commit ran the storage, snapshot and typed profiles. Each storage writer produced revision 4 and retained revision 2. Both readers reopened both images and rejected the unsupported format with the original bytes intact. Both snapshot directions recovered follower revision 4 with retained revision 2 while the primary advanced locally to 5. The duplicate follower receipt matched the first receipt and its digest matched an independent export. The typed V1 and V2 fixtures checked interruption before commit, preservation of new and unknown fields through a legacy edit, migration completion, and old indexes and writes after restoring the backup.

The hosted Windows NTFS run used the same controller source with the workflow's frozen historical endpoint pairs. The typed, storage and snapshot reports passed. The snapshot CLI shipped revisions 3, 4 and 5. A wrong peer pin left the follower at 3 after local capture of 4. The Study peers reopened with both retained roots and converged at revisions 8 and 8; repeat synchronization preserved those revisions. The record for these Windows lanes applies to their named historical binaries. A same-source candidate endpoint run on Windows remains open.

Fresh extraction verified 176 Windows command receipts across six reports and 416 recorded file hashes, plus 86 commands and 305 file hashes per arm64 platform. The endpoint audit checked the executed fixture and identity executable hashes, Git archive commit IDs and the original Cargo.lock blob IDs for the three core profiles. The archive contains the four original hosted ZIPs and the arm64 evidence and executables. [Compatibility proof checksum](decisions/compatibility-db6b4c9.sha256)

### Historical endpoints against the integrated candidate

All five release compatibility profiles passed with `db6b4c9` as the new endpoint on native macOS arm64 and Docker Linux arm64. Storage, snapshot wire and typed migration ran against their historical fixtures. The authenticated snapshot CLI paired the candidate with `315068f`, and the Study CLI paired it with `fb80989`. Linux compiled and ran with networking disabled, using the original lockfiles and vendored dependencies.

The snapshot CLI's three acknowledged revisions (3, 4 and 5) matched the three independently exported file digests. The wrong-pin attempt captured primary revision 4 locally while the follower remained durable at revision 3. Its files were unchanged. Study recovered both retained roots and converged to total 36, goal 80, limit 20 and lessons 1–4. Repeated synchronization and restart preserved each run's revisions: 7/7 on macOS and 9/9 on Linux.

The restored archive verified 555 declared file hashes and 169 command receipts per platform, including the Study worker and its parent receipt digest. All ten historical/candidate source tar files matched byte for byte across platforms. Native Windows release qualification of the candidate against these historical endpoints remains open. [Five-profile archive checksum](decisions/release-compat-db6b4c9.sha256)

### Candidate operator recovery at db6b4c9

Native macOS arm64 and isolated Docker Linux arm64 ran the 85-outcome incident rehearsal against the candidate's debug and release admin and coordinator binaries. The physical fixture reopened at revision 4 with value 21 and retained revision 2 with value 11. Its logical export matched the frozen input byte for byte. A stale restore reported that it was behind at revision 3; restoring the corresponding journal aligned revision 4 and allowed the next write at revision 5.

A fresh observer read revision 5 and value 77 from the handoff checkpoint, with journals for slots 0 and 1023. After continuing on the restored set, the observer read revision 7 and value 111. Both offline journal acknowledgments reported their exact committed revisions, 6 and 7. The mixed journal set and the old credential were rejected. The drill uses synthetic authority selection; intended-account acceptance and external fencing remain deployment gates.

On the hosted x86-64 Linux and Windows lanes, the same controller exercised the frozen `2bc8e79` admin and coordinator binaries in both profiles. Fresh extraction verified 680 command receipts across the eight runs, executable and fixture hashes, the three backup digests per handoff, and the final observer output. The local Linux container ran as root. Native Windows execution of the candidate binaries and intended-account acceptance remain open. [Operator recovery archive checksum](decisions/operator-recovery-db6b4c9.sha256)

### Authenticated snapshot month at db6b4c9

The native macOS/APFS primary and Docker Linux/ext4 follower completed 30 logical days, 31 snapshot installations, 32 polls and 63 authenticated exchanges on the same candidate. Each daily heartbeat made the local revision one higher than the follower's durable receipt. Shipment replies were lost on days 7, 14, 21 and 28. Polling recovered the captured revision on every one of those days. The final transfer closed the gap at revision 93. On reopen the follower verified 31 retained views, and its selected 36,851,712-byte image matched the final export byte for byte.

Across the 30 daily rows, commit times at p50/p95/p99 were 12.873/28.448/38.806 ms, capture times were 106.883/192.474/193.886 ms, and poll times were 1.203/2.078/2.080 ms (nearest rank; p99 is the slowest observation). These observations apply to this accelerated local workload. Fresh extraction verified all 36 supervised commands, 124 file hashes, four executed binaries, the independent CSV schedule and the durable receipt. The controller removed private credentials and retired its owned Docker container and volume. [Snapshot month archive checksum](decisions/snapshot-month-db6b4c9.sha256)

### Study peer convergence at db6b4c9

A macOS/APFS peer and a Docker Linux/ext4 peer made independent offline edits during each of 30 rounds. Every round checked the locally committed revisions, remote acknowledgment counters, convergence and repeat sync. Six paired process interruptions reopened the exact previously observed state. At the final reopen both peers were at revision 67 with 1,395 minutes, goal 230, limit 10 and lessons 2 through 61. Acknowledgment counters restart with the peer process; the database revision survived each restart.

The independent replay recomputed the expected record for every round from the editing schedule, checked both database digests, all 14 peer exits, 59 supervised commands and both executed binary hashes. The original private evidence verified all 233 file entries. The restored archive reproduced the public evidence, omitting only the two synthetic private key files. Docker cleanup passed. [Study month archive checksum](decisions/study-month-db6b4c9.sha256)

### Linux server and macOS client workload at db6b4c9

The 30-day accelerated workload completed in 48.69 seconds with a 16 MiB engine budget per peer. It covered 480 task edits, 60 conflicts and retries, 120 sync sessions and eight interrupted processes. Both peers retained 30 checkpoints and finished with counter 1,830, goal 120, session limit 20 and completed IDs 0–59. Each final daily image was 6,668,288 bytes. The largest phase-reported engine peak was 1,580,059 bytes.

| Platform | Transaction p50 / p95 / p99 (ms) | Reopen p50 / p95 / p99 (ms) |
|---|---:|---:|
| Docker Linux arm64 server | 0.581 / 0.983 / 1.103 | 4.554 / 7.934 / 7.986 |
| Native macOS arm64 client | 8.352 / 10.055 / 10.128 | 9.324 / 11.545 / 12.294 |

Each row uses 56 successful transaction samples and 30 verify-phase reopens. Percentiles use the workload controller's sorted zero-based index. The two backup operations took 23.675 and 27.252 ms; the two restores took 20.554 and 28.189 ms. Fresh archive replay checked 1,373 file hashes, all 452 command receipts and the daily output used to recompute the timing figures. The archive retains the native worker and the controller's recorded Linux executable digest. Deployment hardware, service targets and sustained wall-clock operation remain open. [Workload proof checksum](decisions/workload-month-db6b4c9.sha256)

### Paced writes against SQLite at db6b4c9

At 100 offered writes per second with a retained root every second commit, the macOS database worker queued 374 of 384 requests across three rounds. Linux queued three. Each round started with a fresh database, wrote batches of eight 256-byte values over 128 keys, and checked all 64 retained roots. Both engines reproduced digest `414107962869247620` after maintenance. SQLite used WAL with synchronous FULL. The macOS SQLite worker enabled fullfsync and checkpoint_fullfsync.

| Platform and engine | Queued / 384 | Commit p99 (ms) | Queue p99 (ms) | Response p99 (ms) | Largest sampled worker RSS (KiB) |
|---|---:|---:|---:|---:|---:|
| macOS arm64, weekend-db | 374 | 33.355 | 568.726 | 579.810 | 15,600 |
| macOS arm64, SQLite | 0 | 3.458 | 0 | 7.565 | 6,304 |
| Docker Linux arm64, weekend-db | 3 | 4.922 | 0 | 8.140 | 10,596 |
| Docker Linux arm64, SQLite | 5 | 4.779 | 0.662 | 10.662 | 6,748 |

Response includes waiting for the previous request and service of the scheduled transaction and retention work. Percentiles use nearest rank across pooled raw samples. RSS sampling was enabled and yields observed lower bounds. The local macOS result places this offered load outside the demonstrated low-queue range for this history profile. The desktop and its Linux VM do not establish service limits on intended hardware. Fresh archive replay verified the worker binaries, complete artifact inventories, process receipts and percentiles recalculated from each request's timestamps. [Paced comparison proof checksum](decisions/arrival-comparison-db6b4c9.sha256)

At 40 offered writes per second the macOS worker queued 72 of 384 requests, with p99 queue time falling to 2.085 ms. Docker Linux queued zero. The workload, retention interval and source were the same as at 100/s. The two sampled rates leave the precise saturation point open.

| Platform and engine | Queued / 384 | Commit p99 (ms) | Queue p99 (ms) | Response p99 (ms) | Largest sampled worker RSS (KiB) |
|---|---:|---:|---:|---:|---:|
| macOS arm64, weekend-db | 72 | 11.042 | 2.085 | 27.085 | 15,600 |
| macOS arm64, SQLite | 0 | 3.343 | 0 | 12.116 | 7,040 |
| Docker Linux arm64, weekend-db | 0 | 8.490 | 0 | 14.429 | 7,048 |
| Docker Linux arm64, SQLite | 0 | 3.950 | 0 | 13.565 | 6,896 |

Fresh archive replay verified both workers on each platform, all 12 round receipts and the retained-history digest. The verifier recomputed commit, queue and response percentiles from the raw samples using the 25 ms arrival period. [40/s comparison proof checksum](decisions/arrival-40-db6b4c9.sha256)

### Paged source and cache decisions at 7c4b4d2

After an operation unwinds while holding the source mutex, a later access returns RecoveryRequired before calling the backend. Dropping the source releases the disk lease and a fresh acquisition succeeds. An empty value cache reports Corrupt before graph initialization. After initialization it acquires one slot for one shape, and a second preparation preserves both live and peak allocation counts.

Four named controls change the poison error, change the missing-index error, and force each outcome of the empty-cache predicate. All four were caught in debug and release on native macOS and Docker Linux arm64. Fresh archive replay checked each clean exact-test baseline, mutant assertion, cleanup receipt and restored source result. Current-source reconciliation covers 11,995 decisions with 321 runtime, 182 driver and 7,467 tooling gaps. [Paged decision proof checksum](decisions/paged-state-7c4b4d2.sha256)

### Directory fence admission and lookup at 268da01

A truncated first key returns Corrupt before the directory acquires a fence. With one valid fence and a one-key limit, adding another returns Limit and preserves the original page. A lookup before the first key leaves a pending simulator read fault untouched. Looking up the first key encounters that fault, then returns the original revision and offset after the fault clears. Looking beyond the last row returns no match.

Five named controls cover key parsing, fence capacity, the two partition outcomes and page-read error propagation. Each control failed its exact assertion in debug and release on both native macOS and Docker Linux arm64. The first Linux launch raced the proof checkout and exited before building. The completed run checked the exact revision before cloning. Fresh archive replay verified the original receipts, mutant failures and baseline results. Four runtime decisions are reconciled, leaving 317 runtime, 182 driver and 7,467 tooling gaps. [Directory fence proof checksum](decisions/page-fences-268da01.sha256)

### Hosted Linux debug control receipts at ac4cffc

All 3,279 planned Linux debug controls completed across 26 shards. Independent archive replay checked the ordered selection for every shard, 1,138 source hashes, 13,056 process receipts and 2,520 exact-filter witnesses. This evidence covers the hosted PR head ac4cffc. [Archived Linux debug campaign checksum](decisions/hosted-r1-linux-debug-ac4cffc.sha256)

### Exploratory Floyd measurement on macOS arm64

Floyd 0.4.0 measured 25 conditions in 23 decisions across 1,310 discovered Cargo tests with all features. The run found independence evidence for 22 conditions and listed 1,611 unsupported-shape function entries. The two storage findings are test-helper predicates selecting VALUE spans; the tooling finding is the Odin binding check-only dispatch. Transaction conflict validation and the project's standalone coverage calibration fixture were outside the tool's supported shapes. These findings leave whole-workspace MC/DC coverage unknown.

The summary records af2c93e, whose only changes since 7c4b4d2 were documentation and a proof checksum. The archive includes the per-member reports, calibration runs and combined summary. [Exploratory measurement checksum](decisions/floyd-workspace-af2c93e.sha256)

### Directory row parsing at e465246 and Odin check-only dispatch at f4bf020

Point lookup and ordered traversal each propagate Corrupt for a partial key length, revision or value offset in the second row. The complete first row remains readable. The traversal callback receives only complete rows. A full two-row page returns both original keys, revisions and offsets. The fixture calls the directory parser directly with a matching page checksum so all six controls exercise row parsing. All six mutants failed their exact assertion in debug and release on macOS and Docker Linux arm64. Archive replay verified the four clean-source campaigns. Current reconciliation leaves 311 runtime, 182 driver and 7,467 tooling gaps. [Directory row proof checksum](decisions/page-rows-e465246.sha256)

The Odin binding test now calls the public xtask dispatch for both generation and check-only operation. It verifies successful checking of CRLF text and byte-for-byte preservation of drifted bindings when checking fails. The native macOS test passed in debug and release. A fresh targeted Floyd 0.4.0 run observed independence for the single check_only condition at f4bf020. The two earlier storage test-helper findings remain outstanding. [Odin dispatch measurement checksum](decisions/odin-dispatch-f4bf020.sha256)

### Storage fixture selection and Floyd replay at c5fe26c

Both storage fixtures now require exactly one matching VALUE span. The retained snapshot uses a 4,096-byte key and an 8,192-byte payload, so the fixture distinguishes a multi-region DATA object from a multi-region VALUE even when both satisfy the size predicate. The scalar fixture examines every appended span and excludes non-VALUE objects in the new extent. All 65 codec tests passed in both debug and release on macOS and Docker Linux arm64. Seven existing mutation controls failed their intended assertions in each of the four runs.

The five Floyd 0.4.0 reports cover 1,312 discovered tests on macOS arm64. Floyd reported independence evidence for all 25 measurable conditions in 23 decisions, including the two span selectors and the Odin dispatch. Archive replay checked each reported pair against its truth table and observations. For a short-circuited operand, every completion consistent with the observation had to yield the observed result. Floyd listed 1,612 unsupported-shape entries. The runtime ledger still has 311 gaps, and workspace-wide MC/DC remains unknown. [Restored campaign checksum](decisions/span-selectors-c5fe26c.sha256)

### Encoder value access, record traversal and BLOB promotion at 5aa8190

Starting from the merged #112 inventory, source review reconciled 26 error-propagation sites guarded by an immutable value's kind or list bounds, and four record traversals whose pre-reserved callbacks always succeed. All 11,995 decision identities matched the baseline. Exactly 30 runtime records moved from open to reviewed invariants, leaving 281 runtime, 182 driver and 7,467 tooling gaps. The ledger counts these as source reasoning, separately from measured independence. [Pinned invariants and source spans](decisions/encoder-value-invariants.md)

Formats 2, 3 and 4 produced identical logical bytes for a shared history containing every value kind. Reimport recovered a retained map, the exact NaN bits, a current 33-element list and an 8 KiB byte record. In the physical image, a 4,032-byte value stayed inline in format 4, a 4,033-byte value became a BLOB in format 4, and that same value stayed inline in format 3. Four named mutants verified the format, kind and size gates, including disabled promotion. The compound promotion decision remains open for formal MC/DC reconciliation.

On native macOS arm64, 364 baseline tests passed in each of debug and release. Docker Linux arm64 passed 374 in each profile. Each lane had one ignored test. Fresh archive replay verified all four exact-test mutant failures per lane, their clean baselines, process cleanup and source revision. [Campaign checksum](decisions/encoder-dispatch-5aa8190.sha256)

### Directory search order and allocation retry at 1d9b653

With the fence slot already reserved, the selected allocator refused the only request made while copying the first key. Directory construction returned OutOfMemory, published zero fences and retained the same allocation total. Retrying installed the fence. Separate lookup controls distinguish returning the matching row, stopping at the first greater key and advancing past a smaller key. The fixture includes a partial trailing row so an unnecessary read changes the observed result.

The six paging tests passed and all four named mutations failed their intended assertion in debug and release on native macOS and Docker Linux arm64. Restored receipts bind each profile to the clean source revision. The ledger now has 279 runtime gaps, including source identity exhaustion in this module. [Directory search proof checksum](decisions/directory-search-1d9b653.sha256)

### Windows coordinator controls on hosted head 1b5bb9b

Independent replay of both native Windows artifacts checked 32 baseline and mutant pairs per profile, 137 process receipts per profile, the planned selection, 1,165 copied-source hashes, the individual patched source files and the SHA-256 of every retained PE executable. All 64 mutant executions across debug and release failed their expected coordinator assertion, and the baseline executions passed. [Hosted Windows proof checksum](decisions/windows-r1-1b5bb9b.sha256)

### Packed BLOB promotion decision at cc1af27

Four fresh databases each contain one record. The physical BLOB count and reopened value isolate the format, kind and strict threshold decisions. The scalar case uses a masking pair because a scalar has no byte length. Four named mutations failed at their intended witnesses in both debug and release on macOS and Docker Linux arm64. Fresh archive replay checked each baseline, mutant and process receipt. Three overlapping source records were reconciled, bringing the runtime gap count to 276. [Decision pairs](decisions/packed-promotion-pairs.md) · [Campaign checksum](decisions/promotion-pairs-cc1af27.sha256)

### Hosted Linux R1 campaign at 1b5bb9b

All 3,308 planned cases completed in each profile across 52 Linux debug and release shards. Fresh archive replay checked the selected order, 1,165 copied-source hashes, 26,344 command receipts and 5,098 exact-test witnesses. The hosted source predates the directory search and isolated promotion follow-ups. [Hosted campaign checksum](decisions/hosted-r1-linux-1b5bb9b.sha256)

### Storage lengths at 3c8863d

The packed BLOB regression checks three extreme declared lengths without allocating their payloads. All three returned Limit before consuming input or making backend calls. The original file remained byte-identical, and both current and retained payloads reopened. All 21 logical and packed BLOB tests passed in debug and release on native macOS and Docker Linux arm64. Both existing read-weight mutants returned Bounds in place of Limit and were caught in each profile. Nine conversions are scoped to the qualified 64-bit ABIs and one header-addition failure is excluded by the validated payload bound. This leaves 266 open runtime records. [Width review](decisions/storage-length-width.md) · [Restored proof checksum](decisions/storage-width-3c8863d.sha256)

### Hosted sanitizers at integration commit 270e52b

The checkout combined main ad322cb and PR head 1b5bb9b and had the same Git tree as that head. The macOS thread-sanitized workspace passed 1,304 tests and the Linux address-sanitized workspace passed 1,351, each with 19 ignored. Independent replay checked the three GitHub ZIP digests, 394 source-file hashes, 41 process receipts, expected failing calibration and model processes, and the C/Rust memory, thread and file consumer exits. These are instrumented builds. [Restored sanitizer and model evidence checksum](decisions/sanitizers-270e52b.sha256)

### Hosted maintenance failures at integration commit 270e52b

Six restored GitHub artifacts passed digest and result replay. APFS space exhaustion and both NTFS space and owner-quota exhaustion interrupted backup, restore and compaction. The APFS writes returned errno 28 and the NTFS writes returned error 112. Across those runs and the separate APFS namespace and cleanup cases, fresh observers found 64 retained roots and the seed digests at revision 212. The source advanced to 213 after retry while the backup remained at 212. On Linux ext4, EDQUOT (122) left revision 3 and retained revision 2 readable with their original rows. Retry published revision 4, and another open reproduced its new current rows and the original retained rows. This evidence covers the hosted integration tree at PR head 1b5bb9b. [Restored maintenance evidence checksum](decisions/hosted-maintenance-270e52b.sha256)

### Transaction catalog lookup during concurrent catalog changes

Three handling paths depend on collection presence already checked in the same pinned transaction base or under the commit gate. A regression exercises point reads, scans and staged writes across a collection drop and replacement. All 13 transaction tests passed in debug and release on macOS arm64 and Docker Linux arm64. Reconciliation changed exactly three runtime gaps to reviewed invariants, leaving 263 runtime gaps. [Source spans and invariant arguments](decisions/draft-catalog-lookups.md)

### Transaction overlay application and terminal state

The at-capacity replacement test now checks all three keys after publication, including the deleted key and the untouched neighbor. The transaction, engine decision and durability suites passed all 61 tests in each profile on macOS arm64 and Docker Linux arm64. Replay of eight hosted Linux debug and release mutation receipts confirmed the exact incorrect state each control produced for success, conflict, I/O refusal and preparation failure. Seven runtime records changed disposition, leaving 256 open. Two records have arithmetic invariant arguments, four cover loop or error propagation outcomes, and one covers the three commit-result arms. [Decision ledger](decisions/draft-application-outcomes.md) · [Restored receipts checksum](decisions/draft-application-outcomes.sha256)

### Packed directory installation at 3cebd47

On the first point read after commit, the packed writer used the newly persisted directory and the eager writer served the value from memory. Both formats preserved the prior snapshot and reopened the new revision. Skipping the packed installation caused the read to bypass storage. Reinstalling the previous eager head lost the newly created collection. Native macOS and Docker Linux arm64 each passed 12 packed-directory tests in debug and release and detected both mutations in each profile. The two native capacity benchmarks remained ignored. The two reconciled publication records bring open runtime gaps to 254. [Decision pair](decisions/published-directory.md) · [Restored evidence checksum](decisions/directory-publication-3cebd47.sha256)

### Nested tree capacity and allocator ownership

The public list test accepted 1,000,000 entries, rejected entry 1,000,001 with Limit and read every accepted index under a 64 MiB live-byte budget. It also checked all 65,536 slots after removing the last item of a pinned 65,537-entry version. Run it with `cargo test --locked --all-features --test values list_reaches_the_maximum_entry_limit_with_all_radix_paths_readable -- --exact --ignored`. That test and 21 tree and allocator fixtures passed on macOS arm64 and Docker Linux arm64 in debug and release. Replay of the hosted Linux receipts confirmed the default-dispatch, clone-count and final-free controls in both profiles. Five reviewed tree invariants and five allocator ownership records now resolve against the current source, leaving 244 open runtime decisions. [Tree invariants](decisions/radix-shape-invariants.md) · [Allocator ownership](decisions/provider-ownership-current.md) · [Restored proof checksum](decisions/tree-cap-and-provider.sha256)

### Logical export from paged v2 rows at d1b4a9e

The golden payload exported exactly before and after an independent fault at every source read and an output limit at every byte position. Four source controls distinguished Io during value loading and traversal from Limit during row-key and revision output. Native macOS and Docker Linux arm64 each passed 19 logical tests and caught all four mutations in debug and release. The expanded release test also round-tripped 73,561,800 bytes and 17,640 nodes on both hosts, preserved 140 current rows and the empty retained collection, and refused the 64 MiB destination capacity before creating its file. Four propagation records and three reviewed invariants bring open runtime gaps to 237. [Decision ledger](decisions/logical-paged-export.md) · [Restored proof checksum](decisions/paged-logical-export-d1b4a9e.sha256)

### Staged and eager logical row import at 776b60a

A mixed scalar and byte-value collection re-encoded to its original DATA bytes in both representations. Refusing each selected allocator request released scratch back to the measured engine and provider baselines. A fresh retry reproduced the original rows. Four mutation controls tested staging-writer selection, byte-tag handling, directory installation during decode, and propagation of the staged value allocation error. All four were caught in both profiles on macOS and Docker Linux arm64. Each run passed 20 logical unit tests and 11 stream integration tests, including interruption before publication. The greater-than-1-GiB native capacity test was skipped in this campaign. Six records changed disposition, leaving 231 open runtime decisions. [Source decisions](decisions/logical-import-rows.md) · [Restored evidence checksum](decisions/staged-logical-import-776b60a.sha256)

### Greater-than-1-GiB logical round trip at 687ee34

Both release runs exported and restored 1,073,766,896 bytes and eight logical nodes under the 64 MiB engine budget. Reopening and full check recovered current revision 5 and bookmark 1 at revision 3. The test compared every byte of both 536,883,257-byte BLOBs, checked the nested metadata and compared the re-export with the saved stream through EOF. Times below are single warm-host observations. Memory is the engine counter for the measured operation.

| Host | Export | Import | Export peak | Import peak |
|---|---:|---:|---:|---:|
| macOS arm64 | 2.735 s | 6.027 s | 88,006 B | 88,006 B |
| Docker Linux arm64 | 2.172 s | 2.531 s | 87,998 B | 87,998 B |

The packed-copy regression also passed in debug and release on both hosts, checking replaced, deleted and unchanged rows and the retained revision. Three reviewed packed-encoder invariants leave 228 open runtime decisions. [Source ledger](decisions/packed-collection-enumeration.md) · [Restored source and receipts checksum](decisions/large-logical-687ee34.sha256)

### Packed leaf rewrites at 604ed08 and hosted Windows path decoding

The four-leaf test applied inserts before, between and after existing keys, replaced a value and deleted the first key in a leaf. It checked exactly three appended leaves and all ordered current and retained rows after reopen. All 13 regular packed-directory tests passed and six mutations were caught in each debug and release run on macOS and Docker Linux arm64. The two capacity cases ran separately in release. At one million keys the follower reopened its durable acknowledgment and verified both revisions, including after backup and restore. At ten million keys the reader checked the full graph and every row in both revisions. Measurements are individual runs.

| Keys | Host | Read-only reopen | Full check | Point lookup p50 / p99 | Reader peak | One-key append |
|---:|---|---:|---:|---:|---:|---:|
| 1,000,000 | macOS | 124.8 ms | 127.1 ms | 4.42 / 6.13 µs | 4,416,216 B | 16,384 B |
| 1,000,000 | Docker Linux | 111.6 ms | 113.7 ms | 4.54 / 7.83 µs | 4,416,208 B | 16,384 B |
| 10,000,000 | macOS | 1.249 s | 1.260 s | 4.75 / 7.88 µs | 49,456,408 B | 20,480 B |
| 10,000,000 | Docker Linux | 1.133 s | 1.159 s | 5.13 / 9.25 µs | 49,456,400 B | 20,480 B |

Eight packed-writer records changed disposition. Separately, the hosted Windows job at integration commit 270e52b passed the FFI path test in debug and release, including invalid UTF-8. Its FFI source blob matches this branch. This closes the last runtime gap in src/ffi.rs and leaves 219 open runtime decisions across the workspace. [Leaf merge ledger](decisions/packed-leaf-merge.md) · [Restored capacity and mutation proof](decisions/packed-leaf-merge-604ed08.sha256) · [Windows path evidence](decisions/windows-ffi-path.md) · [Restored Windows log checksum](decisions/windows-ffi-path-270e52b.sha256)

### Native Windows path evidence at integration commit 270e52b

The hosted debug and release executables each passed five path, file and logical import tests. Replay verified the integration commit, its tree, five exact source and test blobs and the native job log. The tests exercised relative, DOS, verbatim, UNC and device prefixes, early invalid-path returns and publication to absent and existing destinations. Six adapter records and five stream-publication records changed disposition, including four reviewed invariants. This leaves 208 open runtime decisions.

A new Windows-only regression checks that an overlong destination, embedded NUL, drive-only name or alternate data stream stops import after the 32-byte header and identity, then verifies a valid retry by re-exporting the fixture. It passed MSVC-target compilation in debug and release. Its native run is pending on the next pushed head. [Windows decisions](decisions/windows-native-import-paths.md) · [Restored hosted and cross-target evidence](decisions/native-windows-paths-270e52b.sha256)

### Unix migration setup and corrupt source

The migration regression passed in debug and release on macOS arm64 and Docker Linux arm64. Invalid depth and a zero observer budget stop migration before any storage callback. A bad header checksum returns Corrupt before scratch creation. The test compares the complete source after each refusal and verifies identity, current value and retained value after a successful retry. The inventory reconciles four more propagation outcomes, leaving 204 open runtime decisions. [Decision ledger](decisions/unix-migration-refusals.md)

### Unix pathname binding and retry at 1a2515e

The public adapter test checks a held inode through rename, replacement, restoration by hard link and explicit unlock. Removing the claim check or the pathname recheck failed the test in debug and release on macOS and Docker Linux arm64. The native unit suite passed 20 tests per macOS profile and 21 per Linux profile. The audit changed 13 runtime records, leaving 191 open. Device and type independence for the composite identity predicates remains open. [Binding decisions](decisions/unix-binding-rechecks.md) · [Restored source and receipts checksum](decisions/unix-binding-1a2515e.sha256)

### Packed descriptor recovery at 1c03992

Writable and read-only recovery rejected validly framed leaves containing 24-byte or 26-byte BLOB descriptors. The trace reached the leaf, never requested the BLOB at its offset, and the durable image stayed byte-identical. The existing mixed-value fixture checked all 8,000 BLOB bytes and the inline scalar in the current and two retained roots across paged and owned recovery. Three controls were detected in each debug and release profile on macOS and Docker Linux arm64. Fresh extraction reproduced all twelve results. Six records changed disposition, leaving 185 open runtime decisions. [Recovery ledger](decisions/packed-descriptor-recovery.md) · [Restored proof checksum](decisions/packed-descriptors-1c03992.sha256)

### Paging source identity exhaustion at baca8ad

The production path supplies one process-wide atomic counter. The unit test gives the same acquisition code an isolated counter at its last issuable ID. Two subsequent attempts returned Exhausted, left the counter saturated, freed the candidate backend lease and restored the live-byte baseline. The last successful owner remained readable and held its own lease until drop. Both new mutation controls (wrong error and wraparound) and all three existing acquisition controls were caught in debug and release on macOS and Docker Linux arm64. All 47 paging-source module decisions now have named controls in the inventory. The workspace has 184 remaining runtime gaps. [Restored control receipts and source](decisions/paging-source-baca8ad.sha256)

Both previously failing Ubuntu jobs on PR #114 passed at integration commit 9d9782b, whose Git tree matches head 8fc16b9. The native log records the migration refusal test and packed-leaf rewrite test in both profiles. The minimum-Rust log records strict workspace Clippy. [Native Ubuntu job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091586107) · [Linux minimum Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091586006)

### Packed writer boundaries at 01e6458

Two rows totaling 4,032 bytes occupied one leaf. One extra byte produced two leaves, while a single oversized row occupied one leaf. At 128 and 129 full leaves the writer produced branch child counts of [128] and [128, 1]. The test checked physical payload lengths, the live first-key lookup, every value after reopen and the retained empty snapshot. All five controls were detected in debug and release on macOS and Docker Linux arm64. The inventory now has 178 open runtime decisions. [Writer decision table](decisions/packed-writer-boundaries.md) · [Restored campaign checksum](decisions/packed-writer-01e6458.sha256)

### Cross-format logical exports and snapshot CLI admission at fcb5819

Both export modes reproduced identical canonical bytes after v2, v3 and v4 restore. The extended streaming run exported both 512 KiB payloads under a 256 KiB engine budget. It checked current revision 5, retained revision 3, and the nested inline value. Four controls were caught in each debug and release run on macOS and Docker Linux arm64. Routing packed rows through generic value loading instead returned Limit in the constrained export. The macOS snapshot CLI passed 82 unit tests and the enrollment/ship/restart/poll integration test in each profile. The hosted Ubuntu job at 8fc16b9 passed both profiles with matching CLI and relevant engine source blobs. Nine decisions changed disposition, leaving 169 open runtime decisions. [Decision ledger](decisions/logical-format-and-replication-admission.md) · [Restored source and receipts](decisions/logical-formats-fcb5819.sha256)

The hosted Linux bounded ASan campaign at integration commit 9d9782b completed 20,825 executions across all 22 targets. Nineteen reached 1,000. Snapshot installation completed 937, schema/index migration 466, and adversarial tree keys 422. Archive replay checked the GitHub artifact digest, evidence hash, and actual completion counts and log digests for all targets. This is the PR smoke campaign. [Hosted run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861299)

### Windows package recovery and cross-platform follower reopen at 9d9782b

The Windows MSVC 1.100.0 workspace passed the early import-path test in debug and release on NTFS. The delivered runtime files and regression match the tested head's Git blobs. Three Windows import decisions changed disposition, leaving 166 open runtime decisions. [Native path outcomes](decisions/windows-logical-path-refusals.md) · [Windows minimum-Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091586436)

On the same integration tree the packaged coordinator recovered both pending prefixes with each forwarding outcome, including a second lost reply. Both profiles returned the expected revision, value and sequence and preserved two retained roots. The original package and the re-downloaded package passed all 16 schedule/profile executions across the two runs. Archive replay checked the 1,278 manifest payloads, rebuilt executable hashes, and all 20 command receipts. [Windows package job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091585515)

After 81 installations the Windows follower reported durable revision 84 with a 1,044,480-byte manifest. The reseeded follower reported revision 85 with a 73,728-byte manifest. Release binaries built from d43fcb8 on macOS and Docker Linux arm64 reopened the archived Windows directories, matched each selected image's SHA-256 to its receipt, checked both roots, and exported the same complete logical bytes. The selected current values were 82 and 83. Bookmark 1 retained value 1 at revision 2 in both images. Every original Windows input file compared byte-for-byte after replay. Intended-deployment operator acceptance remains open. [Restored evidence checksum](decisions/windows-recovery-9d9782b.sha256)

The Windows C and C++ trace at 9d9782b passed all 20 cases, including the 134-cell trace in each language. Downloading the artifact reproduced GitHub's ZIP digest and all 170 payload hashes. The ten successful consumer runs matched the oracle output byte for byte and reported the relocated package DLL's SHA-256 before and after execution. The ten refusal cases exited with status 3 and left no database. [Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091586123) · [Downloaded trace checksum](decisions/windows-trace-9d9782b.sha256)

### Final streamed revision and directory read failures at fc4c8e7

A 4,033-byte replacement reached revision 2^64 − 1. After reopen, the next write returned Exhausted before reading input or writing storage. Both the final value and the bookmark at revision 2 survived a second reopen. In legacy and packed directories, refusing the first read during revision lookup, value lookup or deletion preserved the snapshot and allowed a retry. All eight page tests passed and all eight selected mutation controls were detected in debug and release on macOS and Docker Linux arm64. Fresh extraction reproduced all 32 control verdicts. The reviewed inventory moved 20 runtime decisions out of the open set, leaving 146. [Decision table](decisions/engine-page-read-and-revision.md) · [Source and control receipts](decisions/engine-pages-fc4c8e7.sha256)

### Paged draft membership at 2e8b0cb

Seven edits in each of the legacy and packed formats distinguish when the draft must consult disk. Replacing an existing overlay needed no I/O. Deleting the same overlay required a read to determine whether an older disk value also needed hiding. Both operations skipped the read for an already hidden key. An absent key inside the leaf's range exercised a successful lookup returning no record. Refused reads left the draft count unchanged, and retry produced the expected value, record revision and cardinality. The snapshot and durable image survived every case.

The three source decision tables now bind the visibility, deletion, overlay and on-disk membership pairs to the test. All nine page tests passed in debug and release on macOS and Docker Linux arm64. Archive replay confirmed all four named mutations were caught in each lane. The reviewed inventory has 143 remaining runtime decisions. [Source and control receipts](decisions/edit-membership-2e8b0cb.sha256)

### Paged edit and materialization allocation failures at f364030

For each of the legacy and packed directories, the allocator refused every successive allocation during deletion of a disk record, reinsertion into a draft with four hidden records, and materialization of four owned rows. Every refusal returned OutOfMemory. Dropping the unpublished clone or partial result restored both the engine live-byte count and the allocator's live bytes. Successful retries returned the expected cardinality, revision or ordered values. The original snapshot and durable bytes were unchanged. A separate internal fixture injected a cardinality of usize::MAX to verify that row-size multiplication overflow returns Limit before copying a key.

All ten engine page tests passed in debug and release on macOS and Docker Linux arm64. All seven mutation controls were caught in each lane, including omission of each memory, packed or legacy visitor callback. Archive replay verified the 28 control verdicts. Of the 97 inventory records in src/engine/pages.rs, 81 have named source controls and 16 retain reviewed historical dispositions. The workspace has 138 open runtime records. [Source and control receipts](decisions/edit-alloc-f364030.sha256)

### Native Windows maintenance images reopened on macOS and Linux at 9d9782b

Backup, restore and compaction each encountered Windows error 112 after 8 MiB on a full NTFS volume and under an NTFS owner quota. The six retries preserved the partial output, rejected it as a database and produced an image matching the backup at a fresh destination. Both downloaded ZIP digests and all 172 report payload hashes matched. [Full-volume artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16540394157) · [Owner-quota artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16538433206)

Release binaries on macOS and Docker Linux arm64 reopened the seed source, seed backup, final backup and advanced source from each Windows archive. All 16 fresh processes checked current data and the contents and revisions of all 64 bookmarks. The advanced source reopened revision 213, and the other three images reopened revision 212. Each reproduced the Windows observer's four content digests and left its image byte-identical. The Unix binaries were built from PR head 8fc16b9, whose Git tree matches the hosted integration commit. This replay exercises cross-platform recovery. The ENOSPC and quota events themselves occurred on the hosted Windows runner. [Restored proof checksum](decisions/windows-maintenance-9d9782b.sha256)

### Local proof custody at 5792a8f

The local archive directory contained 69 payloads totaling 2,787,181,555 bytes before the graph-reader campaign was archived. Reading every file reproduced the previously tracked filename and digest for 67 payloads. The two consolidated Docker arm64 archives matched their existing local checksum sidecars and passed gzip integrity checks. The combined index now pins all 69 in Git. To check a restored directory, run `shasum -c /path/to/local-proof-inventory-5792a8f.sha256` from that directory. The NAS was unmounted during this audit. An independent off-machine restore remains open. [Local proof inventory](decisions/local-proof-inventory-5792a8f.sha256)

### Catalog payload boundary and deferred BLOB recovery at 5792a8f

A populated 1,040-byte catalog leaf reopened successfully, including its final row. All 63 bookmarks yielded the original revision and the complete 1,500-byte value. Increasing the leaf's declared size to 1,041 bytes and resealing its checksum made recovery report Corrupt after reading only the 64-byte header. The image remained byte-identical.

A witnessed read-only open performed no read overlapping the 8,000-byte BLOB body. A full check and a writable reopen each accepted the clean image, rejected a changed payload with a stale checksum, and rejected nonzero padding even after the BLOB and its leaf descriptor were resealed. The initial test missed a mutation that replaced streaming verification with whole-object materialization. Recording the first read overlapping the body distinguished the two paths, including a read starting in the header.

In each debug and release run on macOS and Docker Linux arm64, all 35 durability tests and nine enabled storage-capacity tests passed. Five separately scheduled capacity cases were ignored in each lane. All 11 mutations were detected in each lane, and fresh archive extraction reproduced the 44 verdicts and the original missed mutation. Nine source decisions changed disposition, leaving 129 open runtime records. [Restored evidence](decisions/graph-reads-5792a8f.sha256)

### Operator recovery on the PR head and cross-platform handoff replay

The admin and coordinator binaries built from 8fc16b9 completed all 85 incident-recovery commands in debug and release on macOS and Docker Linux arm64. A fresh consumer recovered current revision 4 with value 21 and retained revision 2 with value 11. The restored logical export matched the fixture byte for byte. The restored coordinator and its two journals agreed at revision 5 with value 77. After continuation, their receipts reported commits 6 and 7 and the final value was 111. The stale journal set and old credential were rejected.

The hosted Linux and Windows x64 controllers used integration source 9d9782b and admin/coordinator binaries from 2bc8e79. Downloaded images from both hosted profiles were reopened in fresh macOS and Linux arm64 processes built from 8fc16b9, which has the integration commit's Git tree. Of the 32 observer runs, 24 checked the physical database, checkpoint or continued state. Eight deliberately mixed a stale journal with the checkpoint and detected journal revision 2 where revision 4 was required. All input copies matched the archive after observation.

Fresh extraction verified 680 supervised command outcomes across the four local and four hosted drills, including stopped services and expected refusals. The local Linux runs used a container as root. Native Windows execution of the PR-head CLIs, recovery under the intended deployment account, and external fencing remain open. [Restored campaign checksum](decisions/operator-recovery-8fc16b9.sha256)

### Legacy DATA directory recovery at eef892c

The fixture persisted four rows and a separate empty collection. A 4,097-byte first row occupied its own directory page. Two adjacent rows totaling exactly 4,096 bytes shared a page, followed by a 25-byte final page. Point reads from both the current and retained snapshot verified the page offsets, read sizes and returned values. Eager recovery returned the same values without reading those pages during lookup. Refusing each successive allocation during paged reopen returned OutOfMemory, restored the allocator's live-byte baseline, and preserved the durable image. The successful retry reopened the expected retained revision.

All 36 durability tests and nine enabled storage-capacity tests passed in debug and release on macOS and Docker Linux arm64. Five separately scheduled capacity tests were skipped in each lane. The existing migration fixture checked packed directory dispatch and retained values across format changes. Archive replay verified all 36 mutation verdicts across nine controls. Eleven runtime decisions changed disposition, leaving 118 open. [Restored campaign checksum](decisions/data-fences-eef892c.sha256)

### Delivered Linux x64 trace and shared-library identity at 9d9782b

The combined-feature Linux and Windows private-package ZIPs matched GitHub's digests. Both manifests matched all 1,194 source inputs and their 45 Linux and 52 Windows payload hashes. The shipped Windows DLL matched the DLL loaded by both consumers in the native Windows 20-case trace byte for byte.

The shipped Linux x64 C and C++ smoke executables ran again from a relocated package in an isolated, network-disabled Ubuntu 24.04 amd64 container under emulation on arm64. Both loaded the packaged shared object, completed allocator refusal and retry checks, and left their working directory empty. Two trace drivers built with Zig 0.17.1 against the shipped header then loaded that same library. Each reproduced all five archived oracle outputs byte for byte, including the full 134-cell trace. Each rejected an invalid validation mode, an unknown trace version and an incorrect source ID before creating a database. Removing the shared object from the relocated package caused both loaders to fail before database creation. This replay covers the combined feature mask. [Restored packages, oracle inputs and receipts](decisions/delivered-x64-9d9782b.sha256)

### Logical import verification before publication at 6ed0ccb

While importing a valid stream on Unix, the fixture changed one staged BLOB byte before reading the checksum trailer. It did this separately for the current value and the value reachable only through bookmark 1. The importer consumed the valid trailer, returned Corrupt, removed staging and left the destination absent both times. Retry recovered current revision 5 and retained revision 3 with the expected payloads. Re-export reproduced the original wire bytes.

For v2, packed and extended restores of the golden fixture, an exhausted live-byte budget returned Limit and left the destination directory empty. Extended import also exercised adjacent budgets on opposite sides of consuming the trailer. Five controls distinguished the errors from acquiring the staged source, encoding the final descriptor, verifying the staged image and installing the older formats. Bypassing staged verification failed the damaged-BLOB test. All 14 enabled logical-stream tests passed in debug and release on macOS and Docker Linux arm64. The separately scheduled greater-than-1-GiB round trip was skipped. Archive replay verified all 20 mutation verdicts. Four runtime decisions changed disposition, leaving 114 open. [Source and receipts](decisions/import-publish-6ed0ccb.sha256)

### Direct compaction offset bound

The transfer helper checks the final offset before reporting success, which proves the subsequent caller-side offset check cannot fail. All five transfer tests and 13 compaction-filtered library tests passed on macOS arm64 in debug. Inventory regeneration reconciled 11,995 decisions with zero processing failures and 113 open runtime decisions. [Offset proof](decisions/compact-direct-offset.md)

The buffered flush has the same proven offset bound. Three packed relocation pattern tests share the condition already exercised by the enclosing BLOB, leaf and branch cache decisions. Reconciliation of these four sites leaves 109 open runtime decisions.

On macOS arm64 and Docker Linux arm64, debug and release each passed three fixtures at d418f5e. The partial-batch fixture tore both the mid-copy and final drains and verified the original current and retained roots and byte-exact fresh retries. The two sharing fixtures checked one copied BLOB extent and one additional leaf and branch across retained catalogs. Reproduce with Rust 1.100.0 and `cargo test --locked -p weekend-db --all-features`, selecting the following integration targets and exact test names. Repeat with `--release`.

| Target | Exact test |
| --- | --- |
| packed_blobs | partial_compact_batch_never_publishes_and_a_fresh_retry_is_exact |
| packed_blobs | copied_shared_blob_keeps_birth_of_older_retained_row |
| storage_capacity | shared_pages_are_relocated_once_across_catalogs |

### Mixed inline and BLOB rows during compaction at 1e83f32

A format-4 fixture interleaves three short inline values with two BLOB descriptors. It retains revision 2, replaces the second BLOB, and backs up revision 4. After reopening and performing a full check, it compares all five values in each snapshot, including the 9,000-byte retained BLOB and its 10,000-byte replacement.

Four controls exercise stopping after the first row, parsing past the final row, skipping later BLOBs and bypassing relocation. Each caused backup to return Corrupt. All 16 packed BLOB tests and all four controls passed their expected outcomes in debug and release on macOS and Docker Linux arm64. Archive replay verified all 16 mutation verdicts. The loop and the inline/BLOB choice account for three inventory entries because the latter includes its pattern test. The inventory has 106 open runtime decisions. [Source and receipts](decisions/mixed-relocation-1e83f32.sha256)

### Logical restore at the external BLOB boundary at 0f4217b

For both current revision 5 and retained revision 3, the restored format-4 image used inline values at 4,031 and 4,032 bytes. At 4,033 bytes it contained exactly two BLOB objects of the expected length. Each full check and snapshot read succeeded, and all three re-exports reproduced the input bytes. For the 4,032-byte fixture, each sampled live-byte budget below the measured peak returned Limit and cleaned up staging. Retrying with the peak budget restored both snapshots.

Two controls changed the inline threshold and the error returned when constructing a small byte value. Both were caught in debug and release on macOS and Docker Linux arm64. All 16 enabled logical-stream tests passed in each run. The separately scheduled greater-than-1-GiB test was skipped. The inventory reconciled three entries and now has 103 open runtime decisions. The budget sweep did not distinguish errors while finishing the leaf, branch or tree; those three propagation sites remain open. [Source and receipts](decisions/stage-budget-0f4217b.sha256)

### Staged collection finalization at 6e587d0

The simulator refused every write in the final leaf and branch, starting from a fresh destination for each refusal. Each attempt returned Io immediately, left the staging offset at APPEND_START, released its scratch allocations and produced no durable bytes. Each same-stage retry reproduced the healthy write sequence and complete two-region append. Looking up the retried row returned revision 5 and its full 32-byte payload.

The existing eager/staged allocation sweep also detected a changed error from allocating the final tree owner. All 21 logical decision tests passed in debug and release on macOS and Docker Linux arm64. Fresh archive extraction verified all 12 mutation outcomes for the three sites left open by the budget sweep. The inventory now has 100 open runtime decisions. [Source and receipts](decisions/stage-finish-6e587d0.sha256)

### Recovery region bounds and packed row sizes at 0ab2924

Six defensive error returns and one coupled condition have source-level bounds. These cover the legacy region table before and after object validation, the legacy object-count threshold, consumption of the paged retained-catalog marker, and size arithmetic for encoded objects, packed rows and byte-value weights. The proofs depend on the admitted file length, the parent bound on every child and the encoder's actual input limits. [Decision proofs](decisions/recovery-extent-bounds.md)

All 66 codec unit tests passed in debug and release on macOS and Docker Linux arm64. They include overlap rejection in both traversal orders, final-region append, signed truncated catalog payloads and cursor position after a short read. Inventory regeneration leaves 93 runtime entries open. [Qualified source and four test logs](decisions/extent-bounds-0ab2924.sha256)

### Witnessed read-only open at the legacy byte-value boundary at 1fa8833

Damaging a 4,016-byte payload made open return Corrupt. A 4,017-byte payload occupied two regions and opened successfully after the same damage; point lookup and full check both reported Corrupt. A map spanning two regions was checked during open. Refusing either the byte or map prefix read returned Io at that exact event. A clean retry passed the full check and returned the original bytes.

All nine paging integration tests passed in debug and release on macOS and Docker Linux arm64. Archive replay checked all 12 outcomes from the three mutation controls. Five inventory entries were reconciled, including the bounds for previously registered VALUE and shape cache entries. There are 88 open runtime decisions. [Source and receipts](decisions/witness-prefix-1fa8833.sha256)

### Legacy value decoding at 8b4805d

The existing logical model distinguished each of the five scalar kinds after reopen, including signed and unsigned extrema and a NaN with a specific bit pattern. The same fixture checked binary bytes inside a shared list and map. A separate fixture supplied a checksummed unknown tag with no trailing bytes and required rejection of the newest root. Each of the two decoder matches now has a named mutation for every arm.

All 36 durability integration tests passed in debug and release on macOS and Docker Linux arm64. All ten existing dispatch mutations were caught on each run, and fresh archive extraction verified the 40 verdicts. There are 86 open runtime decisions. [Source and receipts](decisions/scalar-dispatch-8b4805d.sha256)

### Encoder cache ownership at 8c016df

A refused cache fork preserved the published allocation and its live charge. A successful retry gave the draft an independent copy, which it could edit again with new allocations refused. Finishing a borrowed cache reused its existing shared header. Finishing an owned cache preserved the index and propagated failure to allocate its new header.

All three cache-filtered codec tests passed in debug and release on macOS and Docker Linux arm64. Fresh extraction verified the 16 verdicts for four borrowed/owned read and finish controls. The source proof accounts for the unreachable borrowed arm after a successful fork. The runtime inventory has 83 open entries. [Transition proof](decisions/cache-owner-transition.md) and [source and receipts](decisions/cache-owner-8c016df.sha256)

### Candidate append across segment boundaries at c3ab239

For legacy and packed databases, the simulator refused the first write after 64 KiB of a 163,857-byte value's commit append. The trace ended at the refused write, before the first barrier. After persisting the pending writes, reopening returned revision 3 with the prior value in both current and retained roots. Retry committed revision 4, and backup preserved all payload bytes and retained revision 2. A healthy append wrote a contiguous range through the exact physical end.

All 37 durability tests passed in debug and release on macOS and Docker Linux arm64. Fresh archive extraction verified all 16 outcomes for the contiguous, segmented and direct-file arms and the segment loop. The archive includes the final decision manifest used to regenerate the inventory, which leaves 81 runtime entries open. [Source and receipts](decisions/candidate-append-c3ab239.sha256)

### Paged value origins across commit and compaction at fd97524

Adding an alias for a materialized 5,000-byte value reused its original object without reading its two regions during commit. Constructing a separate value with the same contents added one object. Compaction relocated both objects after dropping an obsolete payload. The reopened copy yielded the expected current and retained rows and rejected a write using a Value owned by the original database.

All ten paging tests passed in debug and release on macOS and Docker Linux arm64. The controls detected an extra object at offset 86,016, an unnecessary local read and a corrupt compacted graph when a source offset was reused in the destination. Archive replay verified all 12 outcomes. Three inventory entries were reconciled, leaving 78 runtime entries open. [Source and receipts](decisions/value-origin-fd97524.sha256)

### Packed row edits and lookup reuse at 4ee8241

The packed leaf rewrite fixture distinguished record insertion, replacement and deletion while preserving the retained rows. Streamed BLOB replacement exercised the descriptor edit arm across all three publication barriers. The page-sharing fixture detected loss of the relocation source identity across catalogs, and the identity-index fixture detected omission of the first entry while rebuilding a colliding bucket chain.

All 39 enabled tests across the packed BLOB, packed directory and storage capacity targets passed in debug and release on macOS and Docker Linux arm64. Seven separately scheduled capacity and benchmark cases were skipped. Fresh archive extraction verified all 20 mutation outcomes. The inventory reconciled five entries and leaves 73 runtime decisions open. [Source and receipts](decisions/packed-edits-4ee8241.sha256)

### Packed DATA growth at 134a362

Thirteen collections, three empty, place four distinct fields at allocation boundaries. After 8, 16, 32 and 64 serialized words the next field is respectively a collection ID, branch count, row count and branch offset. The test refused each allocation in a commit to the last collection. Every refusal returned OutOfMemory, kept the acknowledged revision and preserved the entire file. Retry reproduced an independent successful commit byte for byte. Reopen checked the row counts and payloads in all thirteen current and retained collections.

All 15 enabled packed-directory tests passed in debug and release on macOS and Docker Linux arm64. The million-key and ten-million-key capacity benchmarks were skipped. Four controls changed the returned error at the four growth sites; each was caught in every run. Fresh archive extraction verified all 16 outcomes. There are 69 open runtime decisions. [Source and receipts](decisions/catalog-growth-134a362.sha256)

### Packed leaf and branch allocation refusals at f5c46cc

One commit edited the last row of a two-branch collection, inserted rows on both sides of an existing key in a second collection, and populated an empty collection. Refusing each allocation in turn preserved the complete file and the acknowledged revision. Retrying produced the same file as an independent successful commit. Reopen checked all 129 rows of the first collection and the edited keys in the other two against both the current and retained snapshots.

The 16 enabled packed-directory tests passed on macOS and Docker Linux arm64 in debug and release. The two large capacity benchmarks were skipped. Five controls changed error propagation at leaf flushing, prefix and tail insertion, unchanged branch reuse, and first insertion in an empty tree. Archive replay verified all 20 outcomes. The inventory has 64 open runtime decisions. [Source and receipts](decisions/packed-refusal-f5c46cc.sha256)

### First packed branch split at b0ee196

Appending a 129th single-leaf row to a full 128-leaf branch forces the writer to flush that branch. Refusing each commit allocation returned OutOfMemory and preserved the original file. A retry reproduced the reference commit byte for byte. After reopen, both snapshots contained all 128 original rows and only the current snapshot contained the appended row.

All 17 enabled packed-directory tests passed in debug and release on macOS and Docker Linux arm64. The two capacity benchmarks were skipped. Changing the error returned at the branch flush was caught in all four lanes, and fresh archive extraction verified each outcome. The runtime queue has 63 open decisions. [Source and receipts](decisions/branch-split-b0ee196.sha256)

### Verified value shapes at 882641e

A sealed VALUE fixture exercised every scalar tag, a three-byte string, a one-key map, a one-element list and an unknown tag. Verification checked object end, weight, depth, number of recorded shapes and the composite flag. The string weighed 19 bytes, the list 32 and the map 33 including its key. Only the map and list set the composite flag. The unknown tag returned Corrupt and left the shape cache empty.

All 100 enabled codec tests passed in debug and release on macOS and Docker Linux arm64. The separately scheduled native read benchmark was skipped. Six controls changed the four tag arms and the two inputs to the composite flag. Fresh archive extraction verified all 24 outcomes. Comparing the packed source against its previous pin showed only a test appended to the existing test module, preserving all thirteen previously reviewed production spans. The inventory now has 61 open runtime decisions. [Source and receipts](decisions/shape-kind-882641e.sha256)

### Shared value weight overflow at 861667d

Under a 64 MiB live-byte budget, each added list page referenced its predecessor twice. On both 64-bit hosts the final child had logical weight 2⁶³ − 16 and depth 59. Recovery accepted that child. A three-element list then overflowed when adding its third child. A map overflowed when adding the 32-byte third key before reading its scalar child. Both returned Limit, preserved the verified child cache and added no parent shape.

All 101 enabled codec tests passed in debug and release on macOS and Docker Linux arm64. The native read benchmark was skipped. At each addition, substituting Invalid returned the wrong error and wrapping arithmetic admitted the oversized parent. Fresh extraction verified all 16 mutation outcomes. The inventory has 59 open runtime decisions. [Source and receipts](decisions/shape-weight-861667d.sha256)

### Hosted Darwin ThreadSanitizer at 9d9782b

The [macOS arm64 job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/job/150091586281) passed the instrumented workspace in 2,167 seconds. Its 73 test summaries reported 1,312 passes, zero failures and 20 ignored tests. Both deliberate race controls produced ThreadSanitizer diagnostics and exited with SIGABRT. The errno-reuse control passed.

The [downloaded artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16553042099) matched GitHub’s digest. All 394 recorded source hashes matched head 8fc16b9, whose tree is identical to integration commit 9d9782b. Review matched the eight process receipts, log byte counts and runtime manifest digest. This result covers the hosted integration source. [Archive checksum](decisions/hosted-tsan-9d9782b.sha256)

### Hosted Linux AddressSanitizer and atomic models at 9d9782b

The Linux x64 workspace run finished in 428 seconds. Its 73 test summaries reported 1,359 passes, zero failures and 20 ignored tests. The C memory, thread and file consumers passed against the instrumented Rust library. The C and Rust calibration programs each passed their valid case and produced the expected ASan diagnostic and exit code 86 for their invalid case. The ownership, FFI handle and budget models passed their baselines. All five deliberately broken variants failed at the designated assertion.

The two downloaded ZIPs matched GitHub’s SHA-256 digests. Review checked 33 process receipts, their cleanup and log lengths, and all 394 source hashes in each of the three reports against the hosted integration tree. The newer local commits still require their own qualification. [Workspace artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16539401586) · [C/Rust and model artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16538331881) · [Archive checksums](decisions/hosted-asan-9d9782b.sha256)

### Hosted core-library coverage at 9d9782b

The Linux x64 instrumented core-library binary passed 353 tests with one benchmark ignored. Summing the LLVM export for its 49 files reproduced the reported totals of 24,622 / 26,056 lines (94.50%), 33,998 / 36,150 regions (94.05%) and 2,134 / 2,339 functions (91.24%). The largest uncovered line counts were schema.rs (322), the native paging benchmark (194) and logical stream import/export (119). These counts describe this library-test profile, which includes in-source tests. The line-mode export contains zero branch or MC/DC records. Decision independence still requires separate evidence.

The restored ZIP matched the hosted digest. Review checked all 394 source hashes, all 12 command receipts and their log lengths, and the per-file LLVM totals against the summary. [Hosted coverage artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16538597953) · [Archive checksum](decisions/hosted-library-coverage-9d9782b.sha256)

### Linux quota and writeback recovery at 9d9782b

Linux x64 returned EDQUOT (122) on a quota-limited write and EIO (5) on three separate sync boundaries. After the quota refusal, data-sync failure or root-slot sync failure, a fresh process reopened revision 3. Retry published revision 4. After the witness sync failure the writer also reported an error, but two fresh processes already observed revision 4. All four cases preserved bookmark 1 at revision 2 and its complete rows.

The 12 maintenance campaigns exercised 24 operations. For each campaign a fresh macOS arm64 process reopened the archived advanced source at revision 213 and another reopened its backup at 212. All 24 processes verified 64 bookmarks, reproduced the four Linux content digests and preserved their input images byte for byte. The macOS release observer was built from 8fc16b9, which has the hosted integration tree.

The downloaded ZIP matched GitHub’s digest. Audit verified all 14 reports and their cleanup records, 4,409 artifact digests, the two Linux fixtures, and the 1,194 source entries against both the bound source archive and the checkout. The macOS observer receipts are archived alongside the original ZIP. [Hosted quota artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16540495897) · [Archive checksums](decisions/linux-quota-9d9782b.sha256)

### Windows mixed-version replication and StudyProgress at 9d9782b

The Windows snapshot test paired 315068f with 365daf6. Verified exports carried revisions 3, 4 and 5. While the local capture was 4, rejection of an incorrect peer pin left the follower at durable revision 3 with identical files. A trusted retry installed 4. When the local capture advanced to 5, a poll still reported follower revision 4 until installation. Repeat polling revision 5 preserved all follower files. Fresh macOS arm64 processes built from the integration tree read all three exports, both follower slots and the primary. Each verified the current 32,768-byte row and the retained row at revision 2 and preserved the input bytes.

The StudyProgress test paired fb80989 with 365daf6. Mixed peers reported a protocol negotiation error while their offline edits remained distinct. After both endpoints upgraded, both reported revision 8, counter 36, resolved values 80 and 20, and set members 1 through 4. Both returned exactly that state across the recorded post-restart observations.

Fresh archive extraction verified the two hosted ZIP digests, compared each endpoint source archive with its Git commit, matched the lockfiles and executable hashes, and checked all 90 command receipts and log digests. These passes cover the named endpoint pairs. Qualification of the eventual release endpoints remains open. [Snapshot artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16538424882) · [StudyProgress artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16539167108) · [Replay archive checksum](decisions/windows-upgrades-9d9782b.sha256)

### Unix compaction publication dispatch at 7b2a630

The existing fault trace observed both sides of six operations in order: exchange, directory sync, replacement-file sync, old-name removal, cleanup directory sync and cleanup file sync. On failure before exchange the canonical path retained its original bytes and inode. After exchange it held the complete compacted image. The test checked lease exclusion, scratch-file identity and the unrelated file, then reopened the canonical database and compared current and retained data.

Five new controls and the existing replacement-file sync control each relabeled one operation. Two made a required event disappear and four failed the ordered trace comparison. Archive replay verified all 24 outcomes in debug and release on macOS and Docker Linux arm64. The compaction suite passed 15 tests on macOS and 16 on Linux, including Linux’s inherited ACL case. These controls cover all six arms of the publication callback. The physical writeback evidence is recorded separately. The inventory now has 58 open runtime decisions. [Replay archive checksum](decisions/replace-steps-7b2a630.sha256)

### Delivered Linux and Windows Odin publication recovery at 9d9782b

The hosted x64 Odin consumers exercised six publication scenarios on each platform. A healthy commit used three flushes and reopened revision 4. The five error cases all left revision 3 visible to the writer. Fresh processes reopened revisions 3, 4, 4, 3 and 3 in the fixture’s mode order. Each finished at revision 4 with retained revision 2. A separate full NTFS volume returned error 112 and reopened at 3 while full. Retry after freeing space reached 4.

An isolated Ubuntu 24.04 amd64 container running under emulation on macOS arm64 reran all six Linux cases using the archived consumer, shared object and fault shim. Every exercise/reopen result matched the hosted JSON, and all twelve loader logs identified the relocated shared object. The full-volume case reached zero available blocks on a private 8 MiB tmpfs. A separate process verified current revision 3 and retained revision 2 there before any space was freed.

Fresh archive extraction verified 1,328 Linux and 2,693 Windows artifact hash entries. Each Windows exercise and recovery process in the six scenarios, and all three full-volume processes, identified the packaged DLL before and after its operation. The verified evidence covers these x64 artifacts at the integration commit. [Linux artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16538228393) · [Windows artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48815861845/artifacts/16539553256) · [Replay archive checksum](decisions/delivered-odin-9d9782b.sha256)

### Unix migration setup allocation failures at 27011f1

The public migration entry point with a captured hook uses four fallible setup allocations. The test refused each in turn through the integration binary’s thread-local Global allocator. Each refusal returned OutOfMemory before the first callback, released the hook capture and left the source byte-identical as the only directory entry. Retry migrated to the packed format and reopened current revision 4 with value 2 and bookmark 1 at revision 2 with value 1.

All ten allocator-routing tests passed in debug and release on macOS and Docker Linux arm64. Changing the error at the hook box or the operation budget failed the test at the second or fourth request respectively. Fresh extraction verified all eight mutation outcomes. The runtime decision queue now has 56 open entries. [Replay archive checksum](decisions/hook-alloc-27011f1.sha256)

### Local archive inventory at 3adac7e

The [checksum inventory](decisions/local-proof-inventory-3adac7e.sha256) covers 99 payloads totaling 3,270,584,211 bytes. It retains all 69 entries from the previous inventory and adds 30. Every measured digest matched an already committed checksum. Reading all 65 Zstandard tar files, 25 gzip tar files and nine ZIPs completed successfully. The tar listings and ZIP directories contained 525,598 entries in total.

From the archive directory, run `shasum -c /path/to/local-proof-inventory-3adac7e.sha256`. In a temporary local directory populated with hard links, all 99 passed. Removing the ThreadSanitizer archive produced a missing-file failure, and appending one byte to a separate copy produced a digest failure. Restoring the original entry returned all 99 checks to passing. This exercises the inventory and detection procedure on one filesystem. The NAS was unmounted, and independent off-machine custody and restore remain open.

### Full all-feature workspace at d34f89b

Clean checkouts at d34f89b passed `cargo +1.100.0 test --offline --locked --workspace --all-features` in debug and release. Each macOS arm64 profile reported 1,337 passes, zero failures and 20 ignored across 73 summaries. Each Docker Linux arm64 profile reported 1,384 passes, zero failures and 20 ignored across 73 summaries. The archive includes all four transcripts and the exact source. These are local results for the accumulated PR changes.

Two ignored Linux cases also ran separately with the debug binaries on dedicated 8 MiB tmpfs mounts, twice. Both text and JSON snapshot clients encountered ENOSPC after staging 151,552 of 307,200 bytes and, in a separate case, after staging the full payload before selection. All four reopened with follower revision 4, installed 5 after freeing space, preserved bookmark 1 at revision 2 and replayed the same receipt. During a coordinator journal failure the remote commit reached revision 4 while the journal remained at 3. Retry persisted the acknowledgment at journal revision 4 without changing the remote database. [Workspace logs, source and full-disk replay binaries](decisions/workspace-d34f89b.sha256)

### Coordinator receipt replay across nine maintenance cycles at ec432d3

Both extended coordinator workloads passed in debug and release on macOS and Docker Linux arm64. Each workload alternated two writer slots for 1,152 commits, with maintenance and restart every 128 writes. The sequenced workload continued from each compact backup. The journal workload restored the coordinator and both journals, checked both receipts and resumed each journal twice. A new check compared all three files before and after replay in every cycle. All were byte-identical. Each workload ended at revision 1,155.

The journal workload timed the entire local CLI write, including launching the client process. In release, macOS p50/p95/p99 were 35.07/40.08/44.30 ms, and Docker Linux p50/p95/p99 were 4.79/8.48/12.05 ms. Across nine cycles the release cutovers took 117–154 ms on macOS and 9–22 ms on Docker Linux, including stopping the server, copying and verifying all three databases, restarting and checking receipt replay. These local observations share one physical host. Intended-deployment latency budgets and operator acceptance remain open. [Exact source and eight run transcripts](decisions/journal-cycle-ec432d3.sha256)

### Packed-directory capacity on the accumulated branch at b184091

All four release runs scanned and compared every key and value in the current and retained roots after reopening. At one million keys these were revisions 492 and 490. At ten million they were 4,886 and 4,884. The one-key edit appended exactly 16,384 and 20,480 bytes respectively on each platform. The resulting files occupied 50,188,288 and 508,821,504 bytes by logical length.

| Platform, keys | Writable open | Read-only reopen | Full check | Point lookup p50 / p95 / p99 (µs) | Peak engine reader bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| macOS, 1M | 153 ms | 160 ms | 125 ms | 4.29 / 5.25 / 6.88 | 4,416,216 |
| Docker Linux, 1M | 106 ms | 109 ms | 109 ms | 4.33 / 5.25 / 6.75 | 4,416,208 |
| macOS, 10M | 1.212 s | 1.210 s | 1.211 s | 4.75 / 6.04 / 6.88 | 49,456,408 |
| Docker Linux, 10M | 1.047 s | 1.049 s | 1.069 s | 5.21 / 6.33 / 9.63 | 49,456,400 |

The reader budget was 67,108,864 bytes. Lookup percentiles cover 1,001 current-root reads after the full check. Both arm64 runs shared a physical host. Each million-key run also verified a 42,168,320-byte compact backup, shipped the snapshot to a follower, checked its durable acknowledgment after reopening, and compared every row of both roots on follower backup and restore. The ten-million-key check covers the primary database only. [Source, run commands and four transcripts (archive checksum)](decisions/packed-capacity-b184091.sha256)

### Persistent list edits at the million-entry limit

With the original million-entry list pinned, insertion at the last occupied position rejected the extra entry with `Error::Limit`. Removing the tail freed one slot for reinsertion. Overwriting index 65,536 in that refilled list preserved its tail and both earlier versions. The test read all one million original entries and enforced the 64 MiB engine peak across the edits. It passed in debug and release on macOS and Docker Linux arm64. The manual full and collection-keys capacity profiles now select this regression alongside the ten-million-key packed-directory check on Linux, macOS and Windows. Native Windows execution of the strengthened test remains pending. [Base revision, tested patch and four transcripts](decisions/list-capacity-2901213.sha256)

### Capacity workflow selection and evidence reconciliation at bd1f8fe

The full dispatch previously scheduled the ten-million-key packed-directory workload twice per OS. One collection job now runs the one-million and ten-million cases serially with replication enabled, followed by the million-entry list case. The dedicated capacity-branch push uses the same job. Native storage qualification runs its regular packed-directory tests separately. The two ignored bookmark benchmarks also run serially to avoid contention during timing. The library suite and stalled-follower test have separate Actions steps so each has its own exit status on Windows.

The two collection commands from the workflow passed all three cases on macOS and Docker Linux arm64 in release. The packed cases took 96.36 s and 54.86 s respectively. Actionlint 1.7.12 accepted the workflow. Refreshing the list test's evidence hash and rerunning the source review yielded 11,995 decisions in 239 files with zero inventory failures. The remaining individual gaps are 56 runtime, 182 driver and 7,467 tooling. Hosted Windows execution on this head remains pending. [Exact source, workflow patch, local runs and inventory review](decisions/capacity-matrix-bd1f8fe.sha256)

### Encoder value-cache admission at 757b4e8

A fixture seeded the identity index with 16,383 distinct cached values in an extended-format encoder. The last available slot accepted a new value at offset 67,125,248. With all 16,384 slots occupied and the allocator refusing new requests, the encoder returned Limit for a fresh value and the original offset for the cached value. Neither call advanced the append position. This exercises the encoder directly with a modeled prefix.

Moving the guard one entry earlier rejected the last legal insertion. Moving it one entry later attempted an allocation and returned OutOfMemory instead of Limit. Both named mutations failed at those assertions in debug and release on macOS and Docker Linux arm64. Fresh extraction verified all eight outcomes and their passing baselines. The source review retains the earlier codec file bindings and leaves 55 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Source, transcripts and mutation evidence](decisions/encoder-cache-limit-757b4e8.sha256)

### Physical DATA selection and reverse migration at e247d2b

The same one-key transaction appended VALUE, DATA and COMMIT in V2. Packed format appended a leaf containing the scalar, a branch, DATA and COMMIT. Each database passed full verification after reopening, returned 42 for the new key and preserved its absence in the retained snapshot. Forcing packed writes through the V2 encoder failed the exact object-sequence comparison.

The migration fixture now returns to V2 after traversing packed format and three extended capacities. At every step it compared the entire source file before and after the copy, reopened the destination, verified its identity and revision and read current value 53 and retained value 17. The final V2 database issued the expected next collection and bookmark IDs. Omitting traversal of the paged source base caused destination verification to return Corrupt.

Both controls were caught at the expected assertions in debug and release on macOS and Docker Linux arm64. Fresh archive extraction verified all eight outcomes and passing baselines. The source review now has 52 runtime, 182 driver and 7,467 tooling gaps. [Source, transcripts and mutation evidence](decisions/data-formats-e247d2b.sha256)

### Inline and external BLOB migration at d787a0d

The fixture retained an 8,192-byte value and replaced it with a different value of the same length. It migrated that database from packed to 64 MiB extended, then to 256 MiB extended, back to packed and finally between two packed files. Every destination passed full verification and returned the exact bytes and revisions for both snapshots. Both extended copies contained two BLOB objects. Both packed copies contained zero. Each source remained byte-identical after its migration.

Forcing a direct page copy across incompatible formats left zero BLOB objects in the first extended copy. Skipping BLOB relocation during a compatible extended copy caused destination verification to return Corrupt. Debug and release baselines passed on macOS and Docker Linux arm64. Fresh extraction verified all eight mutation failures against those baselines. Reconciliation leaves 50 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Source and mutation evidence](decisions/blob-format-copy-d787a0d.sha256)

### Choosing a packed collection's source rows at 77864ab

The packed writer visits the entire base when one exists and cannot be reused. Three existing public fixtures distinguish its inputs.

| Collection | Base exists | Reusable tree absent | Observed behavior |
| --- | --- | --- | --- |
| Newly created | False | True | Creation succeeds without visiting a base. Forcing the visit returns Invalid. |
| Same database, one edit among 17,000 keys | True | False | The edit appends 16,384 bytes. Forcing a full visit appends 729,088 bytes. Both roots reopen with all expected values in the baseline. |
| Migration across packed and extended formats | True | True | The rebuilt rows preserve both large values. Skipping the visit produces a corrupt destination during verification. |

The original seven-key multi-edit fixture accepted the unnecessary rebuild because its resulting leaf count happened to match. The existing 17,000-key fixture measured the append difference. Separate mutations disabling the packed match arm or rejecting the fallback arm reproduced the oversized append or failed collection creation, respectively. All five controls failed at their expected assertions in debug and release on macOS and Docker Linux arm64. Fresh extraction verified 20 mutation outcomes with matching passing baselines. Reconciliation leaves 47 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Exact source and mutation transcripts](decisions/packed-base-arms-77864ab.sha256)

### Local proof restore drill at 63ae4a5

The [checksum inventory](decisions/local-proof-inventory-63ae4a5.sha256) covers 108 payloads totaling 3,321,925,698 bytes. Reading them on macOS reproduced every digest from the prior inventory and the nine newer committed checksums. To repeat that check from the archive directory, run `shasum -a 256 -c /path/to/local-proof-inventory-63ae4a5.sha256`.

A fresh, network-isolated Linux arm64 container copied the nine newer archives (51,341,487 compressed bytes) into its own writable filesystem. It verified the copies with GNU sha256sum and decompressed and extracted all nine there. The archived auditors checked four mutation campaigns, the nine-cycle coordinator workloads, packed-directory capacity and the workspace and full-disk results. For the two bundles without an auditor, the drill checked the four named million-entry list passes and the passing packed-directory and list summaries from each platform. This replay checked recorded results. New engine executions and hosted qualification are tracked separately. The container and archives shared the same physical host. The NAS was unavailable, so off-machine custody and independent restore remain open.

### Graph-reader work limit and repeat extent checks at 0e4bf44

For a sealed 4,096-byte VALUE object, the reader charges 4,160 bytes of verification work. A seeded counter accepted the object at the exact work limit. Exceeding the limit by one or overflowing the counter returned Limit after one header read, without changing the counter or registering the object. The V2 reader registered one occupied region. The extended reader recorded the half-open extent [20,480, 24,576). Trying to read that object again returned Corrupt after the header, before an armed fault on the body read.

Four named mutations changed the work error, skipped the extent precheck, changed the overlap error or registered an extended extent in the region array. Each failed at the expected assertion in debug and release on both macOS and Docker Linux arm64. The public paging and storage-capacity suites passed 20 tests per lane, including on-demand reads of damaged BLOBs and full checks of retained-only data. Five opt-in capacity tests remained outside this run. Fresh extraction verified all 16 mutation outcomes. The inventory leaves 43 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Source, mutation evidence and public test transcripts](decisions/reader-extents-0e4bf44.sha256)

### Deferred byte-value verification under allocation failure at dcccc87

The V2 graph reader verified the shape of a 4,096-byte byte string using a 64-byte object header and a 16-byte prefix. The simulator recorded those same two reads at every allocation allowance. Refusing the prefix buffer, region array or shape cache returned OutOfMemory and left the shape cache empty. Dropping each reader returned live bytes to the initial value. A fresh reader admitting all three allocations recovered the expected weight, depth and end offset. Its cached read succeeded with both I/O and allocations refused.

Mapping the first or third allocation error to Invalid failed at allowance zero or two respectively. Baselines passed and both controls were caught in debug and release on macOS and Docker Linux arm64. The same fixture passed under Miri with strict provenance on macOS (rustc nightly 708c94ef0). Fresh extraction verified all eight mutation runs and the Miri transcript. Reconciliation leaves 41 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Exact source and verification transcripts](decisions/deferred-alloc-dcccc87.sha256)

### Extended BLOB header alignment and native threshold round trip at 9e57c93

At the reader's object boundary, a 64 MiB + 1 byte object length selected extended alignment only for an extended-format BLOB. The same length was rejected for a VALUE in the extended format and for a BLOB in V2. An extended BLOB ending exactly at the 256 MiB file boundary was admitted. An object length exceeding the capacity by one returned Corrupt. All five cases read exactly the 64-byte header. This fixture isolates deferred header admission using a declared file bound and an absent body. Three named controls changed kind selection, format selection or alignment error propagation. Debug and release runs on macOS and Docker Linux arm64 caught all 12 mutations.

On real files, the release streaming lifecycle used payloads of 67,108,800 and 67,108,801 bytes, placing the object with its header exactly at 64 MiB and one byte beyond. Only the two workload constants changed. After an interrupted replacement and retry, each platform verified SHA-256 for the current and retained values on reopen, backup, restore, compact copy and in-place compaction. Both platforms produced the same two digests. Replacement peaked at 82,786 charged engine bytes on macOS and 82,778 on Docker Linux. The configured budget was 64 MiB. The inventory leaves 38 individual runtime gaps, 182 driver gaps and 7,467 tooling gaps. [Exact source, threshold fixture patch, transcripts and mutation evidence](decisions/blob-alignment-9e57c93.sha256)

### Standalone fuzz seed and model replay at ba6a89d

All 55 tests in the locked fuzz workspace passed in debug and release on macOS arm64 and Docker Linux arm64 (220 test executions, zero ignored). These include seed replay, model comparisons, interrupted witness repair, recovery budget and I/O failures, and synchronized snapshot reads. Each lane used the same committed source. The Linux runs used dependencies vendored from the fuzz lockfile in a container with networking disabled. Reproduce either profile with `cargo +1.100.0 test --locked --offline --manifest-path fuzz/Cargo.toml --lib`, adding `--release` for the optimized lane. Restoring the local archive reproduced the four transcripts byte for byte. The extended ASan campaign is tracked separately. [Source and replay logs](decisions/fuzz-replay-ba6a89d.sha256)

### Detecting an incomplete fuzz archive during restore

The offline verifier previously accepted a restored campaign with a target's generated corpus directory missing. It now requires a real directory at each recorded target's corpus path. Empty directories remain valid. This check covers the directory itself. Individual generated corpus members are covered by the outer archive checksum.

The six fuzz-tool tests passed in debug and release on macOS and Docker Linux arm64. The regression removes the directory, substitutes a regular file and restores the directory. Removing the verifier check caused the regression to fail in both macOS profiles. A restore of the hosted campaign at 291c86c accepted all 22 targets and 21,053 runs. Moving the raw-image corpus outside the restore tree produced an error naming that directory. Moving it back reproduced the original verification report byte for byte. Source reconciliation lists 38 runtime, 182 driver and 7,468 tooling gaps. [Tested patch and restore transcripts](decisions/corpus-restore-b0592e2.sha256)

### Feasibility of the deferred VALUE prefix-length condition at f7da15d

In the graph reader, a VALUE is eligible for a deferred 16-byte prefix read only after its aligned size exceeds one 4,096-byte region. Its checked, unaligned length is the 64-byte header plus the payload length. Rounding up to a region gives a size greater than 4,096 only if the unaligned length is at least 4,097. The smallest eligible payload is therefore 4,033 bytes. A payload shorter than 16 bytes cannot reach the final length comparison with the preceding conditions true. This holds in the extended format too, since only a BLOB takes the alternative alignment arm. Overflow, capacity and file-bound errors return before prefix selection.

In a disposable checkout, deleting only the final length comparison preserved all ten public paging tests in both macOS arm64 profiles. The fixture with 4,016 and 4,017 **body** bytes exercises payload lengths of 4,032 and 4,033 after the 16-byte type/length prefix. Corruption of the smaller byte value fails open. Corruption of the larger byte value fails lookup and full check. The arithmetic establishes infeasibility for the final condition. The test replay checks observable boundary behavior. The earlier conditions still require individual evidence in the inventory, and this review does not change its gap count. [Source, one-line experiment and four paging transcripts](decisions/prefix-invariant-f7da15d.sha256)

### Deferred prefix selection at e528b40

A sealed VALUE with a 4,033-byte payload took two reads in witnessed mode, a 64-byte header and a 16-byte prefix. Switching off the witness caused a full read of both regions. Changing the envelope to DATA while keeping the same bytes also caused full verification. Shortening the witnessed VALUE payload by one byte caused a full read of its single region. Each row checked the complete sequence of offsets and lengths and the exact bytes the reader returned.

Ignoring witness mode, ignoring object kind or ignoring the region boundary each failed the deferred-state assertion. All three controls were caught in debug and release on macOS and Docker Linux arm64. Fresh archive extraction reproduced all four evidence directories. The two- and three-term short-circuit expressions now have directed decision pairs. The enclosing four-term decision remains open in the inventory, with its last condition covered by the preceding feasibility analysis. Reconciliation at this source leaves 36 runtime, 182 driver and 7,468 tooling gaps. [Frozen source, baselines and 12 mutation outcomes](decisions/deferred-prefix-e528b40.sha256)

### Consistent live and restored fuzz verdicts at 5435075

The extended campaign at ba6a89d exposed a discrepancy. libFuzzer can save a slow input and exit successfully. The live runner accepted the target while the offline release verifier required an empty artifacts directory. Four saved inputs from retention/compaction, CRDT scheduling, snapshot frames and snapshot install each replayed 100 times under the original ASan binary. All four replays exited successfully. The reported slow executions remain part of that campaign's evidence.

The runner now inspects every target's artifacts directory, records its verdict and continues the campaign after a finding. The restore check also rejects an explicit negative verdict if an artifact is subsequently removed. Older evidence still undergoes direct directory inspection. In two clean-checkout runs of the raw-image target, libFuzzer exited zero after exactly 1,000 executions. Placing a control file in the artifacts directory during the first run made both target and campaign fail. The second run passed with its directory empty. Six verifier tests passed in debug and release on macOS and Docker Linux arm64. Fresh extraction reproduced the two evidence trees and the four replay records. This qualifies the verdict change only. [Source, campaign controls and replay evidence](decisions/fuzz-verdict-5435075.sha256)

### Logical import when the publication parent moves at e2999e0

On macOS and Linux, a stream reader renamed the destination parent during the final EOF probe. The staged file remained open. Opening the original parent for publication returned Io, and neither the original path nor the moved directory contained the published database. After restoring the parent name, a fresh import verified the 12,000-byte current and retained BLOBs at revisions 5 and 3, their nested values and a byte-identical logical export. The fixture removes its entire temporary tree on exit. The guarantee exercised here is refusal to publish, including when an external directory rename can leave private staging files behind.

Changing the directory-open error to Invalid failed the public API assertion in debug and release on macOS and Docker Linux arm64. Reconciliation at this source leaves 35 runtime, 182 driver and 7,470 tooling gaps. [Source, four mutation transcripts and retained-root checks](decisions/logical-parent-e2999e0.sha256)

### Source reader selection for native replacement at 6a73169

On macOS and Linux, the same V2 database and requested V2 output distinguish ordinary compaction from explicit migration. A hook allowed stabilization to write the witness, then refused the next source read. Eager compaction completed with this hook. Paged migration needed a later read, returned Io and preserved the source byte for byte. Reopening verified the identity, current value 53 and bookmarked value 17. A retry without the fault migrated successfully and reopened both roots.

Forcing either reader mode for both operations broke the test on macOS and Docker Linux arm64 in debug and release. The restored archive contains all eight mutation transcripts and matching baselines. Reconciliation leaves 34 runtime records (21 codec, six operational and seven native), 182 driver records and 7,470 tooling records open. [Source and native mutation evidence](decisions/replacement-reader-6a73169.sha256)

### Extended macOS ASan campaign at ba6a89d

All 22 targets ran, completing 1,321,600 executions in total. Nine reached 100,000 executions. The remaining targets finished below that count with the 120-second libFuzzer time budget configured. All target processes exited zero. Four targets saved slow inputs, so the offline verifier rejected the campaign. Each saved input completed 100 replays with its original instrumented binary. This run remains recorded as a failed release gate.

An independent archive restore matched each target to the frozen manifest, checked its actual completion line, command status, process cleanup and unchanged source, seeds and lockfile. It also recovered the four inputs and their replay transcripts. The subsequent campaign uses the corrected live verdict from 5435075. [Frozen source, complete campaign, generated corpora, slow inputs and verifier refusal](decisions/extended-observations-ba6a89d.sha256)

### Packed DATA rebasing for a current and retained head at aeb79c0

Two heads at revisions 1 and 2 shared the same collection and DATA revision. With the encoder at revision 2, both writes returned the same offset and emitted identical object bytes. Only the current head produced a replacement in-memory directory with the packed collection. Its additional allocator requests matched an independently measured singleton map insertion plus one shared head.

Forcing or suppressing either the collection insertion or the head replacement failed the fixture in debug and release on macOS and Docker Linux arm64. Restoring the archive reproduced all four evidence directories, covering 16 mutation outcomes. The inventory at this source leaves 32 runtime, 182 driver and 7,470 tooling gaps. [Source, decision controls and transcripts](decisions/packed-rebase-aeb79c0.sha256)

### BLOB relocation across three append modes at 136d01e

For a 4,103-byte external BLOB born at revision 3, a fresh-file writer and both in-memory append modes copied the complete 8,192-byte sealed object. Each copy matched the original header, checksum, payload and padding. The row descriptor changed only its offset. An adjacent inline row kept its original bytes. A truncated row and a short BLOB descriptor each returned Corrupt before advancing the append cursor or changing the input.

Changing either parse error, retaining the old offset in fresh-file mode or assigning the current revision to the buffered copy failed the fixture. All 16 mutation runs passed in debug and release on macOS and Docker Linux arm64. The restored transcripts cover all three destination modes. [Source and relocation evidence](decisions/relocation-modes-136d01e.sha256)

After the [deferred prefix-length review](decisions/recovery-extent-bounds.md#deferred-value-prefix-selection) at c48f3e8, the inventory has 28 remaining runtime records, 182 driver records and 7,470 tooling records. The enclosing prefix check has a coupled disposition with three observed independent pairs and one infeasible pair.

### Packed branch capacity and row rewrite at e71e8e8

With one shared branch repeated to isolate vector capacity, the extended writer admitted exactly 1 or 16,385 entries under the two selected collection limits. Both the legacy packed writer and an encoder without a packed source admitted exactly 16,384 entries. Each refused the next entry with Limit and retained the last accepted branch. This measures branch indexing independently of physical file capacity.

At the leaf rewrite boundary, truncating one inline row by a byte while retaining a matching checksum returned Corrupt before any leaf or append was emitted. Retrying the complete row with the same builder reproduced its payload and checksum. All three mutations were caught in debug and release on macOS and Docker Linux arm64. Restoring the proof reproduced the 12 mutation outcomes. [Frozen source and native results](decisions/builder-limits-e71e8e8.sha256)

### Four V2 DATA row paths and allocation refusal at c1159fb

The original alias test passed even when the same-image disk row wrote offset zero. It inspected physical VALUE offsets and reopened the compacted copy. Compaction could reconstruct the row from the live graph. Reopening a separate copy of the exact appended image before compaction exposed Corrupt. The unmodified implementation reopened the current original, alias and equal-but-distinct value and the retained original. A format migration exercised the packed-row arm, and the alias fixture exercised memory overlays, same-source offsets and relocation into a different file.

A separate V2 encoder fixture used a 2,048-byte key and a 5,000-byte value over a paged base. It checked the DATA payload against independently assembled wire fields. Every allocator refusal returned OutOfMemory and restored the original live-byte count. Admitting the full request count reproduced the offset and append bytes. Changing either the memory-row value error or the key write error failed the sweep.

All six mutations were caught in debug and release on macOS and Docker Linux arm64. The restored archive includes the earlier surviving mutation and the 24 outcomes after strengthening the test. Reconciliation at c1159fb leaves 23 runtime decisions (10 codec, seven native and six operational), 182 driver decisions and 7,470 tooling decisions open. [Source, earlier survivor and four-lane results](decisions/data-overlay-c1159fb.sha256)

### Cached graph-reference admission at 2dc8cdf

Eager decoding and shape verification each cached a sealed scalar at the maximum allowed depth. With I/O refused, both reused it at that depth and rejected depth plus one, a parent equal to the child offset, and an unaligned offset mapping to the same cached region. Each lookup produced an empty I/O trace. The eager reader checks alignment on its cache lookup and falls through to object validation. The shape reader checks alignment in its entry guard.

Removing either depth check or the shape alignment check admitted an invalid reference. Changing just the parent-order diagnostic returned Invalid in place of Corrupt for both readers. These two mutations distinguish the entry guard from later object and cache bounds that also reject a child at its parent offset. All 20 mutation runs failed their directed assertions on macOS and Docker Linux arm64 in debug and release. Fresh extraction reproduced the four result directories. [Frozen source, input pairs and mutation evidence](decisions/cached-guards-2dc8cdf.sha256)

### Owned packed rows after a cached branch lookup at a6c8e27

A unit fixture supplied branch metadata directly to isolate the second row parser that constructs owned values. A leaf with a truncated row and a leaf with a short BLOB descriptor each had a matching payload checksum. Both cases returned Corrupt after exactly one leaf-body read. A valid leaf with the same key produced the expected three-byte value. This exercises error propagation below the branch cache. Ordinary recovery also parses rows earlier when it first verifies the leaf.

Changing either propagated error to Invalid caused the fixture to fail in debug and release on macOS and Docker Linux arm64. Fresh extraction reproduced all eight mutation outcomes. [Source and materialization evidence](decisions/owned-rows-a6c8e27.sha256)

### Object admission and extended fuzz replay

At `312301f` the object admission fixture exercises new and occupied regions in both formats. It seeds the reader count at the legacy boundary to isolate its defensive cap. Four mutation controls were caught in debug and release on both macOS and Docker Linux (16 outcomes). The [archive checksum](decisions/object-admission-312301f.sha256) identifies the source and results.

At `5435075` the extended macOS address-sanitizer campaign completed 1,350,280 executions across 22 targets. The offline verifier accepted the restored evidence. The [archive checksum](decisions/extended-fuzz-5435075.sha256) covers the campaign and verifier result. Off-machine custody remains pending.

### Extended import under descriptor exhaustion

At `22e8297` the public extended-format importer was exercised under a 64-descriptor subprocess limit on macOS and Docker Linux. With the descriptor table full, import consumed the 32-byte header, reported `Io` with `OpenDirectory`/EMFILE while creating the staged file, and removed the temporary directory. Releasing the descriptors allowed the same bytes to restore both current and retained data. Both debug and release passed on both hosts. Remapping the create error to `Invalid` failed the named assertion in each lane. The [proof checksum](decisions/staged-create-77d7973.sha256) covers the logs, mutation script and subsequent `77d7973` source archive. The runtime ledger has 12 remaining decisions.

### Extended import backend allocation after EOF

At `b68d957` the allocator-routing suite refuses exactly one Global allocation after the extended importer reads the checksum and probes EOF. Constructing the storage backend returns `OutOfMemory`, removes the staged image and leaves the destination available for retry. A successful retry re-exports the golden logical stream byte for byte. All 11 allocator-routing tests passed in debug and release on macOS and Docker Linux. Remapping the backend error to `Invalid` failed the expected assertion in all four lanes. An earlier macOS release attempt returned `Io` at an undetermined stage. The final test checks that EOF was reached and captures native diagnostics on an early return. The final macOS release mutant produced the expected assertion in 50 additional executions. The [archive checksum](decisions/import-backend-b68d957.sha256) identifies the source, control, original discrepancy and restored logs. Eleven runtime decisions remain open.

### Logical restore at the live-byte limit

Windows MSVC debug at `cdbc058` passed the native missing-source, occupied-destination and successful publication fixture. The same job observed a valid import at a budget one byte below the roomy run’s peak. Geometric growth admits an exact-size retry under pressure. At `4c5a6d4` the regression brackets observed refusal and success budgets for each storage format, checks the reported peak and exported bytes of successful probes, and requires a fully consumed input plus an empty staging directory on the late refusal. Extended-format probes also isolate the trailer transition. All four named acquire, encode, install and verify controls caught the changed error on macOS and Docker Linux in debug and release (16 outcomes). A local release compile ran out of disk space and was repeated after cleaning build outputs. The [proof checksum](decisions/logical-budget-4c5a6d4.sha256) covers the evidence. The repaired Windows budget test awaits native CI.

### Unix namespace file-type checks

At `5de3de2` both lease verification and maintenance name matching accept the matching regular file. Opening the single-link character device `/dev/null` read-only gives the same device and inode as a second descriptor opened through the checked location. Lease verification returns `Busy` and maintenance name matching returns `Invalid`. Removing either file-type check incorrectly accepts the character device. Both controls failed at the expected assertions in debug and release on macOS and Docker Linux (eight outcomes). The [proof checksum](decisions/namespace-file-type-5de3de2.sha256) covers the extracted source and evidence. The seven compound namespace decisions remain open pending independent device-number evidence with equal inode numbers.

### Unix device-number independence at `79eb49f`

Two independently mounted HFS+ images on macOS each assigned inode 18 to their single-link witness file. Two private tmpfs mounts on Docker Linux each assigned inode 2. Both members of each pair were regular files on different devices. Each path accepted its own descriptor. Crossing the descriptors returned `Busy` for the writer lease and `Invalid` for maintenance name matching in both directions.

| Changed condition, compared with a matching single-link regular file | Lease check | Maintenance check |
| --- | --- | --- |
| File type alone, using two descriptors to the same character device | Busy | Invalid |
| Device number alone, using equal inode numbers | Busy | Invalid |
| Inode number alone, using a replacement on the same device | Busy | Invalid |
| Link count alone, using a second hard link | Success | Invalid |

The three fixtures passed in macOS and Docker Linux debug and release. Removing the file type, device number or inode number check from either operation, or the link-count check from maintenance, caused the named refusal to incorrectly succeed. All seven mutations were caught in each lane (28 outcomes). The [archive checksum](decisions/unix-device-pair-79eb49f.sha256) covers the frozen source, seven substitutions, two disk images, and baseline and mutant logs. The decision inventory now has four open runtime records, all in logical import and publication. Compiler-wide MC/DC and release qualification remain separate gates.

To repeat the device case, supply two regular files with identical inode numbers and different device numbers. On macOS create a seed directory containing one file, then run `hdiutil create -fs HFS+ -srcfolder "$seed" -format UDRO "$image"` twice with separate image names. Attach each at its own empty mount point with `hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$mount" "$image"`. On Docker Linux start the container with `--tmpfs /left --tmpfs /right` and create `witness` as the first file on each mount. Run the explicit test in both profiles and detach the images afterward.

```sh
WDB_DEVICE_PAIR_LEFT="$left/witness" WDB_DEVICE_PAIR_RIGHT="$right/witness" \
  cargo +1.100.0 test --locked --offline -p weekend-db --all-features --lib \
  storage::file::namespace_identity_tests::equal_inode_numbers_on_different_devices_do_not_match \
  -- --ignored --exact --nocapture
```

### ENOSPC during extended import publication

The [native logical publication ledger](decisions/native-logical-publication.md) records a real ENOSPC after the header write and before either root slot on Docker Linux at `e345a78`. The failed import removed the stage and a retry after freeing space re-exported the golden stream exactly. The error substitution was caught in both Linux profiles. Three runtime decisions remain after reconciliation.

### Exact descriptor-exhaustion mutation verdict at `f999acb`

The Linux debug shard at `39b328a` rejected the descriptor-exhaustion baseline because the child and parent each printed a libtest report. The parent now captures the child output, checks its exit status and includes escaped diagnostics on failure. The standard `xtask mutations` runner accepted one matching baseline and caught the staged-create error substitution. The EOF allocation and both Unix file-type controls passed through the same runner. All 16 outcomes passed on macOS and Docker Linux in debug and release from clean checkouts. Initial release attempts were interrupted by storage pressure; the final evidence is from complete runs. The [proof checksum](decisions/exact-child-f999acb.sha256) covers both source archives and the restored verdicts. At `c8de61e` the Linux workspace Clippy gate passed and the new Windows volume-root publication test cross-compiled in both profiles. Native Windows verification of that fixture remains pending.

### Native staging identity refusal

At `e6fb78c` a traced Linux import propagated EIO on its 16-byte random identity request before creating a staging directory. Debug and release both caught the error substitution and a retry with normal entropy reproduced the exact golden stream. The [native publication ledger](decisions/native-logical-publication.md#staging-identity-refusal-on-linux) records the replay command and proof checksum. Two runtime decisions remain, both Windows publication paths.

### Windows publication mutation qualification

The `windows-logical-` registry pins the canonical-source and missing-staging-parent substitutions to the Windows publication source. The R1 plan schedules them for changes to that code, its runner, registry or toolchain inputs, and on full scheduled, manual and release qualifications. The native Job-owned runner executes both profiles and records each test executable, expected assertion and source hash in the workflow artifact. The nine host-side Windows runner contract tests passed on macOS in debug and release, both MSVC target checks compiled, and the inventory reconciled 12,001 records. Native results are pending. Run `cargo +1.100.0 xtask mutations --case windows-logical- --toolchain 1.100.0 --output target/windows-publication` on Windows to repeat the campaign.

### Admin migration targets and logical limits

At `cdb3c22` the admin parser exercised the empty default, explicit limits, malformed argument count, each independently incorrect flag and each invalid numeric value. All five supported migration targets mapped to their requested physical format and capacity. An unrecognized target returned `Invalid`. Twelve substitutions were caught in debug and release on both macOS and Docker Linux (48 outcomes). The [archive checksum](decisions/admin-options-cdb3c22.sha256) covers the clean source and restored canonical runner verdicts. Six driver decisions closed, leaving 176 open.

### Admin stream commands and native Windows publication

At `3688291` the public admin executable round-tripped the golden stream byte for byte and preserved the original destination on refusal. Nine named controls exercised command dispatch, argument errors, missing files and error propagation in debug and release on macOS and Docker Linux. All 36 substitutions were caught. The restored [admin stream archive](decisions/admin-stream-3688291.sha256) binds those results to the tested source.

Native Windows evidence at `d61ee94` closes the two remaining publication records. The reconciled R1 inventory has zero open runtime, 166 open driver and 7,473 open tooling records. Compiler-wide MC/DC remains unmeasured. [Publication decision pairs](decisions/native-logical-publication.md#windows-publication-mutation-qualification)

### Power-cut harness flush observation

At `85ac49d` the harness selected all six flush boundaries, accepted both non-parking phases, and preserved the prior cut after an invalid request. Real file flushes before and after arming exercised the counter. Finishing after two or four flushes failed and finishing after three succeeded. Opening a missing file propagated `NotFound`, and syncing a released file propagated `Io`. Nine substitutions were caught on macOS and Docker Linux in debug and release. [Phase and flush evidence checksum](decisions/power-barrier-85ac49d.sha256)

At `61bbe91` the existing process-interruption test killed and reaped the worker immediately after reading the boundary response. It reopened the current and retained roots at each flush boundary. Skipping flush three produced an unexpected acknowledgment, and reversing the side reported the wrong boundary. Both substitutions failed the specific reply assertion in all four lanes. Restoring the two archives reproduced the original results. These process-interruption tests qualify the harness. Physical power loss remains outside the tested scope. [Process interruption evidence checksum](decisions/power-park-61bbe91.sha256)

All 11 decision records in the barrier module now have evidence. Across 12,001 inventoried records, R1 has zero open runtime records, 155 open driver records and 7,473 open tooling records.

### External acknowledgment ledger and permitted recovery revisions

At `b1aba2a`, four independently built, valid database images from the same trial represented steps 1–4. The verifier read each image against eight ledger endings for step 3. It accepted exactly 12 of the 32 combinations. For each accepted image it checked current contents and the expected bookmark set. For each refusal it reported the recovered step and the permitted interval.

| Ledger ending | Permitted recovered steps |
| --- | --- |
| SEND 3 without a reply | 2 or 3 |
| CUT before or after flush 1 | 2 |
| CUT before or after flush 2, or before flush 3 | 2 or 3 |
| CUT after flush 3 | 3 |
| ACK 3 followed by its cut marker | 3 |

The parser accepted both worker identities and all 4,096 sequential receipts. It rejected step 4,097, a second outstanding send, a duplicate or incorrect receipt, malformed headers, invalid cuts and entries after a terminal cut. The 20 parser decisions now have named controls. Across parser and verifier, 22 substitutions failed their named tests in macOS and Docker Linux debug and release (88 outcomes). The range controls changed the set of accepted images. The [restored archive checksum](decisions/power-ledger-b1aba2a.sha256) binds the source and four campaigns. The reconciled ledger has 133 open driver records and 7,473 open tooling records. Native Windows execution on this source remains outstanding.

### Recovery verifier contents and read failures

At `d776788`, three valid on-disk images independently exercised correct payloads, a wrong current payload and a wrong retained payload. All three passed the database graph check. The external verifier accepted only the correct image. Additional images reached the exact acknowledged revision with a missing or unexpected bookmark. Independent substitutions tested revision, row count, trial seed, key presence, field types, edit values, payload and bookmark checks. All 19 controls were caught in debug and release on macOS and Docker Linux. [Root-field evidence checksum](decisions/power-root-fields-d776788.sha256)

At `edddc43`, the verifier propagated missing-ledger and missing-database errors, rejected an unseeded database, and reported the missing collection at the expected revision. An image with a damaged deferred payload opened successfully, then full verification returned `Corrupt`. All five error controls were caught in the four lanes. [Preflight evidence checksum](decisions/power-verify-errors-edddc43.sha256)

At `8e882a1`, the simulator first completed full verification. The test then injected an I/O error at the first recorded read for the trial key, sequence key and current payload in separate reopens. Each propagated `Io` at the expected read, and each cleared fault allowed the same snapshot to verify. All three remapping controls were caught in all four lanes. The three restored archives account for 108 mutation outcomes. All 18 source decisions in `check_root` have named controls. The reconciled R1 ledger has zero open runtime records, 106 open driver records and 7,473 open tooling records. [Read-fault evidence checksum](decisions/power-root-reads-8e882a1.sha256)

### Native Windows harness and administrative file operations

The x86_64 Windows MSVC release calibration at `3d3fbde` passed 13 tests, including the external ledger, wrong current and retained payloads, the exact bookmark set, interrupted workers, and a full check that failed after a successful open. The archived job summary and log matched their restored copies. The later simulator fault controls at `8e882a1` have macOS and Linux evidence. [Windows qualification](windows-power-cut.md)

At `75c2453`, the admin CLI imported and re-exported the version-one fixture byte for byte. Verified backup, restore from backup, salvage, migrated copies, and in-place migration on macOS and Linux all preserved the fixture, including its retained root. An occupied destination stayed byte-identical after refusal. A missing database, malformed input, invalid format, missing input, and a directory that opened but could not be read all returned the expected statuses. All 22 controls were caught in debug and release on both platforms. The source check rejected initial release results from an adjacent checkout. Both release lanes were rerun with a runner bound to the frozen source. Only the four matching campaigns entered the archive. [Restored CLI evidence checksum](decisions/admin-copies-75c2453.sha256)

At `be10d9d`, disabling either command in the backup/restore dispatch failed the CLI test. At `851d459`, a zero file-size limit on the export process made the write fail after creation and left the destination empty. The CLI reported `Io`, and retry to a fresh destination reproduced the exact logical bytes. The three campaigns account for 100 detected substitutions. The ledger now has zero open runtime, 80 open driver and 7,473 open tooling records. Five of the driver gaps remain in the admin CLI. [Dispatch evidence checksum](decisions/admin-copy-dispatch-be10d9d.sha256) · [Write-refusal evidence checksum](decisions/admin-write-851d459.sha256)

### Logical stream errors and Linux atomic exchange

The Linux admin tests exercised input metadata failure, final export sync failure and a sparse input one byte beyond the 32-bit addressable range. All three returned the expected status and all error substitutions failed their named assertions in debug and release. The reconciled 12,001-record source ledger has zero open runtime, 77 open driver and 7,473 open tooling records. [Admin evidence and decision pairs](decisions/admin-dispatch-current.md#linux-metadata-and-final-sync-failures)

Linking a static arm64 musl executable exposed an unresolved libc wrapper for `renameat2`. At `2b1ac51` the Linux adapter calls the kernel with the same directory descriptors and `RENAME_EXCHANGE` flag. In Docker Linux arm64, the missing-partner and successful inode-swap test and the retained-metadata compaction test passed on GNU and musl in debug and release. Inverting the syscall result failed the missing-partner assertion in all four builds. The musl results cover Rust executables. The manual Linux exchange profile runs x86-64 GNU and musl compaction and the i686 musl CLI length check. [Arm64 restored evidence checksum](decisions/linux-exchange-2b1ac51.sha256) · [Hosted x86 qualification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48886127773)

### Complete worker replies before recording a power-cut receipt

At `ffc76f0`, the external controller requires a line terminator on a worker reply. Before the fix a pipe that closed immediately after the last identity or receipt byte could supply an apparently complete reply. A subprocess regression sends a complete READY line and the expected ACK text, then exits before writing its newline. The controller now reports a truncated reply. The external ledger ends at SEND 1, so recovery must still allow either outcome for that step.

The parser accepts LF and CRLF and preserves other trailing characters for the controller’s exact message comparison. Tests distinguish clean EOF, truncated text and a failed UTF-8 read. All 10 unit tests and six integration tests passed on macOS arm64 and Docker Linux arm64 in debug and release. Three substitutions failed their named test in each of those four lanes. The R1 source inventory reconciled 12,002 decisions with zero open runtime, 75 open driver and 7,473 open tooling records. [Restored evidence checksum](decisions/power-cut-reply-ffc76f0.sha256)

The hosted Linux job at `ea887c4` also passed. Each of the four x86-64 GNU/musl and debug/release combinations passed the atomic exchange test and all 16 compaction integration tests. The i686 musl executable rejected the 4,294,967,296-byte sparse input before publication. [Native Linux job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48886127773/job/150340301956)

### Which worker replies reach the external ledger

At `39f82c5`, a scripted child process sent nine combinations of replies, cut phases and exit statuses to the real controller. A wrong revision, a boundary in the ACK phase, an ACK in the boundary phase, and the wrong flush boundary all left the ledger at SEND. An exact ACK was recorded before the controller reported a failed complete worker. At an intentional cut, the controller accepted the worker disconnecting with a nonzero exit status after the correct receipt and marker. An extra message after a valid boundary made the trial fail and preserved its recorded CUT marker.

All 17 harness tests passed in debug and release on macOS arm64 and Docker Linux arm64. All seven source substitutions failed the named controller regression in each build (28 detections). The source inventory covers both conditions of the final worker status decision independently. It reports zero open runtime records, 68 open driver records and 7,473 open tooling records. [Restored evidence checksum](decisions/power-controller-39f82c5.sha256) · [Native Windows harness run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48887686823/job/150345736330)

### Controller admission and exclusive ledger creation

At `a8a25ca` the controller rejected zero steps, 4,097 steps, an empty worker command and an unknown cut phase before creating any ledger. Both accepted endpoints (1 and 4,096 steps) reached process creation. A missing executable returned `NotFound` with only the synced header on disk. An existing ledger returned `AlreadyExists` and retained its original contents. Six source substitutions failed the named test in macOS and Docker Linux debug and release (24 detections). The reconciled ledger has zero open runtime, 63 open driver and 7,473 open tooling records. [Restored evidence checksum](decisions/power-admission-a8a25ca.sha256)

The first Windows controller run found that PowerShell treated the fixture’s lone dash argument as an invalid parameter and exited before READY. At `a5b4031` the fixture passes the literal word `none`. All 18 controller, ledger, barrier and recovery harness tests passed again in both profiles on macOS and Docker Linux. [Original Windows failure](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48887686823/job/150345736330) · [Native Windows rerun](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48888044939/job/150346993170)

The native Windows MSVC release rerun passed all 11 unit tests and six integration tests at `a5b4031`, including admission and all nine scripted-worker scenarios. The Unix-only partial-ACK subprocess test ran in the macOS and Linux lanes. [Windows test output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48888044939/job/150346993170)

### Truncated worker requests

Closing the controller pipe after writing the bytes of `1 complete` without a newline previously let the worker commit revision 3 and emit its ACK. At `97ff0b0` the worker checks the request terminator before arming a cut or starting an edit. A clean disconnect between requests exits successfully. Unterminated requests, invalid UTF-8, a missing separator, a nonnumeric sequence, an out-of-order request and an invalid phase return errors. Each negative case leaves the reopened database at revision 2 without a current payload. A complete CRLF request commits revision 3 exactly once. Restarting a worker against that used trial refuses it before READY.

The complete harness passed all 19 tests in macOS and Docker Linux arm64 debug and release. The four builds detected all 40 substitutions across nine new worker and response controls and the existing terminator control. The reconciled source ledger has zero open runtime, 57 open driver and 7,473 open tooling records across 12,005 decisions. [Restored evidence checksum](decisions/power-worker-input-97ff0b0.sha256) · [Windows worker run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48888986990/job/150350265928)

The Windows MSVC release job at `97ff0b0` passed all 11 unit tests and seven integration tests, including the new worker input and reopen checks. [Native test output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48888986990/job/150350265928)

### Worker admission requires the initial trial state

A revision-2 file containing both the unsigned seed and a preexisting current payload previously elicited READY. At `f2678c6` the worker requires the seed to be the sole row in the trial collection. The regression varies row count at fixed revision, then varies revision while retaining just one seed row. It checks missing and truncated files, an absent collection, a missing seed, and a byte-valued seed. Every refusal leaves stdout empty. Reopen verifies each valid file at its original revision and the database bytes remain identical. A fresh trial emits READY and closes cleanly at EOF.

All 20 tests passed on macOS and Docker Linux arm64 in debug and release. Seven mutations failed the named worker regression in all four builds (28 detections). The reconciled inventory has 12,007 decisions, with zero open runtime, 53 open driver and 7,473 open tooling records. [Restored evidence checksum](decisions/power-worker-trial-f2678c6.sha256) · [Native Windows run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48889645814)

Windows MSVC release at `f2678c6` also passed the worker admission regression and all 19 applicable harness tests (11 unit and eight integration). [Windows job output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48889645814/job/150352533788)

### Failure while recording external acknowledgment evidence

At `8fcecf5`, Linux arm64 and native x86-64 both exercised all ten writes and five syncs for a one-step acknowledgment cut in debug and release. Each injected EIO stopped the controller before CUT_READY, and a failed SEND write or sync prevented command delivery. On each interrupted newline the verifier rejected the truncated ledger. After a failed sync the tested bytes were visible, with durability unresolved. The Linux manual and full qualification profiles now repeat the check. Eight error remappings were detected in both arm64 builds. The R1 inventory has zero open runtime, 45 open driver and 7,473 open tooling records. [Decision rows and evidence](decisions/power-ledger-io.md) · [Hosted Linux job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48890167224/job/150354330487)

### Controller identity and lost worker connections

At `25b5202`, a worker that disconnected before READY, supplied a different seed or reported an unknown storage mode left only the controller’s ledger header. A write-through worker that acknowledged the first command and disconnected after receiving the second left ACK 1 followed by SEND 2. It produced neither a second receipt nor a cut marker. In the successful control the child checked that the first request was complete and only the second requested the cut. The ledger ended with ACK 2 and CUT 2, and the controller printed CUT_READY.

All 21 standard harness tests passed in both profiles on macOS and Docker Linux arm64. The separate Linux strace test also passed all 15 write and sync failure cases per profile. Seven identity, scheduling and read-error mutations failed the named regression in every build (28 detections). The inventory has zero open runtime, 40 open driver and 7,473 open tooling records. [Restored evidence checksum](decisions/power-identity-25b5202.sha256)

Windows MSVC release at the same source passed all 20 applicable tests, including the identity and disconnect regression with a PowerShell child. [Windows job output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48891061200/job/150357433053)

### Retained-root selection after full verification

At `148cbf8`, refusing allocation during read-only bookmark listing returned `OutOfMemory`. Retrying returned the expected ID. Opening that listed ID required zero selected-allocator requests and zero storage operations, even with both failure mechanisms armed. The first retained value read reported the injected `Io`. After clearing it, the historical and current values matched their independent expectations. The disk image remained byte-identical and reopened at revisions 2 and 4.

The verifier’s listing error is delegated to the tested read-only API. The successful exact-ID check under the same immutable lease accounts for the subsequent lookup invariant. All 33 standard retention and harness tests passed on macOS and Docker Linux in debug and release, and the four builds caught all 12 mutation outcomes. The R1 inventory has zero open runtime, 38 open driver and 7,473 open tooling records. [Decision rows and restored evidence](decisions/verifier-bookmarks.md)

### Native CLI paths and command admission

Before `6bc0e79`, collecting Unicode arguments could panic before dispatch on a native path. The power-cut executable now passes database paths, ledger paths and child arguments in their native representation. Only numeric and phase arguments require UTF-8. Unknown commands, overflowing or malformed numbers, and malformed text fail before file creation. The largest unsigned seed round-tripped through init, worker, drive and verify.

On Linux/ext4, a database and ledger with non-UTF-8 filenames completed a full trial, including forwarding the database path to the child worker. macOS/APFS reported a normal file I/O error for the rejected name. Both Unix hosts passed an opaque byte argument intact to a child. All 23 standard harness tests passed in debug and release on both hosts. Each of the four builds detected all 12 dispatch and conversion mutations. Linux also passed the 15 ledger syscall injections in both profiles. The reconciled inventory records zero open runtime, 30 open driver and 7,473 open tooling decisions across 12,011 records. [Restored evidence checksum](decisions/power-cli-6bc0e79.sha256)

Native Windows MSVC release passed the 21 applicable harness tests, including rejection of unpaired UTF-16 in numeric and phase arguments and the maximum-seed command round trip. [Windows test output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48892512177/job/150362475197)

### Two worker cycles and failed publication flushes

At `d83e59d`, the controller and worker completed two edit/retain/overwrite/release cycles. Each of the eight independently reopened files passed the full graph check. The test compared exact external receipts, the seed, sequence keys, captured revisions, bookmark IDs and full 32 KiB payload fingerprints. Fixed fingerprints derived independently from the worker caught a changed generator even when the worker and verifier shared the change. All 24 standard tests passed in macOS and Linux arm64 debug and release. Each build caught all six mutations. Windows MSVC release passed all 22 applicable tests. [Restored cycle evidence](decisions/power-worker-cycles-d83e59d.sha256) · [Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48892997370/job/150364158387)

At `90bd6e7`, Linux replayed a one-shot EIO at each of the three fsyncs in each command of the first cycle. The trace distinguished database-open syncs from publication by observing READY and the subsequent receipts. A first-flush failure returned `Io` and reopened the prior revision. A second- or third-flush failure returned `OutcomeUnknown` and the next revision was visible on reopen in the same running kernel. Every case preserved earlier receipts, suppressed the in-flight ACK and passed the ledger verifier. Failure while retaining or releasing also checked the exact recovered bookmark set. Debug and release on arm64 detected each of six error remappings. [Decision rows and restored flush evidence](decisions/power-ledger-io.md#native-worker-publication-errors)

The native x86-64 Linux run also passed all 12 worker failure points and all 15 external-ledger failures in debug and release. The reconciled inventory has zero open runtime, 22 open driver and 7,473 open tooling records. [Hosted Linux output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48893206179/job/150364892361)

### Interrupted trial initialization at c6f69f7

On Linux arm64, debug and release injected EIO at each of the eleven flushes in trial initialization. Three failures produced an unreadable image. The other eight reopened at the expected revision with the expected witness, collection contents and zero bookmarks. Both profiles caught all six changes to the command's error reporting. These runs exercise process exit and immediate reopen in the same kernel. The reconciled inventory has zero open runtime, 19 open driver and 7,473 open tooling records. [Decision rows and restored evidence](decisions/power-ledger-io.md#trial-initialization)

Hosted x86-64 Linux also passed all eleven initialization failures in debug and release. [Hosted qualification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48893934756/job/150367460248)

### Loss of the worker request pipe at 3f67e6b

The controller preserves the first receipt and the second SEND if the worker closes its request pipe between commands. All 25 standard harness tests passed on macOS and Docker Linux arm64 in debug and release. Each build detected a controller that discarded the write error. Inspection of Rust 1.100.0 established that flushing the unbuffered ChildStdin always returns success. The source ledger has zero runtime, 17 driver and 7,473 tooling records open. [Decision rows and restored evidence](decisions/power-ledger-io.md#worker-closes-its-request-pipe)

### Native administrative dispatch on the current source

At 7262b10 the process tests selected every administrative command arm across the three supported operating systems. macOS and Linux arm64 passed seven applicable cases per profile, including in-place compaction. Windows MSVC x64 passed four cases per profile, including refusal of in-place migration and compaction. The fixture survived backup, restore, salvage, migration to a new file, and both logical round trips. Windows compact and an unknown command used the same valid database and both preserved its exact bytes. A follow-up workflow at 9241e69 froze that source and forced each Windows compact guard outcome independently. All four debug/release substitutions failed the intended diagnostic assertion. All remaining 15 driver gaps belong to the power-cut harness. [Reconciled decisions](decisions/admin-dispatch-current.md#current-dispatch-across-native-platforms) · [Restored evidence checksum](decisions/admin-native-7262b10.sha256) · [Native Windows qualification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48895182777/job/150371726125)

### Controller cleanup after a terminal cut or worker failure

At 885310e, malformed bytes after a valid ACK or boundary made the controller report InvalidData while preserving CUT_READY and the exact terminal ledger. Linux traced the worker PID through normal exit, kill and reap after a wrong reply, and a failed wait after a correct receipt. All 25 standard tests passed in macOS and Linux arm64 debug and release. The malformed-input control failed in all four builds. The three cleanup and wait mutations failed their intended assertions in both Linux builds. Windows MSVC release passed all 22 applicable tests. Native x86-64 Linux passed the three PID and wait checks in both profiles. [Windows output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48895735936/job/150373647992) · [Linux output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48895731669/job/150374217883)

Two additional decisions have infeasible alternatives under the pinned snapshot and iterator implementations. The reconciled source ledger has zero open runtime, ten open driver and 7,473 open tooling records. A separate Linux probe against /dev/full found that writing READY or CUT_READY can panic before the explicit flush. In the latter case the ledger and reopened database still verified step 1. Fallible protocol output and its regression remain open. [Decision evidence](decisions/power-ledger-io.md#worker-cleanup-after-a-protocol-error)

### Fallible power-cut output at 512419f

The worker, controller, boundary hook and verifier now return output errors. A scripted writer checked every possible prefix of a receipt up to its terminating newline, the flush after a complete line and the original error when either operation failed. Real closed pipes tested READY, ACK, boundary, CUT_READY and the final verification report. The worker reopened at revision 2 after a failed READY or before-first-flush report. A failed ACK or after-third-flush report reopened at revision 3. A failed controller marker after retaining a snapshot left both receipts and the CUT line in the independent ledger. The recovered database verified against that ledger. On Linux, directing output to /dev/full returned StorageFull and exit 1 in both profiles.

All 27 standard harness tests and eight named output mutation controls passed their respective baselines and detection checks in debug and release on macOS and Docker Linux arm64. Windows MSVC release passed all 24 applicable tests. Linux arm64 and hosted x86-64 additionally passed the four syscall-failure suites in both profiles. The source ledger covers 12,016 decisions with zero open runtime records, seven open driver records and 7,473 open tooling records. [Restored evidence checksum](decisions/power-output-512419f.sha256) · [Windows tests](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48896703411/job/150376980219) · [Linux tests](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48896849345/job/150377491327)

### Allocation failure while staging trial records

At 1cf1905, the selected allocator refused every remaining request after each possible allowance while staging a trial seed (four requests) and a worker overwrite (twelve requests). Each refusal returned OutOfMemory and preserved the original revision and every file byte. The overwrite fixture included an existing sequence key and retained snapshot. After reopen, retry advanced exactly one revision while the retained snapshot kept the earlier payload and excluded the retry key. The first Windows test tried to read the file through a second handle while the writer held its exclusive lease. The corrected test uses a fresh writer for each allowance and closes it before reading the bytes on all platforms.

All 28 standard harness tests passed in debug and release on macOS and Docker Linux arm64. Six substitutions changed the error from value creation or transaction insertion. Each failed the intended status assertion in all four builds. Both Linux builds also passed all four syscall fault suites. Native Windows MSVC release passed all 25 applicable tests, including the full allocation sweep. The reconciled ledger covers 12,018 decisions with zero open runtime, three open driver and 7,473 open tooling records. The three driver records track failure propagation from seed preparation, edit preparation and the three-flush check at their callers. [Restored evidence checksum](decisions/power-staging-1cf1905.sha256) · [Native Windows results](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48897945727/job/150381266847)

### Worker errors and receipts at 3a4c97c

With a zero-write transaction limit, trial initialization returned Limit and reopened at revision 1 with an empty collection. With a one-write limit, the worker could stage the sequence key but could not stage the payload. It returned Limit, emitted only READY and reopened at the seeded revision 2. A separate run committed through the native file adapter while bypassing the harness's flush observer. The edit reopened at revision 3, yet the worker withheld its receipt and stopped before processing the retain request. With observation enabled, both commands completed, the ledger protocol produced two exact receipts, and revision 4 reopened with the correct retained payload.

All 30 standard tests passed on macOS and Docker Linux arm64 in debug and release. All four Linux syscall suites passed in both profiles. Windows MSVC release passed all 27 applicable tests. Each of the four local builds detected all five substitutions covering seed and edit errors, flush-count enforcement, and the two worker output paths. [Restored evidence checksum](decisions/power-receipt-3a4c97c.sha256) · [Windows test output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48898460883/job/150383034695)

The 12,018-record source inventory now has no individual gaps in the runtime or driver scopes. Of the 7,473 open tooling records, 5,375 belong to xtask, 508 to the fuzz support library and 429 to the decision inventory tool. Reconciliation includes delegated and invariant dispositions. Compiler-wide MC/DC and final candidate qualification remain open.

### Mutation verdict streams at 0afecc9

A fixture that emitted a successful baseline summary only on stderr qualified on the parent revision. A second fixture qualified a mutation whose failure summary appeared only on stderr. The runner now requires libtest's verdict on stdout and checks the selected test name for exact selections. Stderr still participates in the empty-selection veto. The Windows runner also requires Cargo's executable record and the expected assertion on stdout.

On macOS and Docker Linux arm64, both misleading fixtures now fail and the stdout control passes. With real Cargo, both hosts caught the simulator mask mutation. The 23 mutation-runner tests passed in debug and release on each host. All ten substitutions failed their specified test in each of the four builds. Reconciliation covers 12,020 records, with zero runtime or driver gaps and 7,469 open tooling records.

An independent replay verified the artifact digest and source revision for 99 available Unix shards from PR #113. Across 11,872 baselines and 12,485 mutations it checked stdout summaries, exact selections where applicable, stream lengths, process status and cleanup. All passed. This audit covers the downloaded shards on the recorded head. Later retries require their own evidence. [Audited workflow](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48750390221)

Native Windows MSVC passed the mutation-runner unit tests and both logical-publication controls in debug and release. All eight baseline and mutant runs had matching stdout and stderr digests. Each mutant emitted its expected assertion on stdout. The hosted revision differed from 0afecc9 only in its dispatch workflow. Restoring the archive reproduced all 468 files and the independent shard and Windows checks. [Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48899511215/job/150386613085) · [Evidence checksum](decisions/mutation-verdict-0afecc9.sha256)

A second replay compared every recorded Cargo argument vector with its case and checked the outer libtest record for every selected test. The run count, unique test names, outcomes and final pass/fail/ignored counts agreed in all 24,357 invocations. A failing test that prints its subprocess's libtest output contributes one outer test. Both reports remain available in the original stdout. Filtered library selections matched the requested name substring on every outer test. For whole-target selections, the evidence establishes which tests in the target failed. [Selection replay checksum](decisions/mutation-selection-replay-0afecc9.sha256)

| Selection | Baselines | Mutations |
| --- | ---: | ---: |
| Exact test | 9,069 | 9,638 |
| Filtered library tests | 2,747 | 2,788 |
| Whole target | 56 | 59 |

To repeat this check, extract the selection replay over the restored mutation-verdict archive and run `python3 check-selections.py .`. Its output must match `selection-counts.json`.

### Local evidence custody at 5284978

The [archive inventory](decisions/local-proof-inventory-5284978.sha256) covers 171 payloads totaling 3,861,022,478 bytes. It includes all 108 entries from the previous drill and 63 newer payloads totaling 539,096,780 bytes. Each expected digest came from a previously tracked checksum. macOS and a network-isolated Linux arm64 container each read all 171 files from the same local storage and matched every digest. A separate pass decompressed the newer tar payloads and checked the ZIP members. To verify a copied directory, run `shasum -a 256 -c /path/to/local-proof-inventory-5284978.sha256` inside it.

The NAS mount was unavailable during this drill. Recovery from loss of the local drive still requires a copy on independent storage and a checksum verification from that copy.

### Full-width durable history comparison at 1277b6b

The [matched SQLite workload](sqlite-baseline.md#full-width-edits-at-100-offered-writes-per-second) replaced every key on every write and verified the current and 64 retained views on macOS and Docker Linux. At 100 offered writes/s, Weekend DB response p99 was 792 ms on macOS and 8.53 ms on Docker Linux. The macOS queue accounted for 771 ms at p99. These burst measurements leave sustained service rates and intended-hardware acceptance open.

Two instrumented macOS repeats [timed all three barriers](sqlite-baseline.md#time-inside-macos-durability-barriers) in every edit and bookmark publication. Full sync calls accounted for 77–79% of request service time. Both unmodified control runs also exceeded the 10 ms arrival interval. The existing three-barrier protocol was used in all four runs.

The [full-width memory runs](sqlite-baseline.md#peak-resident-memory-with-one-or-64-retained-views) measured lifetime peak RSS with the same writes and either one or 64 retained views. Weekend DB peaked at 19.84 MiB on macOS and 13.39 MiB on Docker Linux with all 64 views. With one view its highest measurements were 7.17 and 5.79 MiB respectively. The figures include the verification and maintenance workload.

### Full all-feature workspace at 64eb8ef

Both debug and release passed the complete Cargo workspace selection on macOS arm64 and Docker Linux arm64 with Rust 1.100.0. Each macOS profile passed 1,395 tests and ignored 21. Each Linux profile passed 1,442 tests and ignored 28. All four commands exited successfully and each produced 73 libtest summaries. The tests include the accumulated publication, power-cut harness and mutation-runner changes in the local PR #114 batch. The ignored cases retain their individual qualification requirements.

The macOS fixture used the exact source tree in a scratch Git commit. Docker Linux used the original detached commit with source and runtime temporary files on ext4 and compilation output on tmpfs. Fresh extraction reproduced all four counts. [Frozen source and workspace transcripts](decisions/workspace-64eb8ef.sha256)

Three of the 28 ignored Linux cases ran separately in both debug and release at the same source. On a dedicated 2 MiB tmpfs, import reached ENOSPC after writing the file header, with neither root slot populated. The destination was absent. After freeing space, retry and export reproduced the golden logical stream byte for byte.

Two dedicated 8 MiB mounts exercised the follower and writer journal. Text and JSON follower clients each lost confirmation once after staging 151,552 of 307,200 bytes and once after staging all bytes before selection. The primary had committed revision 5. The follower reopened at 4, then acknowledged 5 after space was freed, kept bookmark 1 at revision 2 and returned the same receipt on replay. Journal staging failure reopened journal 2 with server 3. Failure recording the remote receipt reopened journal 3 with server 4. Retry converged on journal 4 and server 4. All six exact invocations passed and left their dedicated mounts empty. [Full-disk evidence and replay](decisions/enospc-workspace-64eb8ef.sha256)

The separately mounted device-identity fixture also passed in both profiles on both platforms at 64eb8ef. Two read-only HFS+ images assigned inode 18 to their witness files on macOS. Two independent tmpfs mounts assigned inode 2 on Linux. Each path accepted its own descriptor. Swapping descriptors returned Busy for the writer lease and Invalid for the maintenance check, in both directions. Both macOS images were detached after the test. [Device-pair transcripts and fixtures](decisions/device-workspace-64eb8ef.sha256)

The authenticated replica-progress scenario at 64eb8ef passed on macOS and Docker Linux arm64 with debug and release test controllers. Both profiles used the same optimized CLI, external observer and fixture within each platform. After the relay discarded the TLS reply, a fresh connection confirmed revision 3 with the original capture digest. With the primary at 4, two scheduled polls still reported follower revision 3. After installation, a stale revision-3 capture was correctly distinguished from the follower's durable revision 4 and its different digest. Disconnecting the observer preserved 4 as the last confirmed revision. Both the source and the selected follower file passed the final fixture checks. All four reports recorded successful credential cleanup. Fresh extraction verified the recorded artifact hashes for each report. [Authenticated observation transcripts](decisions/replica-progress-64eb8ef.sha256)

The release capacity workloads at 64eb8ef verified all 10,000 bookmarks sharing one revision and all 20,000 distinct retained revisions after reopening both the original and compacted databases. On macOS/APFS and Docker Linux/ext4, one further key edit appended 16,384 bytes in every case, including the zero-bookmark control. The distinct-history copy was 248,446,976 bytes. Compaction peaked at 40,257,764 charged bytes on macOS and 40,257,748 on Linux, within the 64 MiB budget. The distinct-history workload took 320.94 s on macOS and 100.68 s on Linux. The distinct edit-and-retain phase recorded 120,000 syncs across 40,000 publications. Each compacted destination recorded three syncs.

The separate expanded logical workload reproduced all 73,561,800 stream bytes and 17,640 nodes on both platforms. The restored head contained 140 keys and the retained view was empty. Reducing the stream limit, node limit or destination file capacity independently returned Limit with no destination present. This logical workload uses the larger memory allowance documented in the capacity protocol. [Release capacity transcripts and replay](decisions/history-and-logical-64eb8ef.sha256)

Six opt-in syscall failure tests passed on Docker Linux arm64 in debug and release at 64eb8ef. For each of four worker publications, failure at the first flush reopened the previous revision. Failures at the second and third returned OutcomeUnknown and reopened the next revision in this kernel fault simulation. The worker withheld its acknowledgment in all 12 cases. Reopened revisions 4 and 5 retained bookmark 1. Revision 6 reflected its release. Independent transcript replay also checked all 11 initialization outcomes and the exact visible byte prefixes after each of 15 ledger failures. Separate tests covered child cleanup and wait failure, entropy failure before import staging, import metadata failure and export sync failure. [Traced test results and replay](decisions/syscall-replay-64eb8ef.sha256)

The two opt-in release coordinator workloads at 64eb8ef each alternated two writer slots for 1,152 commits on macOS and Docker Linux. Both reached revision 1,155 after nine maintenance cycles. In the journal workload, each cycle restored the coordinator and both writer journals, compared their persisted receipts and resumed each slot twice. All three files remained byte-identical across duplicate resumes. Journal write p50/p95/p99 was 39.76/44.63/46.03 ms on macOS and 4.61/9.58/10.80 ms on Docker Linux. The nine measured cutovers ranged from 137.11 to 187.27 ms on macOS and 10.10 to 22.33 ms on Linux. These are local single-host measurements for this scheduled workload. [Coordinator restore results and replay](decisions/coordinator-restore-64eb8ef.sha256)

### Offline dependency inputs at 7f604ef

Eleven of the fourteen lockfiles changed since ced9fd6. Across the full set, the same 141 registry package names, versions, sources and checksums were selected. On macOS, all 141 compressed Cargo archives matched their lockfile digests. Every one of the 6,678 regular files supplied by those archives matched the corresponding extracted cache file byte for byte. The extracted cache also contained Cargo's 141 completion markers and 12 LLVM raw-profile files.

The Docker Linux cache lacked pin-project-lite 0.2.19. A network-isolated Linux restore used the verified archive bundle for all 141 packages, including that version. It reproduced all 6,678 files in a fresh directory with no extra files. Appending one byte to a compressed archive and, separately, to an extracted Cargo.toml each caused the check to fail on the changed path. Restoring both reproduced the original result. This verifies dependency input integrity for this revision. Advisory freshness, delivered-package notice review and release approvals remain separate gates. [Restore bundle checksum](decisions/locked-inputs-7f604ef.sha256)

Restoring the missing crate alone exposed a second Linux cache issue. Its local Cargo index stopped at pin-project-lite 0.2.17. A separate locked fetch refreshed that index before an offline rerun in a fresh network-isolated container. Reading back the Linux cache then verified all 141 archives and all 6,457 packaged files in its 138 extracted versions.

At workspace source 64eb8ef, the bounded Loom models for shared destruction, budget accounting and C handle reservations passed on both macOS and Docker Linux arm64. On each platform all five deliberately broken variants exited 101 with the intended assertion on stderr. These exercise shared release visibility, reservation atomicity, failed-allocation rollback, budget admission and monotone peak reporting. The models use three threads, a two-preemption bound and a 1,000-branch bound. [Model runs, control failures and restored Linux cache report](decisions/loom-workspace-64eb8ef.sha256)

### Base native package and Rust source consumer at fb4545e

The consumer README now invokes the private Rust xtask. A clean base native package with the Rust source profile passed on macOS arm64 and Docker Linux arm64. Each manifest identified fb4545e and feature mask zero for the native library. Restoring the two archives and hashing every payload reproduced all 1,385 macOS and 1,389 Linux entries. The 1,343 copied Rust source entries matched byte for byte across platforms. The notice inventories agreed on versions, license declarations and notice contents for shared packages. The Linux inventories additionally included libc. These checks cover this base profile and do not close legal review or the release matrix.

Both restored native packages ran their C and C++ allocator consumers in fresh writable work directories. Each copied Rust source tree rebuilt its typed/CRDT consumer offline and passed the model, index update, committed conflict resolution, repeat sync and wire round trip. The Linux replay mounted only the read-only delivered package, cached toolchains and dependencies, and the replay script in a network-isolated container. An initial replay tried to create the C fixture database in the read-only package directory. Running it from a writable work directory, as the package command does, succeeded. [Private package archives and replay evidence](decisions/base-source-packages-fb4545e.sha256)

### Native fault runner at b80445d

The native fault example directs operators to `cargo xtask faults native`. On macOS the unsupported invocation printed that command on stderr and exited 1. Docker Linux arm64 ran the drill against pinned source b80445d on an 8 MiB tmpfs. Opening a protected directory reported EACCES. A write reported ENOSPC after three acknowledged commits. Reopen returned revision 3, and retry after freeing space committed revision 4. Backup, restore and compaction each encountered ENOSPC, preserved current and retained roots, and succeeded on a fresh retry. The runner verified container removal. A fresh extraction reproduced the source archive checksum and all seven command logs. The decision inventory reconciled all 12,020 rows without errors. [Evidence archive checksum](decisions/native-fault-command-b80445d.sha256)

### Hosted R1 campaign at 1b5bb9b

All 106 planned shards reconciled against the frozen selection across Linux, macOS and Windows in debug and release. The replay counted 12524 baseline executions and 13174 mutation executions. A fresh archive extraction reproduced the shard partition, selection counts and source audit across the original and retried artifacts. Source audit result: 106 shards match the 1165 frozen source files; 3322 unique source edits reproduced. This campaign qualifies the selected controls on this commit. [Workflow run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48750390221) · [Supplemental evidence checksum](decisions/r1-matrix-1b5bb9b.sha256)

### Locked dependencies and registry status at 6efaba1

On December 12, cargo-audit 0.22.2 checked all 14 tracked lockfiles against 1,641 advisories at [RustSec 9af89d8](https://github.com/RustSec/advisory-db/tree/9af89d8dc6de67777f9d58b78106c8add835ea2b). At 48d9c5a the workspace, decision inventory, replica progress fixture and SQLite comparison locks each contained the yanked 1.0.229 releases of serde, serde_core and serde_derive. All four audits exited 1 with warnings. The other ten passed. No scan reported a vulnerability.

Updating those three packages to 1.0.230 in the four affected locks and refreshing their decision inventory hashes made all 14 scans pass with warnings denied. Independently captured crates.io sparse index records matched the lock checksums for all 141 distinct registry packages before and after the change. Those records reproduced the three original yanks and zero yanks after the update. A fresh extraction replayed the registry check offline and reproduced the 14 updated advisory reports byte for byte using the archived scanner and database. To repeat on macOS arm64, extract the proof and run `bash replay.sh`. The registry snapshot reflects the capture date. Final distribution review and off-machine custody remain open. [Evidence checksum](decisions/registry-audit-6efaba1.sha256)

On macOS arm64 with Rust 1.100.0, the updated locks passed 263 xtask binary tests (three ignored) and 37 decision inventory tests. Reviewing the refreshed catalog on its tracked Git inputs reconciled 12,020 decisions with zero failures. The replica progress fixture reopened revisions 3 and 4 and verified retained revision 2 at each. The database workload used by the SQLite comparator completed eight commits, checked four retained snapshots, reopened three times, and verified backup, restore and compaction.

### Combined arm64 package attribution at be1ed4e

After the Serde update, the compressed registry archives for serde, serde_core and serde_derive matched their lockfile checksums at both 1.0.229 and 1.0.230. Each package kept its MIT OR Apache-2.0 declaration and its two license files byte for byte. Serde built as part of xtask. The compiler artifact inventories for the delivered combined native library and its private Rust consumer contained no Serde entries.

The following checks compared the delivered package manifests and notice bytes with their source manifests, checksummed crate archives, project licenses and Rust 1.100.0 sysroot. Each count excludes the standard library notice, checked separately in both inventories per package.

| Combined package | Delivered file hashes | Native package notices | Private Rust consumer notices |
| --- | ---: | ---: | ---: |
| macOS arm64 | 1,420 | 33 across 16 packages | 24 across 8 packages |
| Docker Linux arm64 | 1,422 | 33 across 16 packages | 26 across 9 packages |
| macOS arm64 with Odin and isolated Rust consumer | 1,426 | 33 across 16 packages | 24 across 8 packages |

All three packages qualified relocation with feature mask 3. The Linux package built in a network-disabled container after fetching the three updated crates. The third package also ran the maintained isolated Rust consumer check and the relocated Odin consumer. Its Odin license matched the compiler checkout at a22aa19. A fresh extraction reproduced all three reports. Changing the independent Odin license reference caused the comparison to fail, and restoring its bytes reproduced the recorded report. Repeat with `python3 compare.py . mac`, `linux` and `isolated` in the extracted archive. Final-candidate evidence across the full release matrix, owner approval and off-machine custody remain open. [Package evidence checksum](decisions/combined-notices-be1ed4e.sha256)

### Registry checksum validation in the notice collector

The collector previously classified a registry dependency with a six-character lockfile checksum as complete. At 31f80c9 a registry checksum must contain 64 hexadecimal digits. The collector reports the affected package for review when the checksum is malformed. Short hexadecimal text, 65 hexadecimal digits and 64 nonhexadecimal characters all leave attribution incomplete. A combined macOS arm64 private package with valid locks passed relocation and the native and Rust-source attribution checks.

At 13b5692 the named length and digit controls each removed one condition. On macOS and Docker Linux arm64, in both debug and release, the shared baseline passed and each control reached the assertion that the malformed record must leave attribution incomplete. Restoring the evidence archive reproduced all four baselines and eight expected failures. The ledger now reconciles 12,021 decisions with 7,469 tooling gaps and zero runtime or driver gaps. Compiler-level MC/DC remains open. [Exact source and replay evidence](decisions/notice-checksum-13b5692.sha256)

### Empty attribution files at 61ac0f1

A private package could report complete attribution with an empty declared license and an empty standard-library notice. The collector now flags each empty named or explicitly declared notice, even when a second license contains text. An empty bookkeeping file inside a license directory contributes no notice and produces no issue of its own. The standard-library and Odin profiles also require nonempty files.

On macOS, an Odin compiler wrapper reported a fixture root and delegated builds to the installed compiler. The relocated Odin consumer passed with both an empty fixture license and the original license bytes. The empty license produced one review item and made the package ineligible. Restoring the license cleared the review item, reproduced the compiler license bytes in the package and made it eligible.

The named and declared path conditions each had an independent mutation control. All four baselines and eight expected failures reached the intended assertions across debug and release on macOS and Docker Linux arm64. The first Linux attempt on a host bind mount stopped during dependency compilation with rustc SIGBUS. The accepted run placed its builds on the Docker ext4 volume. A fresh extraction verified both package inventories, both eligibility outcomes and all four mutation reports. The ledger reconciles 12,025 source decisions with 7,472 remaining tooling gaps. [Replay evidence checksum](decisions/empty-notice-61ac0f1.sha256)

### Five compatibility profiles at ee8a2f0

The candidate passed storage, snapshot transfer, typed migration, authenticated snapshot CLI and Study CLI compatibility against the five historical endpoints pinned by the release workflow on macOS and Docker Linux arm64. Both storage readers reopened current revision 4 and retained revision 2, and preserved the rejected image bytes. Both transfer directions confirmed follower revision 4 with retained revision 2 after the primary reached 5. The wrong-pin CLI case left the follower at 3 after local capture reached 4. Interrupted typed migration preserved the precommit bytes; the historical writer preserved unknown fields after migration and recovered its old indexes from backup.

The Study peers converged to the same record and preserved both bookmarks. Each peer kept its final revision through repeated sync and restart: 8 on macOS and 9 on Linux. The replay compared each peer's pre-restart and post-restart states directly. Linux's first Study attempt used a Rust installation without Clippy. Rerunning offline with the populated 1.100.0 toolchain passed, including strict Clippy. A fresh extraction verified the ten runs, endpoint archive identities, original lockfiles, compiled binaries and 169 command receipts per host. These are current-to-historical fixture checks; the project still has no deployed predecessor. [Reproduction and replay evidence](decisions/compatibility-ee8a2f0.sha256)

### Linux exchange observation at 492818e

PR #114's Linux quota job passed the commit, data, slot, witness and file-metadata barriers. At the directory-exchange barrier, the fixture completed compaction before the controller received its ready message. The direct kernel call introduced for musl bypassed the glibc function observed by the writeback gate. The GNU build once again uses the glibc renameat2 wrapper; other Linux libc builds retain the direct system call. Both request RENAME_EXCHANGE with the same two held directory descriptors. The durability barriers and error handling are unchanged. [Original CI failure](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48915889401/job/150442851433)

Running the same production writeback gate on Docker Linux arm64 reproduced the missing exchange event before the fix. After the fix it identified the newly created scratch inode by name, checked the exchanged inode pair and allowed compaction to finish. The observer run reopened current revision 3 and retained revision 2. It exercised an armed observer with healthy media. The privileged hosted job supplies the device-mapper I/O failure. On GNU and musl, in debug and release, the missing-partner and successful-swap test and all 16 compaction tests passed. Inverting the exchange result failed the missing-partner test in all four builds. The refreshed decision catalog has zero runtime and driver gaps. [Source, observer comparison and four-lane evidence](decisions/exchange-observer-492818e.sha256)

### Offline compaction through the delivered C ABI at 2934558

The packaged C11 and C++17 consumers now call `wdb_file_compact` on the allocator fixture. On macOS and Linux an open database produced BUSY and reset both byte counts to zero. After close, compaction succeeded, the reported lengths matched the pre- and post-compaction image lengths and the fixture shrank. A fresh paged open recovered value 23 at revision 4 and the retained value 17 at revision 2 using the original retention ID.

Both consumers passed before and after relocation on macOS and Docker Linux arm64. A separate execution from each extracted base package recorded the dynamic loader selecting the delivered library. The Linux library imports renameat2@GLIBC_2.28. A fresh proof extraction verified all 16 macOS and 18 Linux payload hashes. The initial macOS tar included AppleDouble metadata; rebuilding it without that metadata matched the manifest exactly. For Windows the same source checks UNSUPPORTED_PLATFORM and both zero output counts. C and C++ cross-compilation produced x64 COFF objects; native execution of this change is pending. [Delivered artifacts and loader receipts](decisions/c-compaction-2934558.sha256)

### Authenticated snapshot month at 546e4a0

The macOS/APFS primary and Docker Linux/ext4 follower completed 30 simulated days at the hosted source. They exchanged 31 snapshots (625,446,912 bytes) over 63 authenticated exchanges including 32 polls. On days 7, 14, 21 and 28 the sender recorded no shipment acknowledgment. Separate polls confirmed durable follower revisions 23, 44, 65 and 86, one behind the respective local commits. The follower reopened at revision 93 with all 31 retained views. Its selected 36,851,712-byte image matched the final export byte for byte.

Across the 30 daily 32-row commits, p50/p95/p99 latency was 20.023/23.997/48.708 ms. Across 31 captures, capture latency was 139.556/272.843/275.579 ms and the recorded poll latency was 1.175/1.773/5.534 ms. These are nearest-rank samples from this accelerated run with the primary on macOS. A fresh proof extraction verified 36 process receipts, 124 artifact hashes, the daily acknowledgment schedule and the final image. Deployment budgets and intended-hardware soak remain open. [Raw observations and replay evidence](decisions/snapshot-month-546e4a0.sha256)

The same binaries also ran with the Docker Linux/ext4 primary sending to the native macOS/APFS follower. The four lost shipment replies again reconciled at 23, 44, 65 and 86. The follower reopened revision 93 and all 31 retained views. Its selected image matched the final export byte for byte. On the Linux sender, p50/p95/p99 latency was 9.690/13.123/14.975 ms for the daily commit, 100.595/166.780/174.915 ms for capture and 2.273/3.592/10.241 ms for polling. A fresh archive extraction reproduced all 17 payload checksums and the selected-image comparison. [Linux-primary run and replay evidence](decisions/snapshot-linux-primary-546e4a0.sha256)

### Hosted Linux recovery and Windows CLI dependencies at 670cdc1

The [Linux quota job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48919236718/job/150454050363) passed all 14 reports, including the exchange-directory, replacement-file and both cleanup barriers. All writeback reports confirmed mapper removal. EDQUOT, data and slot failures reopened revision 3 before retry. The witness failure reopened 4 immediately. Every lane ended at 4 with retained revision 2. The 24 maintenance cases included block and inode quotas, inode exhaustion, namespace publication at exhaustion and real ext4 writeback errors.

The tested merge e9e5634 has the same tree as 670cdc1. A fresh extraction checked the hosted archive digest, 1,348 source files, fixture identities and 4,409 artifact hash entries. A macOS build from 670cdc1 reopened 12 advanced sources at 213 and 12 backups at 212. All 24 images matched the hosted digests and verified 64 retained roots each. [Replay archive checksum](decisions/linux-quota-670cdc1.sha256)

The [Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48919236718/job/150454050246) passed the packaged consumers and 20 trace cases covering 134 cells. Both frozen CLI upgrades stopped at the offline historical build because serde 1.0.229 was absent. The Windows workflow now fetches all three pinned CLI dependency sets using their original lockfiles. A fresh Cargo cache on macOS resolved all three Windows MSVC metadata graphs offline after prefetch. Native rerun pending.

### Windows upgrade rerun and full-width workload at e53fbd5

Both previously failing upgrade steps passed on [native Windows](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48995086678/job/150698255325). The tested merge e88269e had the same tree as e53fbd5. The snapshot CLI pair 315068f and 365daf6 confirmed receipts 3, 4 and 5 with retained revision 2. A rejected pin left the follower at 3 while local capture reached 4. The Study CLI pair fb80989 and 365daf6 passed the coordinated protocol upgrade. Fresh extraction checked both GitHub archive digests, all four original lockfile hashes, 197 indexed artifacts and cleanup for 90 command reports. [Windows evidence checksum](decisions/windows-upgrades-e53fbd5.sha256)

The [256-key packed workload](sqlite-baseline.md#full-width-256-key-edits-with-packed-pages-at-e53fbd5) measured one and 64 bookmarks against SQLite on macOS and Docker Linux. Packed pages completed all 128 transactions within the original 64 MiB file capacity. The default layout reached its limit during the first schedule. The recovered macOS file preserved every value at revision 63.

### Maintained packed-page comparison at c678ae3

The [SQLite comparison command](../tools/sqlite-baseline/README.md) now accepts `--packed-pages`. It checks the on-disk format of the compacted database, backup and restored image. Replacing each header in turn with format 2 failed the corresponding assertion. The default command produced format 2 on both hosts. All five controller tests passed in debug and release on macOS and Docker Linux arm64, along with strict Clippy. The ledger reconciled 12,031 decisions with 7,478 tooling gaps and zero runtime or driver gaps.

Clean checkouts on APFS and ext4 ran two rounds each of the 256-key workload with one and 64 bookmarks. The [restored proof](decisions/sqlite-xtask-c678ae3.sha256) verified six source archives, twelve worker hashes and 86 command receipts. A separate macOS reader checked the current values and all retained IDs, revisions and values in 24 packed images from both hosts. Each image kept its original hash. All eight response percentile sets reproduced from raw timings. The 64-bookmark p99 was 45.898 ms for packed pages and 55.874 ms for SQLite on macOS, and 12.395 and 26.226 ms respectively on Docker Linux. The shared host also ran builds, and the tails varied across repeats. Deployment service limits remain open.

### Retained workload budget at 48d3482

The comparison now admits up to 512 bookmarks while bounding the retained payload copied by the oracle at 64 MiB. The boundary tests cover an exact fit, excess payload and a partial final interval. Both hosts rejected an oversized request before creating output. All six controller and five SQLite worker tests passed in both profiles on macOS and Docker Linux. The [512-bookmark comparison](sqlite-baseline.md#512-retained-revisions-at-48d3482) reproduced all 24 database images and measured the latency and storage costs of pinning every edit. The source inventory reconciled 12,031 decisions and retained 7,478 tooling gaps.

### SQLite retained-version controls at 5bceed5

The [partial-update comparison](sqlite-baseline.md#partial-updates-and-version-identity-at-5bceed5) now rejects an incorrectly dated historical row even if every visible payload is unchanged. Two new controls detected all eight substitutions across macOS and Docker Linux in debug and release. Each platform completed the 511-edit, 256-bookmark comparison. The inventory reconciled 12,036 decisions, including the two new directed pairs. It reports 7,481 tooling gaps and zero runtime and driver gaps. The extra tooling records include error propagation while reading the row. Compiler-level coverage remains open.

### Windows package and failure replay at e53fbd5

The [native Windows x64 job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48995086678/job/150698255325) passed on merge e88269e, whose tree matched PR head e53fbd5. Independent replay verified the six GitHub archive digests and five package inventories. The production feature masks were 0 for base, 1 for replication, 2 for CRDT and 3 for both combined packages. The native combined DLL had SHA-256 `2c346777cd7edce011323947a4db6b6032b4256b5fa1254cd665049c6e6378d8`. The Rust 1.100.0 minimum-toolchain combined DLL had SHA-256 `92d718075fbf5d77138d1836b29821be088c17c1f9d124905a924267b486fdf4`.

The first DLL passed 20 C11 and C++17 cases. The second passed 30 cases including Odin. Each language ran the full 134-cell trace. All 25 successful executions matched their expected transcripts and the before/after receipts identified the same process, source and delivered DLL. The 25 rejected cases produced no database. The C and Odin publication fixtures both reopened revisions 4, 3, 4, 4, 3 and 3 for modes 0 through 5 respectively. Each finished at revision 4 with retained revision 2. On NTFS error 112 both fixtures reopened 3/2 at zero available bytes and retried to 4/2 after ballast removal. Both volume cleanup reports passed.

A [fresh archive extraction](decisions/windows-delivery-e53fbd5.sha256) repeated the checks against the retained package and trace bytes. This hosted runner result leaves intended-account acceptance and off-machine retention open.

### Workload decisions at c37bf43

The [forward replay and admission tables](sqlite-baseline.md#workload-decision-pairs-at-c37bf43) cover 22 source records across the controller and SQLite worker. All 88 mutation outcomes and 24 baselines passed replay across debug and release on macOS and Docker Linux. Replacing the macro-only admission expression with explicit dimensional, schedule and byte guards exposed 18 additional records. The reconciled inventory now has 12,054 decisions, 7,477 open tooling records and zero open runtime or driver records. Compiler MC/DC remains unmeasured.

### Independent source and coverage replay at 61d06ea

The [hosted reconciliation](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208/job/150710665470) passed. A fresh extraction of the [private replay archive](decisions/hosted-61d06ea.sha256) rebuilt the Git tree from 1,357 files and verified the GitHub digests of the review, plan and Linux library coverage artifacts. Run `sh restore.sh` in a new extraction to repeat the checks with Git and Python 3.10 or newer. The one-off audit is retained with the evidence.

All 12,054 decision IDs matched the source inventory. The audit checked the byte spans and hashes of decisions, conditions and 5,192 blind spots. It found a pair changing only the condition under review and the outcome for each of 1,853 conditions across 1,246 directed tables. The ledger also has 73 match-arm and 1,747 propagation controls. The 7,477 individual gaps are all in tooling. The plan assigns each eligible case once per profile across 29 Linux shards (3,712 cases), 29 macOS shards (3,651) and one Windows coordinator shard (32). These are selection and table checks. Execution evidence is separate.

The [Linux library coverage run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208) used merge 03e71d0 with the same tree as 61d06ea. All 12 command receipts matched the process reports and stream lengths. The test log records 375 passes and two ignores. Summing the 49 LLVM file summaries reproduced 25,722 of 27,104 lines (94.90%), 2,197 of 2,401 functions and 35,732 of 37,828 regions. The export contains zero branch and MC/DC counters. Compiler MC/DC remains unmeasured. Eight negative controls rejected an omitted record, altered span, missing pair, missing job, reversed selection, wrong parent, changed process exit and changed per-file line count. Off-machine custody remains open.

The same extraction verified the [native Windows logical publication controls](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208/job/150711344670). All 17 command receipts matched both output hashes. The eight retained executables matched their recorded digests. The four baselines passed. In both debug and release the missing-source substitution produced `Invalid` where the test required `Io`, and the missing-staging-parent substitution produced `Io` where the test required `Invalid`. Each failed only the named test with exit 101. All four source patches reproduced the recorded hashes.

### Packaged coordinator recovery at 61d06ea

The [Linux and Windows x64 jobs](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208) tested integration commit 03e71d0, which has the tree of 61d06ea. A [fresh archive extraction](decisions/coordinator-61d06ea.sha256) checked all four artifact digests, 1,439 Linux and 1,442 Windows package entries, all 1,357 source hashes, 40 command receipts and 16 retained binaries. Both combined packages used feature mask 3. Each host ran the original and downloaded package in debug and release for 32 schedules across the two hosts.

An unprivileged, network-isolated Ubuntu 24.04 x86-64 container under Docker on arm64 reran all four downloaded Linux driver/coordinator pairs on tmpfs. SHA-256 matched before and after execution. For each pair, forwarding or withholding the first request followed by another lost reply recovered revision 5, value 42 and sequence 1 at prefix 0, and revision 6, value 99 and sequence 2 at prefix 1. All 16 schedules preserved both retained roots and the originals and reported stable local replay. Forty altered transcripts failed the independent check. The tmpfs rerun establishes repeatable recovery behavior only. Device durability and deployment account qualification remain separate.

In a fresh extraction, run `sh restore-coord.sh` to verify the source, packages and transcripts. To repeat the Linux execution, run `python3 coordinator.py --extract` then `sh rerun.sh` with the recorded amd64 image available. The private archive contains the original executable bytes and the standalone replay scripts.

### Combined x64 attribution at 61d06ea

The [combined package proof](decisions/packages-61d06ea.sha256) adds independent notice checks to the coordinator archive. In a fresh extraction, `sh restore-coord.sh` rebuilds the Git tree, verifies the recovery evidence and compares both notice inventories on each host. The script requires Python 3.11 or newer for TOML. Each registry archive matched the workspace lock checksum. Local package manifests and notices matched the original workspace or the delivered source as applicable. All four standard library notices matched the Rust 1.100.0 sysroot copy (SHA-256 `626556344c12679d7cab2c1aa2ce80de01937b62c2c88c62f0650a469be18799`).

| x64 host | Native package declarations | Native notice files | Rust consumer declarations | Rust consumer notice files |
|---|---:|---:|---:|---:|
| Linux | 16 | 33 | 9 | 27 |
| Windows | 15 | 31 | 8 | 25 |

The 116 notice files above exclude the four standard library copies. This comparison covers the two combined packages. Isolated masks and the final distribution review require their own evidence.

### Linux x64 minimum Rust delivery at 61d06ea

The [Rust 1.100.0 job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208/job/150710665376) passed on merge 03e71d0 with the tree of 61d06ea. The [private archive](decisions/linux-masks-61d06ea.sha256) includes the original GitHub ZIP (artifact 16626594754), source tree, probe, consumer executables and raw logs. Independent replay verified all 14 lock hashes, 55 top-level command receipts and 16 trace receipts. The trace outputs are included in the top-level file inventory.

| Package | Feature bits | Files in manifest | Native notice files | First 12 hex digits of library SHA-256 |
|---|---:|---:|---:|---|
| Base | 0 | 24 | 4 | `438554350f9c` |
| Replication | 1 | 42 | 22 | `b79f0f458e06` |
| CRDT | 2 | 35 | 15 | `673425135e1a` |
| Combined | 3 | 1,445 | 33 | `8788c3d5e507` |

The combined Rust consumer added 27 notices. All 101 package notice files matched the source or locked registry archives. The five standard library copies and four Odin license copies matched the retained reference files. Legal approval remains separate.

A C probe compiled with Zig 0.17.1 against the delivered header checked ABI 1, format 2, the complete source ID and the runtime feature mask. All four expected combinations passed. All 12 off-diagonal combinations returned the feature mismatch code. Using PR head 61d06ea instead of the actual build commit 03e71d0 returned the source mismatch code in each case, despite the identical Git trees.

In a network-isolated, unprivileged Ubuntu 24.04 amd64 container on Docker arm64, the delivered C and C++ consumers each passed 21 create, 44 eager reopen and 41 paged reopen allocation refusals per package. Each Odin consumer reopened and checked current and retained values. The separate combined Rust, C and Odin trace executables each matched all 134 cells of `xtask/tests/trace-v2.expected`. C and Odin resolved the extracted library. Input hashes matched before and after execution. The verifier rejected all 108 single-line omissions from the mask transcript.

A fresh extraction passed both `sh restore-linux.sh` (Git and Python 3.11+) and `sh reproduce-linux.sh` (Docker with the image in `ubuntu-image`). The first verifies the retained bytes. The second repeats the executable checks on tmpfs. This qualifies these downloaded artifacts and leaves deployment hardware and filesystem qualification open.

### Windows x64 minimum Rust delivery at 61d06ea

The [Rust 1.100.0 MSVC job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208/job/150710665497) passed on integration commit 03e71d0. A fresh extraction of the [private archive](decisions/windows-msrv-61d06ea.sha256) verified the GitHub digest for artifact 16627718108, all 14 lock hashes, all four package manifests, 42 command receipts and the separate 33 trace commands. Run `sh restore-windows.sh` in an empty extraction with Git and Python 3.11+ to repeat the independent checks. This rechecks captured native evidence without executing a Windows program on the replay host.

| Package | Feature bits | Manifest entries | Native notice files | First 12 hex digits of DLL SHA-256 |
|---|---:|---:|---:|---|
| Base | 0 | 29 | 2 | `c3d9f55a1cbf` |
| Replication | 1 | 47 | 20 | `76b0ae418e9e` |
| CRDT | 2 | 40 | 13 | `9dd471a2c104` |
| Combined | 3 | 1,448 | 31 | `a0f51280cbae` |

The combined Rust consumer added 25 notice files. All 91 package notices and five Rust library notices matched their reference bytes. Each Odin license matched the reference after converting the reference's LF line endings to CRLF. The original Windows license digest was `2c5d1311f5d466d1d8e4fe9f4bbce9fdeeb341321b7087fc7df8b66101783128`.

The delivered combined DLL had SHA-256 `a0f51280cbaea38b6c71127cd9f11b820b9ae0f277a2becef539cec10cae5185`. For C, C++ and Odin, five successful cases each matched the expected transcript and the DLL, source, feature, ABI, format and process receipts on both sides of execution. Each full trace matched the 134-cell fixture. All 15 refusals had the expected case-specific assertion in stderr, empty stdout, no database and no completion receipt. These checks cover the hosted runner account. Intended-account acceptance and distribution approval remain open.

### Decision inventory validation at f4d0a5f

The [table checker](../tools/decision-inventory/src/review.rs) now indexes Boolean input vectors in a `BTreeMap`. For each condition it flips just that bit and looks up the only possible partner for a row. Missing partners and equal outcomes cannot witness independence. Duplicate vectors still reject regardless of their outcome. This removes the nested scan of all partners. The checker verifies submitted tables only. It does not establish that the compiler emitted those decisions or that tests executed the rows.

An independent test enumerates all 6,651 partial Boolean functions of one to three variables (9 + 81 + 6,561). It compares pairs of integer inputs by XOR and marks a bit only for different outcomes and a one-bit difference. For incomplete coverage the checker must identify the first missing condition. The test passed on macOS before and after the change. Separate tests exercise malformed data, duplicate vectors with identical and conflicting outcomes, arm ordering and source range checks.

| Decision | Passing case | Independent rejections |
|---|---|---|
| Source text and digest | Both describe bytes 1 through 2 of `abc` | Change the text only, then the digest only |
| Nonempty arms and ordered equality | Both lists are `[a,b]` | Both empty, then only the submitted list reversed |
| Count and number of distinct names equal arm count | Two distinct names for two arms | Three entries with two distinct names, then two entries with one distinct name |
| Row and column iteration | Visit each item and reach exhaustion | Skipping the first row or the first condition changes the exhaustive result |

The [restored proof](decisions/tables-f4d0a5f.sha256) checked all 1,361 source hashes per campaign, 16 baselines, 112 detected substitutions and 368 command receipts. In a fresh extraction run `sh restore.sh`. Each of macOS arm64 and Docker Linux arm64 passed 41 inventory tests and strict Clippy in debug and release. The macOS planner and mutation selection suite passed 16 tests. To repeat the 28 controls on either host, run `cargo +1.100.0 xtask mutations --case r1-review- --toolchain 1.100.0 --output target/review-debug` and repeat with `--release` and a new output directory.

There are 23 newly controlled source records. The lookup replaced three short-circuit records in the old search. The inventory reports 12,051 decisions, 7,451 open tooling records, zero open runtime or driver records and 5,192 blind spots. The two checked conversions from u64 to usize in the source range validator still need a narrower host to exercise overflow. The full plan at f4d0a5f selects 3,740 Linux, 3,679 macOS and 32 Windows coordinator cases per profile (120 jobs). The hosted campaign for 61d06ea predates these controls.

### Wide source offsets at d5090b9

The remaining two source-range conversions from the [table checker batch](#decision-inventory-validation-at-f4d0a5f) now have named controls. The valid range `1..3` selects `bc` from `abc`. Adding 4,294,967,296 to just the start or just the end leaves the low 32 bits unchanged. On emulated i686 Linux musl (QEMU 7.2.22), the checked conversion returned `TryFromIntError` in each case. On arm64 macOS and Docker Linux GNU, the conversion succeeded and slice validation rejected both out-of-file ranges. Explicitly narrowing either offset through u32 incorrectly admitted the range, which the exact test caught in all six platform/profile combinations.

The [restored proof](decisions/wide-d5090b9.sha256) includes all six original and twelve altered executions, source, patches and inventory. Run `sh restore.sh` after extraction to verify those records. The test is `review::tests::wide_byte_offsets_never_alias_valid_source_ranges` in the decision-inventory binary. Each arm64 host also passed all 42 inventory tests and strict Clippy in debug and release. The i686 run covered the exact conversion test only.

The updated ledger has 12,051 decisions, 3,091 named controls, 7,449 tooling gaps, zero runtime and driver gaps and 5,192 blind spots. All 25 source records in `location`, `match_arms` and `table` now have source controls. This leaves compiler MC/DC and the other tooling records open.

### Mutation reference checks and review time at d47c1f4

The source reviewer now checks each mutation against the selected Cargo package and target kind. For a binary or example, the name must match. Integration controls use the package's `tests/<target>.rs` convention. A single reference must match both that path and the final component of the exact test name. A function nested inside another function cannot serve as a test. Duplicate mutation names are rejected across files. Schema 1 remains available for historical reports without a Cargo catalog.

The independent replay checked 4,107 control-to-mutation references, including 3,290 with exact test names and 1,140 integration references. Those groups overlap. The reviewer checks the source test name within the pinned file. The recorded campaign still has to prove the fully qualified name ran in the intended configuration.

Five references to `equal_inode_numbers_on_different_devices_do_not_match` now explicitly record `"ignored": true`. They remain supplementary. An ignored test cannot satisfy a mutation's default test requirement. The Linux arm64 run separately invoked the ignored case with two fresh tmpfs mounts. The files had inode 2 on devices 70 and 71. Debug and release both accepted the same file and rejected the cross-device substitutions in both directions.

The reviewer indexes mutation names and groups decisions by target, source file and owner. It still compares complete condition text, decision kind and optional start byte, preserves ordering and rejects ambiguity. An independent comparison used both release executables with the same d47c1f4 checkout and ledger on macOS arm64. All dispositions, source ranges, reference sets and controls matched across six runs. Only the reviewer fingerprint and dependent inventory digests differed.

| Reviewer | Elapsed seconds in run order per reviewer | Median seconds | Highest RSS, MiB |
|---|---|---:|---:|
| 8833bcd | 7.96, 11.97, 12.97 | 11.97 | 268.91 |
| d47c1f4 | 1.95, 1.94, 2.22 | 1.95 | 269.33 |

The host was compiling tests concurrently. These observations describe the end-to-end inventory and review command on this checkout. They do not predict CI duration.

The initial debug campaigns at 16e1ed8 rejected two ambiguous logs. Both mutations caused test failures, but the panic messages started with `test `, which the strict verifier treats as an extra result line. The final tests include the expected and actual diagnostic in a clearly labeled message. The verifier is unchanged. At d47c1f4 all 36 mutations were caught in both profiles on macOS and Docker Linux arm64. Each lane passed 49 inventory tests and strict Clippy. The macOS planner and mutation suite passed 16 tests.

A [fresh extraction](decisions/links-d47c1f4.sha256) reproduced the comparison and verified 28 baseline executions, 144 detections and 476 command receipts. Run `sh restore.sh` in a fresh extraction. For a new campaign use `cargo +1.100.0 xtask mutations --case r1-review-link- --toolchain 1.100.0 --output target/links-debug`, then repeat with `--release` and a fresh output path.

The ledger reconciled 12,070 decisions and 5,196 blind spots. There are 3,122 named controls and 7,434 open tooling records. Runtime and driver gaps remain zero. The full plan has 122 jobs with 3,778 Linux, 3,717 macOS and 32 Windows coordinator cases per profile. Hosted qualification of this revision and compiler MC/DC remain open.

### Historical decision identity at 7a30512

The old reviewer accepted a malformed byte range as a position-only row and could take a matching range or status from a note. It also accepted an abbreviated filename without establishing which file it meant. Three regression tests reproduced those failures. The reviewer now parses the supported table layouts by column. A full span must match both endpoints when supplied, and a byte range must match in its own column. A typed appendix may abbreviate a path only when a single pin identifies that basename. Position-only entries require the matching source section or an explicit single-source binding. The pin table checks the path and digest in separate cells.

Compared with d47c1f4, all 239 source-to-ledger bindings and all 1,491 decisions with historical evidence matched exactly, including row text, reference, status and ledger line. This comparison checks continuity of the evidence. It does not certify the historical tests again.

The clean Rust 1.100.0 runs on macOS and Docker Linux each passed 42 unit tests, 12 integration tests and strict Clippy in both profiles. The macOS xtask selection and planning suites passed 16 tests. Each of four campaigns ran five successful baselines and caught all 34 `r1-review-history-` mutations. The [local archive](decisions/history-7a30512.sha256) replay checked 444 command receipts and 136 detections after fresh extraction. Run `sh restore.sh` in the extracted proof directory. Remote custody and hosted checks of this revision remain separate.

The inventory has 12,071 decisions, 5,196 blind spots, 3,153 named controls and 7,404 open tooling records. Runtime and driver gaps remain zero. The 122-job plan selects 3,812 Linux, 3,751 macOS and 32 Windows mutations per profile. These are planned counts, not a full campaign result or compiler-measured MC/DC.

### Hosted Linux and Windows shard replay at 61d06ea

The [engine run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208) supplied all 60 expected Linux and Windows R1 mutation artifacts for this source. A fresh extraction of the [local proof](decisions/r1-hosts-61d06ea.sha256) reconstructed the Git tree and commit, checked artifact digests against the saved GitHub list and reproduced the following counts. Run `sh restore.sh` in a fresh extraction with Git and Python 3.10 or newer. The independent replay reads archived data without executing the Windows binaries.

| Host | Profile | Shards | Baselines | Detected mutations | Command receipts |
|---|---|---:|---:|---:|---:|
| Linux | Debug | 29 | 3,561 | 3,712 | 14,813 |
| Linux | Release | 29 | 3,561 | 3,712 | 14,813 |
| Windows MSVC coordinator | Debug | 1 | 32 | 32 | 137 |
| Windows MSVC coordinator | Release | 1 | 32 | 32 | 137 |

The replay compared the ordered selections to the registry and plan, checked exact tests and exit statuses, and required successful supervision. On Windows it also reconstructed each source patch, matched the Cargo test executable path and profile, checked each archived executable's SHA-256 and x64 PE header, and required the expected assertion exactly once. The original and final source lists and revisions agreed. The verifier rejected 14 altered Linux samples and 21 per Windows profile, including a changed machine type with a recomputed file hash. These checks cover this revision and these hosts only. The runner executable itself is not in the Windows shard archives. macOS, subsequent revisions and off-machine custody require separate evidence.

### Boolean table semantics at bae85f0

Independent input pairs alone did not establish that a table represented its source expression. The old reviewer accepted an AND table for an OR expression and accepted a table for the wrong grouping. Both regressions failed before the change. The scanner now records the expression in `boolean_postfix`. Each `x` consumes the next condition, and `&` and `|` combine the previous two results as Boolean AND and OR. Parentheses affect evaluation order. Negation and other opaque expressions remain part of their own atom.

The reviewer checks every supplied outcome for `if`, `while`, match guards and short-circuit expressions, including rows outside the independence pairs. A separate parser reconstructed grouping and precedence from the source bytes between the recorded atom spans and agreed on all 2,861 rows in 1,105 Boolean controls, including 403 compound controls. The parser shares the inventory's atom boundaries. Neither check proves runtime reachability, execution of a short-circuited operand or compiler MC/DC. Iterator, match-arm and propagation controls retain their own semantics.

On macOS and Docker Linux, Rust 1.100.0 passed 47 unit and 12 integration tests plus strict Clippy per profile. All 22 `r1-review-truth-` mutations were caught in each debug and release campaign. A fresh [proof extraction](decisions/truth-bae85f0.sha256) checked 16 baseline runs, 88 detections, 296 command receipts and the separate source evaluation. Run `sh restore.sh` in the extracted directory. The 16 macOS xtask selection and planner tests also passed.

The JSON and Markdown inventory and review reports were byte-identical across hosts. The inventory reconciled 12,085 decisions and 5,199 blind spots with 3,169 named controls. There are 7,402 open tooling records and zero runtime or driver gaps. The full plan contains 122 jobs with 3,834 Linux, 3,773 macOS and 32 Windows mutations per profile. Hosted qualification and off-machine custody remain open for this revision.

### Combined local qualification at 0852333

The [restored workspace proof](decisions/core-0852333.sha256) binds the original tree and commit to the run logs. Run `sh restore.sh` in a fresh extraction. The macOS and Docker Linux arm64 runs used separate clean clones, Rust 1.100.0, all features, offline locked dependencies, and strict Clippy on all targets. Linux build and temporary files used ext4. The archive preserves the commands and the test counts for each profile.

| Host | Debug passed | Release passed | Ignored per profile | Separate corpus replay per profile |
|---|---:|---:|---:|---:|
| macOS | 1,400 | 1,400 | 21 | 55 |
| Docker Linux | 1,447 | 1,447 | 28 | 55 |

Both profiles passed Clippy on both hosts. The ignored counts include platform fixtures, manual capacity tests, a subprocess worker and an ignored documentation example. They are excluded from the pass totals. The separate opt-in runs retain their own evidence.

On macOS, Miri at `708c94ef0` passed all 27 tests selected by `memory::` and all five selected by `ffi::decision_tests::`. The Rust 1.100.0 Loom controller passed the shared ownership, FFI handles and budget baselines. All five deliberately broken variants failed with the expected assertions. The proof replay checked 11 controller receipts, including the five exits with code 101. The bounds in the [atomic model](../tools/atomic-model/README.md) apply. Neither suite establishes unbounded concurrency coverage.

### Opt-in publication, storage and operator checks at 0852333

The [native operations archive](decisions/operations-0852333.sha256) includes the original Git source, operation logs, fixture images, exact observation binaries and an independent replay. Run `sh restore.sh` in the extracted directory. The observation controller runs detached, so the replay checks the archived CLI, observer, test and fixture binaries against the recorded digests separately.

- Both macOS and Docker Linux observed local revision 4 with captured and durable revision 3 on two scheduled polls. The restarted follower reported 4 after a lost TLS reply. Each host recorded six monitor transitions and 12 command receipts. A local commit never substituted for a follower acknowledgment.
- Each native manifest rotation reached revision 84 at 1,044,480 bytes after 81 installs, then reseeded at revision 85 in 73,728 bytes with two retained snapshots. Replay checked the selected image digests and compared surviving original files byte for byte. Both sequenced and journaled writer workloads passed, including nine journal maintenance cycles and 1,152 writes per host.
- Both hosts passed the maximum list length, three paging fixtures in eager, paged and fast modes, and the million-key edit with retained reopen. macOS also passed both APFS disk-image controls. Cross-device identity ran on matching inode numbers in two HFS+ images and two Linux tmpfs mounts, in debug and release.
- Docker Linux passed both profiles for full-disk import, input metadata and output sync errors, entropy refusal, full follower storage, full client journal and four power-cut harness cases. The first grouped writer run omitted the dedicated journal mount and failed during setup. Repeating with a separate 4 MiB tmpfs passed all three writer tests. The initial failure log is preserved. These tests simulate faults and do not qualify physical power loss or intended operator accounts.

### Private delivery on arm64 at 0852333

Rust 1.100.0 passed the isolated delivery checks on macOS (54 commands) and Docker Linux (55 commands). The [delivery archive](decisions/delivery-0852333.sha256) contains eight packages across the two hosts. A fresh extraction ran `sh restore.sh` to check all four feature masks per host against the source tree, package contents, notice inputs and lockfiles. The Linux rerun used a Clang-equipped image after the first image lacked Clang. Each full-feature library matched the digest in its 134-cell trace. Rust, C and Odin each produced the exact expected transcript on both hosts.

On macOS the delivered C and Odin consumers exercised modes 0 through 4. They reopened revisions 4, 3, 4, 4 and 3 respectively. C also reopened revision 3 after the APFS full-volume case. Every case preserved retained revision 2 and finished at 4. Both disabled-injector controls failed as expected. These results cover eight private packages. Windows and Linux x64 require separate evidence for this source.

### Docker Linux arm64 sanitizer controls at 0852333

Clang 16 and Rust nightly-2026-11-01 passed the four shared-runtime ASan calibrations and all three C consumers. The [Linux sanitizer archive](decisions/san-linux-0852333.sha256) includes the library, consumers and the 18 command receipts. Run `sh restore.sh` after extracting it.

The unoptimized Rust workspace stopped before the first test with SIGSEGV. A newly generated empty crate reproduced the crash with `-Zbuild-std` on `--list`. The plain test harness and optimized instrumented standard library both listed zero tests successfully. With dev optimization level 1, debug assertions and overflow checks enabled, ASan and instrumented std passed 1,447 tests with 28 ignored. The initial logs and empty-crate controls remain in the archive. The unoptimized configuration is still unresolved.

### Combined inventory mutation replay at 0852333

All 128 selected decision-inventory mutations were detected in debug and release on macOS and Docker Linux arm64. Each of the four runs passed 23 baselines. A fresh [archive replay](decisions/inventory-0852333.sha256) verified 512 detections, 92 baselines and 1,644 command receipts against the selection, profile, exact test names, diagnostics, process outcomes and cleanup reports. Run `sh restore.sh` in the extracted directory. This reruns the inventory controls on one source revision. It does not replace the full platform matrix.

### Timed native lifecycle at 0852333

The macOS arm64 soak ran for 1,800,051 ms and completed 780 rounds with 5,670,370,425 reads. It ended at revision 51,474 with eight retained roots. Each round included concurrent writers and readers, compaction, reopen, backup and restore. The [extracted proof](decisions/timed-0852333.sha256) passed `soak-verify` with the original executable and raw records. Its `sh restore.sh` invokes the archived macOS arm64 verifier.

Median round time was 2.494 s and p99 was 4.504 s. Other campaigns shared the machine. These timings describe the run and do not establish a service objective. See the [soak scope](soak.md) for sampling and workload limits.

### Native capacity checks at 0852333

Ten release checks passed on macOS arm64 and ten on Linux arm64. Linux used the Docker-built executables inside a QEMU guest with hardware acceleration, the LinuxKit kernel, a 16 GiB ext4 disk and loopback networking. The first guest lacked loopback for the follower. The [capacity archive](decisions/capacity-0852333.sha256) includes that setup failure, the completed run, exact executables and guest commands. Fresh extraction with `sh restore.sh` checked the guest pins, suite exits, capacity records and matching BLOB digests. Both runs shared a busy host.

| Measure | macOS | Linux guest |
| --- | ---: | ---: |
| 10M keys, open | 4.083 s | 2.053 s |
| 10M keys, point read p50 | 6.042 µs | 6.625 µs |
| 10M keys, full check | 3.726 s | 1.508 s |
| 10M keys, peak engine reader bytes | 49,456,408 | 49,456,400 |
| 20,000 distinct bookmarks, peak compaction bytes | 40,257,764 | 40,257,748 |
| Logical stream, peak export and import bytes | 88,006 | 87,998 |

One edit appended 16,384 bytes at 1M keys and 20,480 bytes at 10M on both hosts. The bookmark workload appended 16,384 bytes with zero bookmarks, 10,000 shared bookmarks and 20,000 distinct bookmarks. Both hosts verified the roots after reopen and compaction, checked a dense 4,328,771,584-byte file, transferred 1,094,877,184 bytes to a follower and round-tripped a 1,073,766,896-byte logical stream. Streaming BLOB checks covered interrupted replacement and both hashes after reopen, backup, restore and compaction.

### macOS sanitizer and helper checks at 0852333

The [macOS arm64 replay](decisions/dynamic-0852333.sha256) passed after fresh extraction with `sh restore.sh`. ASan and TSan each passed 1,400 tests with 21 ignored on nightly-2026-11-12 with instrumented std. The TSan campaign checked the pinned runtime digest and ran the three runtime controls before the workspace.

The first TSan run hit the 60-second deadline for cancellation between commands under concurrent load. The supervisor confirmed cleanup. The same test binary passed alone in 42.92 seconds. The full rerun passed with four test threads and unchanged deadlines. The archive includes the original timeout. Apple Clang could not link the required ASan version symbol. LLVM Clang 23 passed all four shared-runtime calibrations and the memory, threads and file consumers.

Each debug and release helper run passed 286 tests with three explicit skips. Eleven standalone manifests built and ran under Cargo test in both profiles. The inventory contributed 59 tests per profile. The other ten manifests reported zero tests.

### Complete macOS ASan fuzz rerun at 0852333

All 22 targets passed together on nightly-2026-11-12 with 1,446,905 completed executions. Each target had a budget of 100,000 executions or 120 seconds. Ten reached the execution limit. The smallest count was 2,268. A fresh extraction of the [campaign archive](decisions/repeat-0852333.sha256) passed `verify-fuzz` against the exact Git revision. Run `sh restore.sh` on macOS arm64.

The first campaign was rejected. The retention and compaction target exited zero after 7,970 executions but the supervisor reported an OS permission error while retiring the process group. The archive preserves that receipt. The complete rerun recorded 37,563 executions for that target with verified cleanup. Counts exclude the rejected run.

### Hosted matrix completion at 61d06ea

[Run 48998869208](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48998869208) finished with 137 successful checks and one skip. All 118 R1 jobs passed. The [macOS archive](decisions/r1-macos-61d06ea.sha256) replayed 29 shards per profile after fresh extraction with `sh restore.sh`. Each profile recorded 3,651 detections, 3,499 baselines and 14,568 receipts. All 16 altered samples were rejected.

The combined Linux and macOS replay covered 116 shards, 14,726 detections, 14,120 baselines and 58,762 command receipts. Windows added 32 cases and 137 receipts per profile. These results apply to 61d06ea. The expanded inventory and later evidence commits require their own hosted run.

### PR #114 hosted head and test merge

At head `00f9f46`, [engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49041166703)
and [bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49041166697)
finished with 141 successes and one compatibility skip. All 122 R1 shards
passed. Fresh extraction reconciled 15,278 detections and 60,972 command
receipts across debug and release. The replay rejected 74 altered samples.
The ledger had 7,402 open tooling records and no open runtime or driver
records. Compiler-wide MC/DC remains unmeasured.

The tested merge `afc92dc3c35aefc6fc126dee95146ff0e9894685` passed isolated
delivery verification for all four feature combinations on macOS arm64,
Docker Linux arm64, hosted Linux x64 and Windows x64. The same-source
22-target ASan run completed 20,828 executions. The longer campaign above
belongs to the earlier revision. The December 13 dependency snapshot
matched all 141 registry versions across 14 locked manifests. Independent
replay checked 16 native inventories and four Rust consumer inventories.

Operator rehearsals passed 85 outcomes per profile on each arm64 host.
Both hosts verified the other's restored databases and rejected stale
journals. The snapshot follower reconciled four lost replies and reopened
at revision 93 with 31 retained roots. Study peers converged after 30
offline rounds and six paired restarts. The separate accelerated month
covered 120 sync sessions, eight interruptions and 30 retained roots per
node.

The [archive hashes](decisions/qualification-afc92dc.sha256) distinguish
head evidence from merge evidence. Keep these local archives pending
off-machine custody. A release still requires a final candidate, accepted
deployment budgets and owner sign-off.

### R3 publication timing and retained history

The [four-rate replay](compound-resource-envelope.md#four-writer-rates-at-afc92dc)
and [512-bookmark comparison](sqlite-baseline.md#256-key-edits-and-512-retained-revisions-at-afc92dc)
use the same test merge. The follow-up changes the qualification verifier
only. An old trace could pass with a read finishing before an earlier
commit started, a later read seeing an older revision on another lane, or
two disjoint commits finishing in reverse revision order.

All eight original summaries reproduced with the stronger verifier on
both hosts. An independent sweep of completion deadlines checked 393,216
reads and 3,072 commits. A separate three-tick enumeration compared the
publication loop with all possible placements for two commits and three
reader intervals in 7,776 cases. The macOS reader verified revision 517
and 64 retained roots per final file, including the nested map values.
Fresh extraction of `r3-afc92dc.tar.zst` and `sh restore.sh` reproduced
the independent measurements and database checks on macOS arm64. See the
[archive hashes](decisions/qualification-afc92dc.sha256).

The resource tests passed in debug and release on macOS (23 per profile)
and Docker Linux (24 per profile). Both passed strict xtask Clippy and
reconciled 12,089 decisions in 239 files with zero inventory failures.
The change adds four tooling records, bringing open tooling records to
7,406. Runtime and driver counts are unchanged. Deployment qualification
still needs representative hardware, sustained load and accepted limits.

### Extended maintenance schedule at 3a703bf

[32 consecutive cycles](compound-resource-envelope.md#longer-contention-and-maintenance-at-3a703bf)
passed on macOS APFS and Docker Linux ext4. Independent replay checked
3,072 commits, 196,608 reads and both final images. The resource suite
passed in debug and release on macOS (24 tests per profile) and Linux
(25). Both hosts passed strict Clippy for the controller and compound
driver. The updated ledger accounts for 12,100 decisions, including 11
additional tooling records. All 7,417 open records concern tooling.
The five invalid CLI schedules failed before creating output. The
deployment soak and service budgets still require representative hosts.

### Compatibility at the PR #114 test merge

On macOS arm64 APFS and Docker Linux arm64 ext4, the five release
workflow profiles passed against `afc92dc3c35aefc6fc126dee95146ff0e9894685`.
The archive replay verified the original lockfiles, endpoint identities,
consumer binaries, 555 artifact entries and 169 command receipts per host.

| Profile | Historical endpoint | Verified behavior |
| --- | --- | --- |
| Storage | `a7dc343` | Both readers recovered current revision 4 and retained revision 2 from both writers. Rejected files remained byte-identical. |
| Snapshot | `dcd2402` | Both directions reopened the follower at 4 with retained revision 2 after the primary reached 5. Duplicate acknowledgments matched. |
| Typed | `1ca5e5a` | Precommit interruption preserved the file. The older writer preserved new and unknown fields. Restore recovered the old indexes and write path. |
| Snapshot CLI | `315068f` | Durable receipts advanced through 3, 4 and 5. A wrong pin left the follower at 3 after local capture reached 4. |
| Study CLI | `fb80989` | Both peers retained both bookmarks, converged on 36 minutes, goal 80, session limit 20 and lessons 1–4, then repeated sync and restarted without a new commit. |

The macOS Study peers finished at revisions 7 and 7. Linux finished at 9
and 9. Replay checks each peer against its own final revision and compares
record contents across the two peers.

In a separate exchange each host used its two storage consumers to read
both files written on the other host and reject both unsupported images.
All 16 operations preserved file hashes. After fresh extraction of
`compatibility-afc92dc.tar.zst` from the [archive manifest](decisions/qualification-afc92dc.sha256),
`python3 replay.py .` verified the receipts. Re-executing the extracted
consumers on their respective platforms reproduced both exchange logs.

The [native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49041166703/job/150847664281)
passed its fixed endpoint checks. It uses earlier comparison versions.
The [focused Windows run](#native-windows-compatibility-at-afc92dc) later verified this exact candidate.
These historical fixtures do not define an upgrade commitment for a
deployed predecessor. No predecessor has shipped.

### Native Windows operator recovery at afc92dc

The [focused Windows run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49081675571)
used workflow `3e085acd` to check out the PR #114 test merge
`afc92dc3c35aefc6fc126dee95146ff0e9894685`. On Windows x64 NTFS with
Rust 1.100.0, the candidate administrative and coordinator binaries
passed 85 outcomes in debug and 85 in release. Each profile retained
201 files with recorded hashes. The separately uploaded administrative
and coordinator executables matched the copies used in the rehearsal.

For both profiles, macOS and Docker Linux arm64 consumers from that same
merge reopened the Windows restore at revision 4 with retained revision
2. They read the coordinator checkpoint at revision 5 with value 77 and
the continued state at revision 7 with value 111. Both journal sets
covered slots 0 and 1023. Each consumer rejected a mixed set containing a
stale journal and left all input bytes unchanged. This checks the hosted
account. Deployment account and device qualification remain open.

The [first attempt](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49081430345)
failed before the candidate recovery drill could create its private
directory. The native Windows steps succeeded, but the Git Bash step
failed during the identity lookup. The job now selects the Windows
system tools first and tests the native identity command before starting
the drill. The five compatibility profiles also failed on the first
attempt because GNU tar interpreted the Windows drive letter as a host.
The workflow now exercises native tar against an absolute drive path
and compares the extracted lockfile byte for byte.

### Native Windows compatibility at afc92dc

Both selected jobs in [run 49081675571](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49081675571)
passed on the second dispatch. Eleven other job definitions were skipped
by design. The candidate compatibility job exercised the same five
historical endpoints and the same merge as the macOS and Linux runs.
Replay checked 176 Windows command receipts across storage (30),
snapshot (24), typed migration (32), snapshot CLI (66) and Study CLI
(24 including its worker). It also checked both source archives per
profile, lockfile identities, executable hashes and recorded outcomes.

Both Windows Study peers reached revision 8 and kept their records and
retained roots across repeated sync and restart. The snapshot follower
reopened at 4 while the primary had advanced locally to 5. The wrong-pin
CLI case left the follower at 3 after local capture reached 4. The
historical and current macOS and Linux consumers also read files from
both Windows writers and rejected their unsupported images. All 16
cross-host operations preserved input hashes.

The [archive manifest](decisions/qualification-afc92dc.sha256) includes
`windows-afc92dc.tar.zst`. Fresh extraction on macOS arm64 with Docker
Linux arm64 and `bash restore.sh` reproduced the compatibility checks,
operator evidence and cross-host results. The archive includes the first
failed attempt and both GitHub artifact digests from each attempt.
The [focused dispatch instructions](release-contract.md#rechecking-a-windows-candidate)
describe the distinction between workflow and candidate revisions.
The default full release matrix and final release source remain separate
gates.

### Proof transfer and restoration at bcefa12

The Unix [proof-set command](proof-custody.md) copied the seven
PR #114 archives from macOS APFS to Docker Linux ext4 and back to a
fresh directory on macOS. The independent manifest had SHA-256
`aa88e0480d21ec1598788e1e1fa4782f0a4d50166746531a9a25ee6cbe7e84b1`.
The 634,053,552 archive bytes passed readback and separate checksum
checks on both platforms. On return, the optimized macOS verifier took
1.59 seconds with peak RSS of 4,292,608 bytes. This measures one local
read and makes no claim about NAS performance.

A process kill during the first file left no completion manifest.
Verification and reuse of the interrupted output both failed. A fresh
attempt succeeded. All seven replay procedures passed after fresh
extraction of the returned copies. They included the isolated delivery
matrix, recorded 22-target fuzz evidence, R1 shard receipts, operational
workloads, compatibility results, Windows recovery and dependency notices.

Five transfer tests per debug and release profile and strict xtask Clippy
passed on each host. Inventory review first rejected the stale reference
to the updated Windows instructions in the release contract. Repinning
that file and the new tools reconciled 12,139 decisions across 240 files.
There are 7,456 open tooling records. See the [transfer logs and source
manifest](decisions/proof-set-bcefa12.sha256).

Both filesystems used the same development machine. The NAS was unmounted.
R7 still requires a separately held copy, a restore from that storage,
a retention policy and named custody responsibilities for the release.

### Proof-set error propagation at 760ad75

The first debug trial on both platforms caught 13 of 14 mutations. When
the identity lookup ignored a missing completion marker, a later open
still returned the same OS error. The new diagnostic identifies the
operation and path. Both verify and restore must fail during identity
lookup, with no destination created. On macOS this also held with all
634,053,552 bytes of the seven archives present. Restoring the marker
allowed a fresh restore and all seven independent checksum checks passed.

| Named test in `xtask/src/proof_set.rs` | Baseline and failure observations | Controls |
| --- | --- | ---: |
| `invalid_pins_fail_before_creating_any_output` | A repaired pin succeeds. Missing, malformed or invalid UTF-8 input stops before output creation. | 5 |
| `only_a_verified_set_can_be_restored` | Stage can read an unsealed pool. Restore requires a valid marker and a new destination. Verify checks the source without copying. | 5 |
| `copy_stops_at_the_first_failed_file_or_readback` | A successful copy seals. A missing input or wrong digest leaves no seal. An archive symlink fails verification. | 4 |

At tree `ec0f0de5f68cf9aa8d3f9d696e5aea650f790255`, macOS arm64 and
Docker Linux arm64 caught all 14 debug mutations. The debug xtask suites
passed 287 and 319 tests respectively, with three and one ignored.
The ledger records one restore dispatch pair and 13 propagation controls.
Review reconciled 12,139 decisions in 240 files with 5,229 blind spots.
All 7,442 open records concern tooling. This is source evidence.
Compiler MC/DC and independent storage custody remain open.

Run from a clean checkout with locked dependencies cached. Each mutation
run creates its own evidence directory.

```sh
cargo +1.100.0 test --offline --locked -p xtask --all-targets
cargo +1.100.0 test --offline --locked -p xtask --all-targets --release
cargo +1.100.0 xtask mutations --case r1-proof- --toolchain 1.100.0
cargo +1.100.0 xtask mutations --case r1-proof- --toolchain 1.100.0 --release
```

### Hosted mutation receipts at 20d26b0

[PR #115](https://github.com/qxuken/miniature-octo-happiness/pull/115)
ran [engine checks](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49083652052)
and [bounded fuzzing](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49083652067)
on head `20d26b0a7200ad142d37010d50dea027dfb4e38b`. The test merge
`a1a656bf945533594cfa5159cb1a41832731a65a` has the same source tree,
`ba5375330db55dd00d76c31f763d2389ec717da7`. The head has 142 successful
jobs. The separate Windows logical publication controls and candidate
compatibility jobs were skipped. Neither counts as new evidence.

| Host | Shards per profile | Cases per profile | Median debug job | Median release job |
| --- | ---: | ---: | ---: | ---: |
| Ubuntu x86-64 | 31 | 3,848 | 711 s | 1,944 s |
| macOS arm64 | 30 | 3,787 | 1,067.5 s | 2,717.5 s |
| Windows x64 coordinator | 1 | 32 | 301 s | 408 s |

The 60 macOS jobs used 108,802 runner seconds. Their first start and
last finish were 6 h 49 min 47 s apart. At five simultaneous jobs the
same work would require at least 6 h 2 min 40.4 s. Splitting shards
alone cannot remove that cost. Changes to shared tooling triggered
the full Unix matrix for this PR.

Fresh extraction verified all 126 R1 ZIPs against their recorded GitHub
digests, including the plan and source review. Rebuilding the planned
case lists from the registry and ledger matched all 124 shards. The
two profiles together covered 15,334 mutation executions and 61,236
command receipts. The replay checked source hashes, selections, baselines,
exit status, test verdicts, process cleanup and the native Windows oracle.
It also rejected 74 deliberately inconsistent receipt variants.

The [local checkpoint archive](decisions/hosted-r1-20d26b0.sha256)
includes the four local proof-set campaigns from tree `ec0f0de5`.
Their synthetic checkout commits differ from the hosted SHA. Reconstructing
both source trees found only the two roadmap documents changed.
All four local runs caught 14 mutations each. This confirms the release
profile as well as the earlier debug results.

From the archive directory, check the ZIP collection's outer archive with
`shasum -a 256 -c "$repo/docs/decisions/hosted-r1-20d26b0.sha256"`,
where `repo` is the checkout's absolute path. Extract
`hosted-r1-20d26b0.tar.zst` into an empty directory and run
`sh restore.sh` there with Git, zstd-capable tar and Python 3.10 or later.
The replay reads saved outputs and does not rerun CI. The archive remains
on the local machine pending independent storage. The tooling gap count
remains 7,442 and compiler-wide MC/DC remains unmeasured.

### R1 campaign selection at 0ee97ba

The planner tests add 18 directed source records covering 58 condition
positions, including nested expressions. They leave the scheduling rules
unchanged. The [ledger](decisions/current-scope.json) contains the rows
and 20 named mutations with prefix `r1-planner-`.

| Source | Decisions checked | Controls caught per host and profile |
| --- | --- | ---: |
| `5d906955` | Shared path prefixes, unbound files, old and new Markdown references, source and registry changes, test mapping, campaign membership and explicit selection | 14 |
| `0ee97bac` | Explicit platform, untagged case, storage paths and test names, FFI tests and native exact-test names | 6 |

Both commits passed the complete xtask test suite in debug and release
on macOS arm64 and Docker Linux arm64, plus strict xtask Clippy.
The second suite ran 291 tests on macOS and 323 on Linux per profile,
with three and one ignored respectively. The mutation campaigns used
each row's tree, including the exact checked-in fixture. All 80 mutant
executions failed the intended tests, with 16 successful baseline runs.
The [local archive](decisions/r1-planner-0ee97ba.sha256) passed
`sh restore.sh` in a fresh extraction, checking both source trees and
288 command receipts. Replay uses Git, tar and Python 3.10 or later.

Reconstructing the registry order from each plan's shards preserved all
of PR #115's cases and added only the new controls. The final full plan
has 3,868 Linux, 3,807 macOS and 32 Windows cases per profile across
124 jobs. The comparison verifies selection. It does not count as a new
hosted campaign. To rerun both groups together at the second commit,
use `cargo +1.100.0 xtask mutations --case r1-planner- --toolchain 1.100.0`
and repeat with `--release`.

Inventory review found 12,139 decisions, 5,229 blind spots and 7,424
open tooling records, including 5,396 in the xtask binary. Runtime and
driver gaps remain zero. These counts do not establish compiler MC/DC.

### R1 worker selection and verdicts at 65455661

The planner and mutation worker agreed byte for byte on all 62 Linux
and 60 macOS debug and release lists. Missing, empty, duplicate and
unknown selections each failed without emitting a partial list.
Each profile schedules 3,895 Linux, 3,834 macOS and 32 Windows cases.
Both hosts generated identical plans. Windows execution and a new
hosted full run are outside this local check.

| Worker behavior | Evidence |
| --- | --- |
| Exact selection and inventory | No list preserves all cases. A valid subset preserves registry order. Missing files, malformed JSON and an invalid second entry fail. |
| Mutation placement | The default storage match count differs from the ordinary count. Inline tests remain intact in either case. |
| Cargo invocation | Check the compiler selector, debug and release profiles, manifest, whole suite and exact test argument positions for library and other targets. |
| Named test verdict | Require the single requested outcome and matching summary. Reject an extra result, missing summary, unknown outcome and incorrect totals. |
| Host selection | Exercise Linux, macOS and the fallback separately, with and without prefix filters. |

The first debug trial rejected five mutation receipts because panic
messages printed fixture transcripts as extra test output. Escaping
line breaks left one empty-run marker visible. Reporting the fixture
index removed that ambiguity while preserving the worker's strict
verdict checks. Inventory review also caught a stale second reference
to the test source. Both pins now match.

On the final source, all 27 controls were caught in each of four runs
on macOS arm64 and Docker Linux arm64, debug and release. Each run
passed seven baselines. The xtask suites passed 295 tests on macOS and
327 on Linux per profile, with three and one ignored respectively.
Both platforms passed strict Clippy. The [local archive](decisions/r1-worker-65455661.sha256)
replayed 368 command receipts after fresh extraction with
`sh restore.sh`. Use Git, zstd-capable tar and Python 3.10 or later for
the frozen replay. To repeat the mutations with cached dependencies,
run `cargo +1.100.0 xtask mutations --case r1-worker-plan- --toolchain 1.100.0`
and repeat with `--release`.

The ledger adds 20 directed source records, two match controls and two
propagation controls. Of 12,139 inventoried decisions, 7,400 tooling
records remain open, including 5,372 in the xtask binary. The 5,229
blind spots and the compiler MC/DC obligation remain separate.

### Acquisition timing correction at 5693f06

The [32-cycle replay](compound-resource-envelope.md#snapshot-acquisition-deadlines-at-5693f06)
now bounds writer publication by snapshot acquisition, excluding later
value scans from that deadline. The one-tick regression first reproduced
an incorrect acceptance. After the correction, both the equality and
rejection cases passed. The controller rejects unmarked arrival traces.

Rust 1.100.0 passed 25 macOS and 26 Docker Linux resource tests in
each of debug and release. Strict Clippy passed for xtask and the
compound driver. The driver test binary contained no unit tests. Its
execution evidence is the pair of full workloads, independently replayed
after fresh archive extraction. Reconciliation found 12,139 decisions,
5,230 blind spots and 7,400 open tooling records. The NAS remained
unmounted and independent custody is still outstanding.

### Scheduled workload verification at c3588300

The [acquisition deadline correction](compound-resource-envelope.md#snapshot-acquisition-deadlines-at-5693f06)
now has a named mutation that substitutes request completion for
acquisition end. A separate case checks the last revision in a cycle.
There is no next writer to expose an early observation, so dropping the
last reader window must fail the test. Equality at the acquisition
deadline is valid. Publishing one tick later is rejected.

| Area | Checks |
| --- | --- |
| Schedule and seed | Independent reader and writer options, invalid periods and cycle counts, sample format and seed identity |
| Receipts | Missing size or timing fields, malformed lanes, writer order, reader state and complete traversal |
| Publication | Acquisition bounds, prior reader starts, writer deadlines, a zero-tick acquisition and the final revision |
| Summaries | First scheduled request versus pre-barrier sample, revision transitions, intermediate revision counts, reader-only and dual-clock timing |

At tree `52c55a6afe282fa0d02b56bfa7134f8d681def84`, macOS arm64 and
Docker Linux arm64 each passed the debug and release xtask suites and
strict Clippy. Each profile passed 301 tests on macOS and 333 on Linux,
with three and one ignored respectively. Each of the four mutation runs
passed ten baselines and caught all 46 deliberate changes. The
[local archive](decisions/r1-schedule-c3588300.sha256) passed fresh
extraction and replay of 608 command receipts. Run `sh restore.sh` in
an empty extraction with Git, zstd-capable tar and Python 3.10 or later.
To repeat the controls, run
`cargo +1.100.0 xtask mutations --case r1-schedule-check- --toolchain 1.100.0`
and repeat with `--release`.

Both hosts generated identical plans. Workers matched all 124 Unix case
lists across profiles. The reconstructed order preserved every PR #115
case and added 93 Unix controls across the planner, worker and timing
batches. The full plan has 3,941 Linux, 3,880 macOS and 32 Windows cases
per profile. macOS now needs 31 shards per profile, bringing the plan
to 126 jobs. This verifies selection locally. Hosted execution remains
separate.

The review adds 38 directed source records and 15 error propagation
records. Of 12,139 decisions, 7,347 tooling records remain open,
including 5,319 in the xtask binary. The compiler MC/DC obligation and
5,230 blind spots remain separate.

### Finite resource evidence at 91d4e5b

Two regressions reproduced false passes on the prior verifier. A row for
64 retained roots could supply the digest and count for zero roots.
A rejected commit could report an advanced revision. The verifier now
derives the expected history from each phase, checks its budget and
revision, and reconciles image lengths and recovery samples. The
[20-phase run](resource-envelope.md#phase-verification-at-91d4e5b) passed
on macOS and Docker Linux. Engine behavior is unchanged.

With Rust 1.100.0, each debug and release xtask suite passed 304 tests
on macOS (three ignored) and 336 on Linux (one ignored). Strict Clippy
passed on both. All 19 controls were caught in each run. Reproduce with
`cargo +1.100.0 xtask mutations --case r1-envelope-phase- --toolchain 1.100.0`
and repeat with `--release`. The twelve reviewed decisions replace ten open
records. Of 12,141 decisions, 7,337 tooling records remain open, including
5,309 in the xtask binary. The 5,229 blind spots and compiler MC/DC
obligations remain separate.

Both hosts emitted the same 126-job plan and matched all 124 Unix worker
lists across profiles. It preserves the PR #115 order and adds 112 Unix
controls, giving 3,960 Linux, 3,899 macOS and 32 Windows cases per profile.
Only the new batch ran here. Hosted execution and proof transfer remain open.

The [checksum](decisions/r3-envelope-91d4e5b.sha256) identifies the local
`target/archived-proof/r3-envelope-91d4e5b.tar.zst` bundle. Fresh extraction
and `sh restore.sh` with Git, tar and Python 3.14.8 rechecked the source tree,
260 mutation command receipts, worker lists, both workload manifests, raw
samples, payload digests against the fixture and final database lengths.

### Interruption evidence at 6547de5

The previous interruption verifier accepted a scratch file before target
creation. It also allowed metadata and publication actions to execute
multiple times while sampling only their first occurrence. The updated
[interruption checks](near-cap-interruption-recovery.md#scratch-file-lifetime-at-6547de5)
passed 52 process kills and 108 repeated-recovery scenarios per host on
macOS/APFS and Docker Linux/ext4. The change affects qualification only.

The 25 source decisions include the exchange and removal edges, sampled
occurrences, survival of a pending publication, the acknowledged revision
floor and propagation of invalid control, recovery and retry evidence.
The inventory review found zero failures across 12,144 decisions. Closing
22 existing gaps leaves 7,315 open tooling records, including 5,287 in the
xtask binary. The 5,230 blind spots and compiler MC/DC remain separate.

Rust 1.100.0 debug and release each passed 306 xtask tests on macOS
(three ignored) and 338 on Linux (one ignored). Strict Clippy passed.
All 30 mutations were caught on each host in each profile. Repeat
`cargo +1.100.0 xtask mutations --case r1-cut-state- --toolchain 1.100.0`
with and without `--release`. Both hosts produced identical plans and
matched all 126 Unix worker lists. The new plan has 3,990 Linux, 3,929
macOS and 32 Windows cases per profile across 128 jobs. Hosted execution
remains pending.

The [local archive checksum](decisions/r3-cuts-6547de5.sha256) covers
`target/archived-proof/r3-cuts-6547de5.tar.zst`. Fresh extraction followed
by `sh restore.sh` with Git, tar and Python 3.14.8 replayed 388 mutation
command receipts and verified source identity, plan order, workload
manifests, raw reports, artifact hashes and expected revisions and digests.
Off-machine custody remains open.

### Resource replay at 8e8d35f

The original check accepted a changed revision in a copied log when the
inventory matched the changed files and the summary still claimed the old
revision. Live qualification and the new [offline verifier](../tools/resource-envelope/README.md#replay-saved-resource-evidence)
now check the raw samples, standalone report, worker summary and process
evidence together. Offline replay also requires the saved controller
digest and checks the source archive and worker receipt against it.

The macOS and Docker Linux release binaries each verified all six earlier
campaigns below. These were independent reads of the existing evidence.
The engine workloads retain their original revisions.

| Archive | Original hosts | Profile |
|---|---|---|
| [91d4e5b](decisions/r3-envelope-91d4e5b.sha256) | macOS and Linux | Finite envelope |
| [5693f06](decisions/r3-acquisition-5693f06.sha256) | macOS and Linux | Scheduled breadth, 32 cycles |
| [6547de5](decisions/r3-cuts-6547de5.sha256) | macOS and Linux | Interruption and repeated recovery |

At 8e8d35f, fresh envelope campaigns on both hosts passed 20 phases and
the completion record. After fresh extraction the macOS release verifier
accepted both. Independent replay also checked the source, worker manifests,
payload digests and six database lengths on each host. The [eight pins](decisions/r3-controller-pins-8e8d35f.sha256)
use paths relative to the extraction of each archive, with the earlier
three extractions grouped by workload and revision. The earlier pins
were derived after checking each archive against its committed checksum.
The [new local archive](decisions/r3-replay-8e8d35f.sha256) is
`target/archived-proof/r3-replay-8e8d35f.tar.zst`. Run `sh restore.sh`
in a fresh extraction with Git, tar and Python 3.14.8 to repeat the
independent checks including 440 mutation command receipts. Durable
off-machine custody and validation on the eventual release remain open.

Rust 1.100.0 debug and release each passed 310 xtask tests on macOS
(three ignored) and 342 on Linux (one ignored). Both strict Clippy runs
passed. All 34 mutations were caught on each host in both profiles.
Repeat `cargo +1.100.0 xtask mutations --case r1-run-bind- --toolchain 1.100.0`
with and without `--release`. The 128-job plans agreed, with 4,024 Linux,
3,963 macOS and 32 Windows cases per profile. All 126 Unix lists matched
locally. Hosted execution is pending.

The ledger adds 30 reviewed records while the inventory grew by 28
decisions. Of 12,172 decisions, 7,313 tooling records remain open,
including 5,285 in the xtask binary. There are 5,241 blind spots.
Compiler MC/DC remains separate.

### Compound images at 372ac0d

A regression reproduced acceptance of a compound campaign with complete
reports and a matching artifact inventory but no backup, restore or
compacted image. Live and offline verification now require the five
native files and compare the three copies using the hashes already
checked against disk. The [workload record](compound-resource-envelope.md#copy-verification-at-372ac0d)
covers source growth, rejection, fresh reopen, retry and final images.

The macOS and Docker Linux release verifiers each accepted the same six
prior campaigns from the [resource replay](#resource-replay-at-8e8d35f).
Both rejected an absent restored image and a one-byte change in a copy of
the Linux 6547de5 evidence even after the inventory, receipts and test pins
were recomputed. Fresh compound runs passed on both hosts. Independent
extraction checked the manifests, raw output, revisions, application
digests and file lengths, compared the copies byte for byte, and replayed
740 mutation command receipts. The macOS release verifier accepted both
fresh extractions.

The [local archive](decisions/r3-compound-372ac0d.sha256) is
`target/archived-proof/r3-compound-372ac0d.tar.zst`. Extract into an empty
directory and run `sh restore.sh` with Git, tar, cmp and Python 3.14.8.
For Rust replay, use [the saved controller pins](decisions/r3-compound-pins-372ac0d.sha256)
with `cargo +1.100.0 xtask resource-verify compound DIR --evidence-sha256 PIN`
for each extracted native directory. Off-machine proof custody remains open.

Both debug and release passed 312 xtask tests on macOS (three ignored)
and 344 on Linux (one ignored). Strict Clippy passed. All 49 new and nine
affected mutation cases were caught on both hosts in both profiles.
Repeat `cargo +1.100.0 xtask mutations --cases-file PATH --toolchain 1.100.0`
with and without `--release` using the extracted `worker/selection.txt`.
All 128 Unix worker lists matched. With 4,073 Linux, 4,012 macOS and 32
Windows cases per profile the full plan has 130 jobs. Hosted execution
remains pending.

The ledger adds 30 reviewed records and preserves the existing controls
through the compound report extraction. Of 12,177 decisions, 7,288 tooling
records remain open, including 5,260 in the xtask binary. The inventory
lists 5,247 blind spots. Compiler MC/DC remains separate.

### Resource oracles at 748a7f0

A regression reproduced acceptance of a 62 MiB restore from a 61 MiB
backup in the synthetic cycle report. The verifier now binds the first
open to the actual seed length, checks growth after the commits, and
requires the three successful maintenance lengths to agree. The driver
compares the backup with the restored and compacted files before retiring
the copies. Both maintenance modes passed all [24 cycles per mode](compound-resource-envelope.md#verified-maintenance-copies-at-748a7f0)
on macOS/APFS and Docker Linux/ext4. The same source passed all 24 breadth
phases and nine namespace cases on each host.

All 148 inventoried decisions in `xtask/src/resource_oracle.rs` now have
named source controls. This batch covers the remaining 33 decisions in
breadth digests, fresh and recovered states, cycle transitions and native
namespace diagnostics. The inventory review found zero failures among
12,177 decisions. The 7,255 remaining open records concern tooling,
including 5,227 in the xtask binary. The 5,248 blind spots and compiler
MC/DC still need separate evaluation.

Rust 1.100.0 debug and release each passed 312 xtask tests on macOS
(three ignored) and 344 on Linux (one ignored). Both strict Clippy runs
passed. All 52 new mutations were caught in each profile on each host.
Run `cargo +1.100.0 xtask mutations --case r1-resource-matrix- --toolchain 1.100.0`
with and without `--release`. Both hosts agreed on the 132-job plan of
4,125 Linux, 4,064 macOS and 32 Windows cases per profile. All 130
Unix worker lists matched. Hosted execution remains pending.

The [local archive checksum](decisions/r3-oracles-748a7f0.sha256) covers
`target/archived-proof/r3-oracles-748a7f0.tar.zst`. Extract into an empty
directory and run `sh restore.sh` with Git, tar with zstd support, shasum
and Python 3.14.8. Set `XTASK` to the absolute path of a trusted release
xtask binary for Rust replay. Optional arguments select campaign names
from the [controller pins](decisions/r3-oracle-pins-748a7f0.sha256), for
example `sh restore.sh compound-isolation-linux`. Fresh extraction checked
652 mutation command receipts, both worker plans, source and artifact hashes,
raw reports and process measurements. The macOS release verifier replayed
all six campaigns. Off-machine retention remains open.

## Resource image verification at c2c6c52

A self-consistent envelope report and inventory previously passed without
any database files. The regression first reproduced this with all six files
absent. Both live copyback and offline `resource-verify` now require the
following evidence after checking the worker inventory against disk.

| Workload | Required files and comparisons |
|---|---|
| Envelope | Match final lengths for nested, zero-tail, backup, restore, compacted and depth images to zero-based rows 9, 11, 16, 17, 18 and 19. Require identical SHA-256 for backup, restore and compaction. Reject extra entries in either data directory. |
| Resilience | Match each maintenance control to the native compacted backup. Require one file per maintenance directory and six empty recovery directories. |
| Namespace failures | Match the control to the native backup in addition to checking its 63,074,304-byte length, directory contents, source and shim. |

The hashes come from the checked inventory. Equal lengths alone cannot
detect changes to a copy. Files with no identical reference have a final
length check and the digest bound by the separate controller pin. Replay
does not open these files in the database engine.

Rust 1.100.0 passed 315 xtask tests on macOS (three ignored) and 347 on
Docker Linux (one ignored) per profile, plus strict Clippy on both hosts.
Debug and release each caught all 17 new controls and the existing
`r1-run-bind-matrix` control on each host, 72 detections total. Reproduce
with `cargo +1.100.0 xtask mutations --case r1-retained-images- --toolchain 1.100.0`
and repeat with `--case r1-run-bind-matrix`, each with and without
`--release`. Both hosts agreed on all 130 Unix worker lists and the
132-job full plan of 4,142 Linux, 4,081 macOS and 32 Windows cases per
profile. Hosted execution is pending.

The refreshed review covers 12,183 decisions in 240 files with zero scan
failures. Six new records and nine directed closures leave 7,252 open
tooling records, including 5,224 in the xtask binary. Runtime and driver
queues remain clear. The 5,256 scanner blind spots and compiler-wide
MC/DC still require separate assessment.

All six fresh envelope, resilience and namespace campaigns passed on
macOS/APFS and Docker Linux/ext4. On both hosts the three reachable copies
were identical at 66,416,640 bytes. Each host replayed two maintenance
runs, six recovery runs and nine namespace failure cases. Fresh extraction
verified the source tree, 252 mutation command receipts, worker plans,
controller pins, raw rows, process samples and artifact digests. The macOS
release verifier replayed all six extracted campaigns.

Check the [local archive digest](decisions/r3-images-c2c6c52.sha256)
against `target/archived-proof/r3-images-c2c6c52.tar.zst`. Extract into an
empty directory, compare `controllers.sha256` with the [independent pins](decisions/r3-image-pins-c2c6c52.sha256)
and run `sh restore.sh` with Git, tar with zstd, shasum and Python 3.14.8.
Set `XTASK` to the absolute path of a trusted release binary for Rust replay.
To limit disk use, select one campaign, for example
`sh restore.sh resilience-linux`. Off-machine retention remains open.

## Resource timing and sampling at 22f8911

Two regressions reproduced impossible timings in otherwise consistent
evidence. A single writer could spend more time committing than the whole
cycle took. Also, the sum of workload, compaction and reopen durations
could exceed the supervisor's elapsed time. Replay now sums commit and
acquisition times separately for each sequential lane and sums the three
non-overlapping phases across cycles. Independent lanes may overlap.
The tests cover equality, a one-nanosecond excess and totals exceeding
64 bits. The elapsed-time check is a lower bound because the driver also
performs setup, verification and teardown.

Only the two cycle runs in the isolation profile collect process-group
RSS. Replay matches their leader samples to the group samples, recalculates
peaks and overlap counts, and requires observed overlap for isolated
execution. Other reports must identify leader sampling and omit group
fields. RSS is sampled, and adding resident sizes can count shared pages
more than once.

Fresh arm64 runs used completion pacing for eight cycles, then fixed
arrivals for 16 cycles with a 500 µs reader interval and a 16 ms writer
interval per lane. Reproduce the second profile with
`cargo +1.100.0 xtask resource compound-breadth-arrivals --revision 22f89117156213ff45b01089924d86ff38679b93 --output target/timed-arrivals --arrival-period-us 500 --writer-period-us 16000 --cycles 16`
using a fresh output directory. The Docker run adds `--docker-image` with
the image recorded in its controller.

| Host and pacing | Commits | Acquisitions | Sequential phases / observed seconds | Commit p99 | Acquisition p99 |
|---|---:|---:|---:|---:|---:|
| macOS/APFS completion | 384 | 21,588 | 11.973 / 19.503 | 47.451 ms | 417 ns |
| Linux/ext4 completion | 384 | 4,257 | 12.427 / 19.266 | 83.980 ms | 1,333 ns |
| macOS/APFS scheduled | 768 | 98,304 | 25.859 / 39.632 | 36.590 ms | 750 ns |
| Linux/ext4 scheduled | 768 | 98,304 | 25.133 / 38.428 | 7.024 ms | 1,667 ns |

Scheduled writer response includes queueing, dispatch and service.
On macOS the p99 response was 285.944 ms, queue wait p99 was 249.780 ms
and 398 writes finished after their offered window. Docker Linux measured
11.679 ms, zero queue wait at p99 and no late completions. These are
single-run observations. Service budget approval and deployment testing
remain open. The isolated process groups peaked at 179,824 KiB on macOS
(320 of 947 samples with overlap) and 175,008 KiB on Linux (296 of 939).

Rust 1.100.0 debug and release each passed 320 xtask tests on macOS
(three ignored) and 352 on Linux (one ignored). Strict Clippy passed on
both hosts. Both profiles on each host detected the 28 new
`r1-resource-clock-` mutations and the updated `r1-schedule-check-workload-ns`
control, 116 detections in all. Use `cargo +1.100.0 xtask mutations --case r1-resource-clock- --toolchain 1.100.0`
and repeat for the updated control with and without `--release`.
Both hosts agreed on the 134-job plan with 4,109 macOS, 4,170 Linux and
32 Windows cases per profile. All 132 Unix lists matched. Hosted
execution is pending. The review of 12,183 decisions in 240 files had
zero scan failures, 7,242 open tooling records (5,214 in the xtask binary)
and 5,260 scanner blind spots. Runtime and driver queues remain clear.
Compiler-wide MC/DC is still unmeasured.

The [local archive checksum](decisions/r3-timing-22f8911.sha256) covers
`target/archived-proof/r3-timing-22f8911.tar.zst`. Fresh extraction verified
392 mutation command receipts, source and worker plans, raw observations,
artifact hashes and all six Rust replays. Extract into an empty directory,
compare `controllers.sha256` with the [controller pins](decisions/r3-timing-pins-22f8911.sha256)
and run `sh restore.sh` with Git, tar with zstd, shasum and Python 3.14.8.
Set `XTASK` to a trusted absolute release binary path for Rust verification.
Select a single campaign with e.g. `sh restore.sh compound-isolation-linux`.
Off-machine retention remains open.

## Writer rate sweep at 22f8911

The [writer queue and flush study](compound-resource-envelope.md#writer-queue-and-flush-attribution-at-22f8911)
repeated four offered rates on arm64 macOS/APFS and compared Docker
Linux/ext4. At 187.5 writes/s the median macOS run had 286.201 ms
writer response p99. Across three runs 2,137 of 2,304 writes queued.
The isolated diagnostic build measured 79–82% of serialized preparation
and publication time in three file syncs on macOS. The final state-lock
wait stayed below 0.4 µs at p99. All 22 archived campaigns replayed,
including independent scans of 1,430 current and retained views. The
[trial data](decisions/r3-writer-sweep-22f8911.csv) retain all outliers.

This R3 checkpoint changes no engine or acknowledgment behavior. The
next performance comparison should test application transaction sizes
at a fixed offered edit rate and distinguish transaction latency from
per-edit queueing. Deployment hardware, a continuous workload, accepted
budgets and off-machine evidence custody remain open.

## Application batching at 27f5d34

The [fixed-rate comparison](compound-resource-envelope.md#application-transaction-batching-at-27f5d34)
completed 36 trials on macOS/APFS and Docker Linux/ext4. At 187.5 edits/s
on macOS the median trial's edit response p99 dropped from 240.280 ms
to 59.357 ms with two edits per transaction, including the time to fill
the batch. Single-edit transactions won at 75 edits/s on macOS and both
Linux rates. Four edits per transaction reduced append bytes by 72.6%
at the cost of a shared acknowledgment and higher response latency
than pairs. The benchmark adds no runtime API or automatic batching.

Independent replay verified all 8,064 committed revisions and 2,340
final current and retained views. The R1 review still has 7,242 open
tooling records and zero open runtime or driver records. The new
benchmark is test-only. It is outside the production decision inventory.
Continuous load with varying arrivals, deployment targets, accepted
budgets and off-machine evidence retention remain open.

### Continuous maintenance trials at c56b4ab

R3 now includes [36 continuous-arrival trials](compound-resource-envelope.md#continuous-arrivals-through-offline-compaction-at-c56b4ab)
on macOS/APFS and Docker Linux/ext4. Independent replay verified 288
maintenance cycles and fully scanned 2,340 final views. At 75 edits/s
every batch size fell behind when compacting every 48 edits. At 37.5
edits/s batches of two and four drained within the arrival window.
The archive remains local. Deployment cadence, longer runs on intended
hardware, agreed latency budgets and off-machine custody remain open.

### Odin binding generation at 75b6ba2

The [generator tests](../xtask/src/odin.rs) and `ODIN-GEN-` entries in
the [ledger](decisions/current-scope.json) cover all 24 inventoried
decisions in this module. No generator or emitted ABI changed.

| Records | Evidence |
|---|---|
| 7 iterator pairs | The checked-in binding requires the complete handle, record, field, regex, constant, declaration and parameter sequences through exhaustion. |
| 9 other binary pairs | The real header includes the allocator and all records. A minimal header omits them. A mixed signature selects handles, records and scalars. Void and parameterized declarations exercise both argument paths. Check mode rejects drift without writing and generation repairs it. The three nested pattern records share their enclosing if witnesses. |
| 4 matches | Options limits, allocator and ordinary fields exercise all record arms. Mixed signatures cover both valid handle depths, all four scalar types and scalar and pointer output. Invalid depth, opaque by value and unknown scalar cases require distinct errors. |
| 4 propagation records | A malformed callback reaches the argument parser and generator errors. Missing header and missing output directory each yield an I/O error. Existing output survives input and parse failures. The same fixture succeeds after repairs. |

Rust 1.100.0 strict Clippy passed on macOS arm64 and Docker Linux arm64.
The all-feature xtask binary suite passed in each of debug and release
with 313 passes and three ignored on macOS, 345 passes and one ignored
on Linux. Each host and profile passed four exact baselines and caught
all 31 mutations. Replay checked all 124 expected test failures against
the named tests, exit codes, process cleanup and raw output. Both hosts
produced identical full plans with 4,140 macOS, 4,201 Linux and 32 Windows
cases per profile. Comparing this commit with its parent also selected
all 134 jobs because the planner treats xtask sources as shared inputs.
Hosted execution remains pending.

```sh
cargo +1.100.0 test --offline --locked -p xtask --all-features --bin xtask
cargo +1.100.0 xtask mutations --case r1-odin-gen- --toolchain 1.100.0
```

Repeat both commands with `--release`. The isolated test repositories
used local fixture commits sharing the exact source tree of `75b6ba2`.
Verify the [checksum](decisions/r1-odin-75b6ba2.sha256) against
`target/archived-proof/r1-odin-75b6ba2.tar.zst`. Extract into an empty
directory and run `sh restore.sh` with Git, shasum, tar and Node.js 26.
Fresh extraction reproduced the tree and receipt checks. Custody is local.

Reconciliation of 12,183 records in 240 files had zero scan failures.
7,218 tooling records remain open, including 5,190 in the xtask binary.
Runtime and driver queues remain clear. The 5,260 scanner blind spots,
including decisions inside macros, remain separate. Compiler-wide MC/DC
is unmeasured.

### Parent coverage verdicts at 913f23b

The [per-executable coverage runner](coverage-executables.md#parent-test-verdicts-at-913f23b)
now requires a complete final stdout summary. The regression demonstrated
that stderr alone could previously supply a positive count. The
`COV-PARENT-` ledger controls cover 13 source decisions. Ten propagation
controls exercise absent, malformed and overflowing final summaries,
malformed and overflowing nested summaries, directory open and iteration
errors, bad filename encoding, missing metadata and the caller's
summary error. The three pairs cover nested iteration, regular file
versus symlink and empty versus nonempty execution.

On macOS and Docker Linux arm64, Rust 1.100.0 strict Clippy and both
profiles of the all-feature xtask binary suite passed. Each profile had
315 passes and three ignored on macOS, 347 passes and one ignored on
Linux. Early mutation trials exposed ambiguous panic output when a test
printed a literal verdict. The fixture now escapes that diagnostic. The
final four campaigns each passed three exact baselines and detected all
16 mutations, including the old stderr concatenation. Reproduce with
`cargo +1.100.0 xtask mutations --case r1-cov-parent- --toolchain 1.100.0`
and repeat with `--release`. Both full plans and the parent comparison
matched across 134 jobs with 4,156 macOS, 4,217 Linux and 32 Windows
cases per profile. Hosted execution is pending.

The [local archive checksum](decisions/r1-cov-913f23b.sha256) covers
`target/archived-proof/r1-cov-913f23b.tar.zst`. Extract into an empty
directory on macOS arm64 and run `sh restore.sh` with Git, shasum, tar,
Node.js 26 and the LLVM tools for `nightly-2026-10-09`. Fresh extraction
verified the commit tree against the isolated fixture source, all 64
mutation verdicts and both plans. Remerging the saved parent profiles
with their exact objects reproduced both complete LLVM exports. The
separate summary check compares integer counts exactly and allows
floating-point rounding of derived percentages during JSON conversion.

The inventory now has 12,184 records in 240 files, 5,259 scanner blind
spots and zero scan failures. The changed implementation added one net
record and qualified 13, leaving 7,206 tooling records open, including
5,178 in the xtask binary. Runtime and driver queues remain clear.
Compiler-wide MC/DC and off-machine evidence custody remain open.

### Coverage artifact selection at 5cbca9b

[Artifact identity and harness selection](coverage-executables.md#artifact-identity-and-harness-selection-at-5cbca9b)
now rejects conflicting rows for the same executable in either order.
The live macOS run matched 89 objects across eight packages to Cargo
output and identified all 68 test targets. Two selected parent reports
replayed from the exact binaries and raw profiles. The remaining 66
eligible targets were inventoried only.

Rust 1.100.0 strict Clippy and the all-feature xtask binary suite passed
on macOS and Docker Linux arm64 in the isolated source trees. Each of
debug and release passed 318 tests on macOS with three ignored and 350
on Linux with one ignored. Each host and profile passed four exact
baselines and caught 33 mutations. Run
`cargo +1.100.0 xtask mutations --case r1-cov-select- --toolchain 1.100.0`
and repeat with `--release`. Full plans on both hosts and the comparison
to the parent commit matched across 136 jobs, covering 4,189 macOS,
4,250 Linux and 32 Windows cases per profile. Hosted execution remains
deferred.

Verify the [checksum](decisions/r1-select-5cbca9b.sha256) of
`target/archived-proof/r1-select-5cbca9b.tar.zst`. Extract into an empty
directory on macOS arm64 and run `sh restore.sh` with Git, shasum, tar,
Node.js 26 and the LLVM tools for `nightly-2026-10-09`. Fresh extraction
checked the exact tree, 132 verdicts, campaign plans, saved artifacts
and both LLVM exports. The live pass also hashed all original build
paths. Replay uses the archived copies. Custody remains local.

Reconciliation found 12,190 decisions in 240 files with zero failures
and 5,260 scanner blind spots. Six net new records and 30 controls
(13 directed pairs and 17 propagation controls) leave 7,182 tooling
records open, including 5,154 in the xtask binary. The previous 13
parent controls were rebound by owner, kind and exact condition text.
Their earlier mutation results retain their original source scope.
Runtime and driver queues remain clear. Compiler-wide MC/DC is unmeasured.

### Parent workspace replay and automation

The [full run](coverage-executables.md#full-workspace-run-at-6f81e7b)
at `6f81e7b` executed all 68 eligible objects with 1,442 passing tests
and 20 ignored. Its degraded result retains six empty test runs and
nine empty production scopes. All 62 nonempty parent exports replayed.
The [macro follow-up](coverage-executables.md#macro-parent-follow-up-at-9b3db51)
closed the four missed outcomes on that executable only. Both archives
are local. The new test modules changed two file digests and temporarily
reopened 14 historical runtime records.

### Coverage replay at 736fd9c

The [private Rust verifier](coverage-executables.md#rust-replay-at-736fd9c)
reproduced both archived tables and rejected 12 altered inputs. The
workspace still has 15 unqualified objects. Candidate planning, resumable
execution and cross-receipt audit remain [proposals](qualification-automation.md).

The production portions of [model](decisions/model-derive-current.md)
and [resolution](decisions/resolution-derive-current.md) match the earlier
files byte for byte. After reviewing eight and six rows respectively,
we added scoped bindings for the test-only changes. All 108 macro decision
IDs, dispositions and historical row lists match the earlier review.

The inventory now finds 12,357 decisions in 241 files and 5,341 scanner
blind spots. The verifier adds 167 open tooling records, bringing the
total to 7,349 including 5,321 in the xtask binary. Runtime and driver
queues are clear. Compiler-wide MC/DC remains unmeasured.

### Parent coverage at 4f9f435

The [full workspace rerun](coverage-executables.md#full-workspace-at-4f9f435)
measured 56 of 68 parent executables after adding typed and task tests.
All 65 nonempty exports replayed after local restoration. Twelve parents
remain unqualified. Check the Linux-only suite on Linux and account for
child executions, macro compilation and excluded tooling separately.
The decision inventory is unchanged. Both new archives await independent
storage and restore. These results do not establish compiler-wide MC/DC.

### Linux parent replay at 4f9f435

The [Docker Linux arm64 run](coverage-executables.md#docker-linux-arm64-at-4f9f435)
passed the three Linux architecture tests in both stable profiles and
measured that parent on pinned nightly. Linux measured 57 of 68 parents.
The 11 common gaps across Linux and macOS are the benchmark and file
worker plus nine parents with no mapped production scope. Keep child
processes, compile-time macros and excluded tool code separate. All 66
nonempty Linux exports replayed after local restoration. This adds no
compiler-wide MC/DC claim or new architecture support.

### Verifier decision controls at 4438380

The [decision table and rerun commands](coverage-executables.md#coverage-replay-controls-at-4438380)
bind 12 directed pairs, two complete matches and 12 error propagation
records to six tests. Rust 1.100.0 strict Clippy passed for all xtask
targets with all features. Each profile passed 326 xtask binary tests
on macOS arm64 (three ignored) and 358 on Docker Linux arm64 (one
ignored). Each of the four runs passed all six exact baselines and caught
all 28 mutations by failure of the expected test. Full plans matched
across 136 jobs with 4,217 macOS, 4,278 Linux and 32 Windows cases per
profile. These job counts describe selection. Only the new Unix controls
ran in this batch.

Check the [archive checksum](decisions/r1-verifier-4438380.sha256) for
`target/archived-proof/r1-verifier-4438380.tar.zst`. Extract into a fresh
directory and run `sh restore.sh` with Git, tar, shasum and Node.js 26.
Local restoration checked the source tree, copied files, plans, process
records, output lengths, baselines, all 112 mutation verdicts and
cleanup. The two temporary Git fixtures have independent commit IDs
and the same tree as the committed revision. Custody remains local.

The inventory found 12,357 decisions in 241 files, 5,341 scanner blind
spots and zero failures. Exactly 26 open tooling records gained controls.
The remaining 12,331 decision IDs, dispositions, control bindings and
historical rows match the prior inventory. The open tooling queue is
7,323 including 5,295 in the xtask binary and 141 in its coverage
verifier. Runtime and driver queues remain clear. Compiler-wide MC/DC
is still unmeasured.

### Frozen qualification plans at a3a7889

The [private plan commands](qualification-automation.md#freeze-and-verify-a-plan)
bind the R1 matrix, native Windows publication selection and Rust coverage
requirements to a commit. Arm64 macOS and Docker Linux produced identical
plans for a clean fixture with the candidate tree, an explicit comparison
to its parent, an empty comparison, and the prior commit while the fixture
remained checked out. The full plan matched the previous planner across
136 jobs, including the order of all case names. The comparison involving
shared planner code selected all R1 shards without forcing the separate
Windows publication or coverage campaigns. The empty comparison selected
zero jobs. No hosted workflow or execution policy changed.

Strict Clippy and all-feature xtask binary tests passed on Rust 1.100.0
in the isolated trees. Debug and release each passed 330 tests on macOS
(three ignored) and 362 on Linux (one ignored). The four new tests cover
dirty and advanced checkouts, case changes and shared inputs, malformed
bindings, pin drift, missing, extra and linked entries, and a reordered
list with a recomputed digest. The inventory now records 12,399 decisions
across 242 files, 5,360 scanner blind spots and zero failures. The 18
existing planner controls were rebound by exact condition text, kind and
owner after their offsets moved. Their earlier execution evidence keeps
its original scope. The tooling queue increased by 42 to 7,365, including
5,337 in the xtask binary. Runtime and driver queues remain clear.

Verify the [archive checksum](decisions/r1-plan-a3a7889.sha256) against
`target/archived-proof/r1-plan-a3a7889.tar.zst`. Extract into a fresh
directory and run `sh restore.sh` with Git, tar, shasum and cached Rust
1.100.0 dependencies. Fresh local extraction rebuilt the planner and
verified all four fixture plans plus the full plan for the actual commit
`a3a78895b40b16952e166082b20448fb3a94c581` with 14 lockfiles and plan
SHA-256 `7904b13af7b8df81e639a9573a8a81455f484fa25735cd8af01be82c56d29cfe`.
The plans establish work selection only. Execution, receipt audit and
off-machine restoration remain open.

### Local R1 execution at 23711fa

The [local run and audit commands](qualification-automation.md#run-and-audit-local-r1-jobs)
recheck the plan and saved mutation evidence before reusing an attempt.
This checkpoint exercised two real file replacement controls on macOS
and Docker Linux arm64. To isolate a small comparison, the test used
a synthetic base with one extra comment in `src/storage/replacement.rs`.
The candidate fixture `4830f5a62a5fac3a49d8de7dc2c5bfff554bd5cf` shared
the exact tree of `23711fa`. Both hosts produced the same four-job plan.

Each host ran debug, reused the verified result, then rejected a missing
release job, changed list, altered failure verdict, damaged completion
record and a simulated interruption. The latter was a partial second
attempt directory without a completion record. A reasoned retry preserved
both previous attempts and ran debug again. Resuming all local jobs ran
only release. Final audit and repeat resume returned identical reports.
The six successful campaigns recorded twelve mutation detections. Nine
additional macOS tests changed evidence and updated its local checksum.
All failed replay for the expected identity, selection, result or command
mismatch. The original evidence passed again after restoration.

Rust 1.100.0 strict Clippy passed on both hosts. Each profile passed
333 xtask binary tests on macOS with three ignored and 365 on Linux
with one ignored. The inventory recorded 12,483 decisions in 244 files,
5,429 scanner blind spots and zero failures. All 3,520 existing control
names remain bound. The new tooling adds 84 open records for a total of
7,449 including 5,421 in the xtask binary. Runtime and driver queues are
clear. Compiler-wide MC/DC remains unmeasured.

Check the [archive digest](decisions/r1-resume-23711fa.sha256) against
`target/archived-proof/r1-resume-23711fa.tar.zst`. Extract into an empty
directory and run `sh restore.sh` with Git, tar, shasum and Node.js 26.
Fresh local extraction checked both trees, runner hashes, plans, attempt
records, copied source hashes, command counts, exit codes, streams,
cleanup and test failures. This archive check does not execute saved
binaries. Independent storage, cross-host audit, Windows workers and
coverage integration remain open. No hosted workflow was changed.

## Cross-host R1 replay at e9725c2

The private [Unix receipt verifier](qualification-automation.md#replay-two-archived-unix-workers)
reconstructed both debug and release jobs per host from the earlier
[resume fixture](decisions/r1-resume-23711fa.sha256). The fixture uses a
synthetic comparison commit. Both macOS arm64 and Docker Linux arm64
produced byte-identical reports for the same four archived jobs, with
debug attempt three and release attempt one on each host. This checks
saved evidence without rerunning mutations. The fixture has no scheduled
Windows or coverage jobs.

On macOS, eight separate changes failed replay as expected. These were
a changed report, missing job, extra job, missing intermediate attempt,
swapped runner, same-length change to a baseline verdict, changed source
hash and inconsistent device. Restoring the inputs reproduced the report.

Rust 1.100.0 strict Clippy passed on both hosts. In each of debug and
release, the xtask binary passed 334 tests on macOS with three ignored and
366 on Linux with one ignored. Inventory reconciliation found 12,515
decisions in 245 files, 5,453 scanner blind spots and zero failures.
The 32 new tooling records bring the open tooling count to 7,481 including
5,453 in the xtask binary. Runtime and driver queues remain clear.
Compiler-wide MC/DC remains unmeasured.

Verify the [archive checksum](decisions/r1-hosts-e9725c2.sha256) in
`target/archived-proof`. Extract into an empty directory and run
`sh restore.sh` with Git, tar, jq and shasum. Fresh local restoration
checked the source tree, historical Git pack, logs and matching reports.
To repeat the checks, extract the verified earlier resume archive into
`proof/` alongside the scripts and run `bash "$PWD/check-both" mac` on
macOS with the locked dependencies cached. The Docker script records the
local image and cache volume used on Linux. Independent NAS custody,
Windows receipt replay and combined coverage verification remain open.

## Native parent comparison at 35ae6dd

The new [coverage comparison](coverage-executables.md#compare-two-full-native-replays)
checks the two saved verifier receipts and their pinned full collectors.
The four Rust 1.100.0 debug and release builds across macOS arm64 and
Docker Linux arm64 returned identical JSON. A separate comparison against
both historical CSVs reproduced the exact per-label gaps across 68 targets.
The command exited 1 as required. Eleven targets were unqualified on both
hosts, with an additional empty test on macOS. The macOS fixture commit
and dirty verifier checkout prevent exact clean qualification as well.
This comparison reuses the prior native LLVM replays at `4f9f435`.

Eleven altered input pairs failed before report emission on macOS.
Two broke the replay or collector digest. Nine recomputed both pins
after changing selection, mode, compiler host, result membership
(omission or duplicate), row status, measured count, source inventory
or labels. Both original digests come from the checksummed archives.

The initial scratch repositories lacked HEAD. Five tests on each host
failed when Git exited 128. Committing the identical source tree in each
scratch repository fixed the setup. Strict Clippy passed and the xtask
binary passed 336 tests on macOS with three ignored and 368 on Linux
with one ignored per profile. Inventory reconciliation found 12,548
decisions in 246 files, 5,478 scanner blind spots and zero failures.
The new comparator adds 33 open tooling records, bringing the total to
7,514 including 5,486 in the xtask binary. Runtime and driver queues
remain clear. Compiler MC/DC remains unmeasured.

Verify the [archive digest](decisions/r1-coverage-pair-35ae6dd.sha256) in
`target/archived-proof`. Extract into a fresh directory and run
`sh restore.sh` with Git, shasum, tar and Node.js. This checks the source
tree, pinned receipt copies, logs, four reports and both CSVs. To rebuild
with cached locked dependencies, run `bash "$PWD/check" mac` on macOS.
The Docker script records the local Linux cache volume and image.
Independent storage, resolving the missing parent measurements, Windows
receipt verification and a combined candidate gate remain open.

## Benchmark and worker parents at 31d9322

The [two new parent suites](coverage-executables.md#benchmark-and-file-worker-parents-at-31d9322)
ran three tests under Rust 1.100.0 in each profile on macOS and Docker
Linux arm64. Strict Clippy passed on both hosts. All 126 driver decision
records for these files matched the previous inventory exactly. The
[updated source pins](decisions/command-line.md#additional-test-only-source-pins)
retain the prior classifications. Reconciliation still has zero runtime
or driver gaps and 7,514 open tooling records.

Both complete instrumented workspace runs used clean commit `31d9322d`.
The [paired comparison](decisions/r1-coverage-31d9322.json) verified the
same 68 labels as before. Only benchmark and file-worker moved from empty
tests to measured parents. No test executable failed in the final runs.
Linux measured 59 and macOS measured 58. Fresh extraction checked 6,779
Linux and 6,730 macOS manifest entries. Native replays reproduced all
68 Linux and 67 macOS exports, both CSVs and both summaries. A rebuilt
verifier reproduced the paired JSON. Copies remain local pending NAS
custody.

The nine shared empty production scopes involve subprocess, macro and
tooling work. Next, track the executed children and compiler processes
separately and keep the excluded tooling scope explicit. The Linux
architecture harness is still empty on macOS. Neither host has a
complete parent set. Compiler MC/DC, Windows receipts and combined
release acceptance remain open.

## Direct CLI children at 79aab53

[Three independent child reports](coverage-executables.md#direct-cli-replay-at-79aab53)
now account for 41 direct launches per host. All seven selected parent
tests passed on both arm64 hosts. The parent collector still returns 1
because the three integration harnesses have empty production scopes.
The verifier with `--require-children` succeeded on each host and again
after restoring the archives. Local restoration checked 1,921 macOS and
1,922 Docker Linux manifest entries. Both rebuilt verifiers reproduced
the original summary, CSV and child report byte for byte.

An altered macOS copy rejected a missing launch, symlink, extra launch
and changed path. Rewriting both saved launch maps and recomputing the
campaign pin still rejected a different application's executable path
and a substituted PID. Restoring the originals reproduced the report.

Rust 1.100.0 strict Clippy passed for xtask and both applications.
Each profile passed 33 filtered xtask coverage tests per host plus
13 CLI and diagnostics tests on macOS and 14 on Linux with one ignored.
Inventory reconciliation found 12,604 decisions in 247 files, 5,498
scanner blind spots and zero failures. The 69 existing coverage controls
retain their selectors with updated source offsets. The open tooling
count is 7,570 including 5,542 in the xtask binary. Runtime and driver
queues remain clear. This was a targeted run and did not replace the
full parent campaign. Compiler and tooling attribution, a combined
candidate gate, Windows receipts and independent custody remain open.

## Separate tooling replay at 85036e2

The [xtask parent report](coverage-executables.md#separate-xtask-reports-at-85036e2)
reuses both full collections at `31d9322`. Native replays from clean
`85036e2` reproduced the original production summaries and CSVs. The
separate reports include compiler-mapped inline test code. The commands
harness had no mapped branch outcomes. Tooling child attribution and
compiler subprocess evidence remain open.

Strict Clippy passed. All 35 filtered coverage tests passed in debug and
release test runs on macOS and Docker Linux arm64. The two new fixtures
initially omitted the LLVM totals object. Correcting the fixtures kept
the export checks intact. Both hosts caught `r1-cov-replay-prefix` and
`r1-cov-replay-parent` in debug and release after extracting the shared
checkout path resolver. All 26 existing verifier selectors were rebound.
Reconciliation recorded 12,638 decisions in 248 files, 5,517 scanner
blind spots and zero failures. The tooling queue grew by 34 to 7,604
including 5,576 in the xtask binary. Driver and runtime queues remain
clear. Compiler-wide MC/DC remains unmeasured.

Verify the [archive checksum](decisions/r1-tooling-85036e2.sha256)
under `target/archived-proof`, extract into an empty directory and run
`sh restore.sh` with Git, shasum, tar, jq and Node.js. Fresh restoration
checked 185 entries and independently recalculated all six file tables
and their totals from raw LLVM summaries. The underlying objects and
profiles remain in the earlier two platform archives. Independent NAS
custody is pending. The next shared tooling target is replica progress
reporting. Linux quota orchestration warrants its own native checks.

### Replica progress rollback at 62e31b1

Two regressions reproduced on the observer at `a96f1c6`. The first allowed
a source at 3 to reach ship despite a saved observation at 4. The second
accepted a poll at 3 between source descriptions at 4 and 5. The observer
now checks the prior before invoking the CLI operation and checks the
operation revision before accepting the follower receipt. The guard cannot
undo a ship that already ran. See [replica progress](replica-progress.md).

| Directed control | Reject | Accept |
|---|---|---|
| `r1-progress-identity` | Different file identity at 4 | Same enrollment at 4 |
| `r1-progress-prior` | Saved 4, initial 3, no export | Saved 4, initial 4 or 5 |
| `r1-progress-operation` | Initial 4, poll or ship 3 | Initial 4, operation 4 or 5, final 5 |

On macOS arm64 and Docker Linux arm64, Rust 1.100.0 passed all 31 focused
observer and mutation tests in each profile and all-target xtask Clippy
with warnings denied. The separately invoked authenticated release fixture
passed on both trees on both hosts. Following the dropped reply, reopening
reported 3/3, then 4/3 and 4/4 for local/follower progress. Two refused
polls returned no fresh follower revision. The Unix fixture runs detached.
The final observer, CLI and fixture hashes match the corresponding builds
in the clean checkouts. No native Windows run is claimed.

The focused macOS parent profile measured 176/298 branch outcomes before
and 190/308 after in `xtask/src/replica_progress.rs` with nightly-2026-10-09.
These runs exclude the authenticated fixture. A shared target directory
reused the old executable across checkouts. Discarding that run and using
separate targets yielded 10 and 13 passing tests, distinct executable hashes
and a single matching file per LLVM summary. This measures branch outcomes
only. Compiler-wide MC/DC remains unmeasured.

Source reconciliation found 12,642 decisions across 248 files, 5,517
scanner blind spots and zero failures. Four additional decisions and three
directed pairs leave 7,605 tooling gaps including 5,577 in the xtask binary.
Runtime and driver queues remain clear.

All three named mutants failed their exact assertion after passing baselines
on both hosts in debug and release (12/12). From a clean checkout run
`target/release/xtask mutations --case r1-progress- --toolchain 1.100.0`
and repeat with `--release`. Verify the [archive checksum](decisions/r1-progress-62e31b1.sha256)
under `target/archived-proof`, extract into an empty directory and run
`sh restore.sh` with Git, jq, tar and shasum. Fresh restoration checked
383 entries, both source trees, the observed progress transitions, binary
identities and all mutant verdicts. Re-exporting both restored profiles
with their matching objects reproduced the LLVM summaries byte for byte.
Independent NAS custody remains pending.

### Linux quota cleanup at f470c76

Four failures reproduced in the [quota controller](native-quota.md).
An incomplete loop row allowed scratch removal, conflicting rows identified
one device with two backing paths, a failed mount query still allowed detach,
and an association that appeared after unmount could become a detach target.
Cleanup now validates every row, requires an unambiguous mount query and
checks the remaining devices against the original ownership list. A timeout
after an identity-checked unmount still permits independent retirement.

| Linux control under `r1-quota-` | Evidence |
|---|---|
| `absence-mount`, `absence-loop` | Holding either resource absent, vary the other. Both absent stops after one observation. All three other combinations exhaust ten rounds and retain scratch. |
| `remove` | Only verified absence removes the owned directory. |
| `exit` | Quiet exit 1 reports absence. Exit 0 needs a mount report. Diagnostics, contradictory output and exit 2 reject. |
| `backing` | Matching and unrelated rows select only the owned loop. Partial and duplicate rows reject. |
| `changed` | A stable device can detach. Changing loop7 to loop8 stops detach. |

Docker Linux arm64 on Rust 1.100.0 passed 58 focused tests per profile,
all-target xtask Clippy with warnings denied and 12/12 mutation verdicts.
Reproduce with `target/release/xtask mutations --case r1-quota- --toolchain 1.100.0`
in a clean Linux checkout, then repeat with `--release`. macOS passed 33
planner and mutation tests. Linux verified the macOS plan against parent
`ddf8b4f`. Each new case appears in one Ubuntu list with both profiles.
The shared xtask path rule selects all 136 Unix profile jobs for this diff.
Plan verification does not establish execution of those jobs.

Focused nightly-2026-11-01 parent profiles went from 30 to 36 passing tests.
Mapped branch outcomes in `quota_host.rs` moved from 56/312 to 67/310.
`quota_oracle.rs` stayed at 92/114. Source reconciliation counted 12,642
decisions, 248 files, 5,520 scanner blind spots and zero failures. Six
directed records leave 7,599 tooling gaps including 5,571 in the xtask
binary. Runtime and driver queues remain clear. Compiler MC/DC is open.

Verify the [archive checksum](decisions/r1-quota-f470c76.sha256) under
`target/archived-proof`, extract into an empty directory and run
`sh restore.sh` with Git, tar, shasum and jq. Fresh restoration checked
264 entries, source trees, plan lists and both sets of verdicts. Re-export
with the matching Linux LLVM tools reproduced both summaries byte for byte.
These unprivileged tests use simulated device responses and real temporary
directories. The privileged ext4 quota and writeback suite at this revision
and independent NAS custody remain open.

### Windows coordinator replay at fcfa926

The private [Windows verifier](qualification-automation.md#replay-windows-coordinator-jobs-on-unix)
replayed [the hosted coordinator jobs](#hosted-mutation-receipts-at-20d26b0)
for `20d26b0a7200ad142d37010d50dea027dfb4e38b` on macOS and Docker
Linux arm64. The commit predates frozen plans. With verifier `fcfa926`
and no base, `qualify plan` produced reconstructed plan SHA-256
`d3334b19757d127a45170bff5f08c1f949b31c67ec1c59c2d8ef801d78fc5bc2`.
Use `--reconstructed-plan` for this historical replay.

| Original artifact | ZIP SHA-256 | Extracted mutations/evidence.json SHA-256 |
|---|---|---|
| [Debug](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49083652052/artifacts/16662779564) | `763f6e6f8f2a3018e1034a8defc17a84054de8fc2f77f92c4fbb9f19991e6715` | `736e92d83084bff828d42131f5c10fd9d621d44a2d94e40de62458fd85ad3389` |
| [Release](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49083652052/artifacts/16663704206) | `1f0176818a1bf657b05511e2628f1dbb76caf680a90202c27e50fdb4f2176d9e` | `2f2b63aaed92e6e28743bf1890b9aec53ae6be8d4e3a5e9ecc6448b565ec3b67` |

Each profile matched 1,383 source files, 32 controls, 64 test binaries,
137 command records and 404 artifact files. Both replays produced the same
report. On each replay host, Rust 1.100.0 passed 46 focused tests in each
profile and xtask Clippy with warnings denied. macOS rejected 13 altered
inputs covering pins, commit, file inventory, case order, timeout, cleanup,
arguments, streams, assertion, binary and source hashes, missing results and
extra commands. The assertion control recalculated the stream and evidence
hashes. The two runner hashes are reported separately. Original worker
executables were absent. No new native Windows execution is claimed.

Source reconciliation found 12,697 decisions in 250 files, 5,562 scanner
blind spots and zero failures. The verifier adds 55 net tooling gaps,
bringing the total to 7,654 including 5,626 in the xtask binary. Runtime
and driver queues remain clear. Compiler-wide MC/DC remains unmeasured.

Check the [replay archive](decisions/r1-win-replay-fcfa926.sha256) under
`target/archived-proof`, extract into an empty directory and run
`sh restore.sh` with Git, tar, jq and shasum. Fresh restoration verified
96 entries including both Git trees, plan files, report agreement and
all rejection results. The original ZIPs remain under `current/` in
[the earlier archive](decisions/hosted-r1-20d26b0.sha256). Independent
NAS custody, Windows logical publication replay and combined acceptance
of a single release candidate remain open.

### Windows publication replay at 21217a8

[Publication replay](qualification-automation.md#replay-windows-logical-publication-on-unix)
verified the [Windows MSVC job](decisions/native-logical-publication.md#windows-publication-mutation-qualification)
at `d61ee94396314231aa5016da01670ff754ccc4f6`. The original ZIP matched
[its checksum](decisions/windows-logical-publication-d61ee94.sha256).
Use verifier `21217a8` and `qualify plan` without a base, then pass
`--reconstructed-plan` and the following pins to `qualify verify-windows`.

| Input | SHA-256 |
|---|---|
| Reconstructed plan | `945d3fd5a910de7d064084c9742ebbb17ba4bca22155108ba5c99830aa90c70d` |
| Publication evidence.json | `f6195a5658da85f0ee212fddf7379a34e9529f094c5774b21e4cca499513f2c4` |

The two publication cases check canonical source and staging parent
failures. Both profiles matched all four baselines and four mutants in
total, eight test executable hashes, 17 process records and 47 files.
The source inventory matched all 1,285 files. Twelve altered copies were
rejected for incorrect pin, profiles, order, selection, tree, cleanup,
arguments, patch, executable, assertion, missing result and extra command.
The assertion control updated the log hash, claimed assertion and evidence
pin together.

On macOS and Docker Linux arm64, Rust 1.100.0 passed 49 focused tests
in each profile and xtask Clippy with warnings denied. Both hosts also
replayed [the coordinator artifacts](#windows-coordinator-replay-at-fcfa926)
at `20d26b0` with the new verifier. For that separate revision the new
reconstructed plan hash is
`85ed2d123273ab482a95ccfbef07412ff06273dbc9693d9d7c5743f2489c1123`.
Reports matched byte for byte across hosts for each revision. These
historical runs cannot be combined into one candidate. Original runner
binaries remain unavailable. No new native Windows execution is claimed.

Source reconciliation found 12,716 decisions in 250 files, 5,570 scanner
blind spots and zero failures. The verifier adds 19 net tooling gaps,
bringing the queue to 7,673 including 5,645 in the xtask binary. Runtime
and driver queues remain clear. Compiler-wide MC/DC remains unmeasured.

Verify the [local archive](decisions/r1-win-publication-21217a8.sha256)
under `target/archived-proof`, extract into an empty directory and run
`sh restore.sh` with Git, tar, shasum and jq. Fresh restoration checked
265 entries, both historical trees, the verifier tree, plan files,
report agreement and the rejection count. Original artifacts remain in
their respective earlier archives. Independent NAS custody and combined
candidate acceptance remain open.

### Scheduled evidence index at 60be0a3

The [bundle verifier](qualification-automation.md#verify-one-scheduled-bundle)
recomputes a frozen schedule from Git, checks every plan file and binds
the required mutation and parent coverage inputs to one revision.
A passing affected schedule qualifies only its selected jobs. Full
candidate acceptance still needs all scheduled inputs and the other
release gates.

Both arm64 hosts produced byte-identical indexes for each historical
fixture with Rust 1.100.0. macOS and Docker Linux each passed Clippy
and 51 focused xtask tests in debug and again in release.

| Frozen source | Input | Verdict on each host |
|---|---|---|
| `4830f5a` against `0ef5f3d` | Four scheduled Unix jobs from the resume archive | Exit 0. No Windows or coverage inputs scheduled |
| `31d9322` | 136-job full plan regenerated with its original planner and both native coverage replays | Exit 1. Missing both Unix audits, both coordinator profiles and publication. Coverage degraded |

The full-plan coverage comparison matched the [recorded report](decisions/r1-coverage-31d9322.json)
exactly. Linux qualified 59 of 68 labels and macOS 58. Nine gaps are
shared. Replaying the reports did not collect new LLVM or Windows data.

Eight macOS negative cases rejected a bad bundle digest, wrong revision,
wrong plan, unscheduled pin, swapped audit, absent audit, mixed historical
receipts and a modified source inventory. The last case changed both
collectors and both replay reports and recomputed their digests. The Git
snapshot still exposed the mismatch.

The decision inventory found 12,745 decisions and 5,588 blind spots
across 251 files. Three new prefix pairs cover the checks for missing,
rejected and degraded evidence when the index contains a report.
The tooling backlog increased by 26 to 7,699 records including 5,671
in the xtask binary. Runtime and driver queues remain clear. Compiler-wide
MC/DC remains unmeasured.

Verify the [archive checksum](decisions/r1-bundle-60be0a3.sha256) in
`target/archived-proof`, extract into a fresh directory and run
`sh restore.sh` with Git, tar, shasum and jq. To rerun both historical
plans on macOS with cached dependencies, run `bash "$PWD/check" rerun`
from the extracted directory. Compare `rerun/{small,full}.json` with
the archived reports. Fresh restoration verified 622 entries and all 16 mutation outcomes
across both profiles and hosts. Replaying the extracted inputs with the
macOS verifier reproduced both reports byte for byte. The archive remains
local pending NAS transfer.

### Commands harness children at c09c523

The [separate CLI reports](coverage-executables.md#commands-harness-children-at-c09c523)
bind all 12 direct xtask children on macOS and Docker Linux arm64.
Three commands tests and 36 coverage tests passed per host in each of
debug and release. Strict Clippy passed. Six macOS probes rejected
missing, symlinked, extra and replaced records, a substituted test
executable and a changed PID. The last two changed both inventories
and recomputed the campaign digest. Restoring the originals reproduced
the original child report.

The first macOS collection stopped before recording any object results
when the shared shell exited after Docker could not copy from a temporary
mount. Reading the Linux evidence inside the container recovered its
completed run. macOS collected again from the same clean source.

Inventory reconciliation found 12,752 decisions in 251 files, 5,592
blind spots and no failures. Seven new tooling records bring the open
queue to 7,706 including 5,678 in the xtask binary. The runtime and
driver queues remain clear. The parent production scope remains empty.
Compiler subprocesses, supervision children and compiler-wide MC/DC
remain open.

Fresh extraction checked 1,817 manifest entries on macOS and 1,818 on
Linux. Rebuilt verifiers reproduced both native summaries, CSVs and
child reports byte for byte. Both archives remain local pending NAS
transfer.

### Supervision children at c84c776

[Paired CLI replay](coverage-executables.md#supervision-children-at-c84c776)
accounted for 27 direct launches per host. Rust 1.100.0 Clippy and 45
tests per profile passed on macOS and Docker Linux arm64. Seven macOS
negative cases rejected a missing, symlinked, extra or replaced record,
a test executable, a PID belonging to the other harness and an unknown
PID. The last three probes recomputed the campaign digest and both saved
inventories. Restoring the originals reproduced the report.

Inventory reconciliation found 12,751 decisions in 251 files, 5,592
blind spots and no failures. Both harnesses now use the same allowed
recorder source. Removing the commands-only guard leaves 7,705 tooling
records open, including 5,677 in xtask. Runtime and driver queues stay
clear. Compiler processes and compiler-wide MC/DC remain open.

Fresh restoration checked 1,882 macOS and 1,883 Linux entries.
Both rebuilt verifiers reproduced the native summaries, CSVs and child
reports byte for byte. Archives remain local pending NAS transfer.

### Macro expansion parents at 5560c6d

[Native parent replay](coverage-executables.md#macro-expansion-parents-at-5560c6d)
verified both macro expansion and library parents on macOS and Docker
Linux arm64. The expansion parent now reports all 100 production branch
outcomes with the original exclusions. On each host Rust 1.100.0
Clippy passed and the macro package passed 48 tests per profile
including downstream compiler diagnostics. The source inventory still
has 12,751 decisions, 5,592 blind spots and zero reconciliation failures.

Fresh restoration verified 1,834 macOS and 1,837 Linux entries. Rebuilt
verifiers reproduced both native summaries and CSVs byte for byte.
The archives await NAS transfer. Keep the full workspace totals at
their measured revision until the next complete campaign. This targeted
run does not qualify the generated-code harness, compiler subprocesses
or compiler-wide MC/DC.

### Generated derive behavior at 2ce9573

[Seventeen emitted-code controls](coverage-executables.md#generated-record-and-resolution-controls-at-2ce9573)
checked wire order, invalid lengths, per-field error propagation, actor
forwarding and automatic resolution. Each debug and release run on
macOS and Docker Linux arm64 passed 49 macro tests, 14 CRDT integration
tests and 51 xtask qualification tests. Strict macro Clippy passed.
All 68 mutations failed in the named tests. The generated fixture now
has a ledger pin. The inventory stayed at 12,751 decisions, 5,592 blind
spots and no reconciliation failures.

Fresh restoration verified 735 entries, the frozen source tree, all four
campaigns and the macOS LLVM export. The archive awaits NAS transfer.
LLVM still did not expose branch regions for the emitted Composite or
Empty implementations. Keep this evidence separate from production
branch totals. Compiler subprocess attribution, compiler-wide MC/DC and
the next full workspace collection remain open.

### Downstream compiler diagnostics at e67d738

[Compiler replay](coverage-executables.md#downstream-compiler-diagnostics-at-e67d738)
bound each of 24 malformed inputs to the exact diagnostic, compiler
process and instrumented library on macOS and Docker Linux arm64.
The two hosts agreed on the diagnostic locations and per-module counts.
The ordinary Cargo integration test now rejects matches in echoed
source and incidental secondary errors.

Rust 1.100.0 strict Clippy passed. Each host passed 50 macro tests and
89 focused qualification tests in both debug and release. Twelve altered
macOS collections failed replay. The controls changed the digest,
revision, compiler identity, library argument, cleanup record, library
bytes, stderr length, message, PID, profile inventory, active module
and merged bytes. Restoring the originals reproduced the report.

Fresh extraction checked 502 macOS and 500 Linux entries. Both rebuilt
verifiers reproduced all 24 case reports. Local archives await NAS
transfer. The inventory reconciled 12,806 decisions in 252 files and
5,644 blind spots with zero failures. All 26 existing parent verifier
selectors were refreshed, including seven in the shared process checker.
The tooling queue increased by 55 to 7,760 records, including 5,732 in
xtask. Runtime and driver queues remain clear.

This addresses direct diagnostic subprocesses. Full workspace build
profiles, a same-candidate rerun, emitted-method branch attribution and
compiler-wide MC/DC remain open.

### Full workspace replay at dbd69a2

The [same-source campaign](coverage-executables.md#full-workspace-replay-at-dbd69a2)
ran all 68 executables on each host, including the expansion guards.
The [bundle index](decisions/r1-bundle-dbd69a2.json) preserved the eight
shared parent gaps while accepting both native coverage receipts.
The full plan selected 138 mutation jobs. Running that matrix and the
separate Windows publication checks on one frozen release candidate
remains outstanding.

Track emitted-method attribution, workspace build profiles and compiler
MC/DC independently. Direct children and tooling reports remain separate
from production parent measurements. Local archives await NAS transfer
and independent custody.

### Study fixture setup and incoming retry at e8d3e6f

[Windows MSVC on PR #116](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49204757472/job/151370315197)
failed three Study tests in debug at `d3afc56`. Two interactive tests
reported shutdown timeouts. Their 20-second clocks included creation and
enrollment of nine and five durable databases respectively. A third test
reported `Io` on the incoming peer retry. The original report cannot
distinguish elapsed transport time from a storage failure.

Each matrix now enrolls once per actor and copies the closed file to a
private path per case. A regression checks that an edit survives reopen
and the sibling file stays byte-identical. The retry assertion records
elapsed time, channel activity and storage diagnostics. The three-second
session deadline, 20-second interactive deadline, service behavior and
durability barriers are unchanged.

On macOS, injecting a 4.1-second sleep at the start of `initialize` in
scratch copies reproduced both timeouts in 20.01 seconds. The same delay
with the new fixtures passed both tests in 4.32 seconds. This establishes
sensitivity to setup time. Native confirmation and diagnosis of any
recurring retry failure remain open.

All 76 Study binary tests passed in debug and release on macOS and
Docker Linux arm64. Each of the four clean runs caught all 21 directed
mutations. A first macOS collection included untracked files and was
discarded. Fresh [archive](decisions/study-msrv-e8d3e6f.sha256) extraction
checked 961 entries and reproduced all 1,484 source hashes for each
mutation run against the Git tree. Strict Study Clippy passed. The
inventory reconciled 12,806 decisions with zero failures.

The original head's Windows logical publication ZIP matched its GitHub
digest. Replay verified 17 commands covering both cases and profiles.
This result belongs to `d3afc56`. The Windows coordinator jobs had yet
to start when the Study fix was prepared.

### POSIX helper deadline at f0d257f

The [Ubuntu helper job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49207232102/job/151378504263)
at `0a2f85f` reached 90.35 seconds and verified cleanup. Only the soak
child test lacked a terminal row. On Docker Linux arm64, running the
same 392 identities directly with four test threads took 107.16 seconds
with debug symbols and 81.75 seconds without. Binary size fell from
116,229,496 to 39,677,096 bytes. Both variants passed 391 tests with
one registered skip. These are wall times under local load.

The first supervised reruns on both hosts rejected libtest's progress
notice during the full-image resource replay. The [helper controller](helper-controls.md)
now distinguishes that notice from a verdict and optimizes the external
digest dependency. Debug checks, process deadlines, file limits and
full-image verification remain in force.

| Arm64 host | Tests passed per profile across all four suites | Registered skips | Debug xtask | Release xtask |
|---|---:|---:|---:|---:|
| macOS | 373 | 3 | 31.71 s | 16.62 s |
| Docker Linux | 411 | 1 | 27.19 s | 14.14 s |

Fresh [archive](decisions/posix-helpers-f0d257f.sha256) extraction checked
29 entries. Running `bash recheck-helpers` verified all 16 supervised
results and compared the executable inventories. Linux retained every
original test and gained two regression tests. Strict Clippy passed and
the inventory reconciled 12,810 decisions in 252 files with zero failures.

### Windows Study confirmation at 0a2f85f

[Windows MSVC minimum Rust](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49207232102/job/151378504020)
passed on clean test merge `b8307f28`. Its Git tree
`139ebdaa57d40911ccd2195eaa3da0581ba0de18` matches head `0a2f85f0`.
The [ZIP](decisions/windows-msrv-0a2f85f.sha256) matched GitHub's
digest. Both debug and release logs recorded success for both interactive
tests, incoming disconnect and retry, and the independent copy regression.
The retry error did not recur and its original cause remains unconfirmed.
Windows logical publication on this head also replayed both profiles and
both cases with 17 verified commands.

### Hosted dispatch replay at 8ff1eaf

[Dispatch verification](qualification-automation.md#check-hosted-r1-dispatch)
reproduced the schedules for [the first PR #116 run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49204757472)
and [the Study rerun](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49207232102).
Both returned 157 jobs on two pages. The 140 R1 jobs in each were the
planner, 138 mutation jobs and Windows publication. The per-profile lists
contained 4,308 Linux, 4,241 macOS and 32 Windows cases. Some jobs were
queued at capture. The first run was later cancelled.

Fresh [archive](decisions/dispatch-8ff1eaf.sha256) extraction reproduced
both reports byte for byte. From the repository root, build the release
xtask at this revision and run `bash "$extracted/restore"` with an
absolute path to the extraction. Replay rejected ten separate changes
covering source, attempt, run ID, repository URL, duplicate job ID,
missing page, inconsistent total, runner label, case list and missing
matrix. The original inputs reproduced the report again.

Both arm64 hosts passed 28 planner and helper tests in debug and release.
Strict macOS Clippy passed. The inventory reconciled 12,839 decisions in
253 files and 5,664 blind spots with zero failures. The tooling queue
grew by 29 to 7,793 records. Execution receipts and the final candidate
remain separate gates.

### Hosted Linux helper replay at 9241d49

The [repaired Ubuntu job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774/job/151386953380)
passed all eight suites. Test merge `ab92502f` and PR head `9241d49e`
share tree `6b62b5db3f36b203fefa6ca71e522e21717d491c`. Each profile
passed 411 tests and recorded one registered skip. The xtask unit suite
took 43.21 seconds in debug and 13.05 seconds in release. All eight
supervisors confirmed cleanup.

Fresh [archive](decisions/dispatch-9241d49.sha256) extraction verified
the GitHub digests of the helper and planner ZIPs. Replaying the two
jobs pages reproduced all 140 R1 dispatch IDs byte for byte. This
verifies the helper job and the dispatch schedule only. The remaining
workers still require separate execution evidence.

### Hosted Unix worker replay at b384cfa

[Hosted Unix replay](qualification-automation.md#replay-hosted-unix-mutation-jobs)
binds the downloaded job pages, exact scheduled shard, extracted file
inventory, copied Git source and recorded process results. It preserves
separate verdicts for missing and rejected jobs. Hosted runner binaries
are absent from these ZIPs. Their recorded hashes cannot replace the
local executable checks.

Two completed Linux debug shards from [the superseded Study run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49207232102)
replayed 254 cases and 1,015 commands. The report listed 134 missing
Unix jobs and no rejected jobs. It exited 1. No evidence from a later
head was substituted. Fresh [archive](decisions/hosted-unix-b384cfa.sha256)
extraction checked 3,049 files and reproduced the report. Run
`bash "$extracted/restore"` from the repository root using the release
xtask and an absolute path to a fresh extraction.

Thirteen controls rejected changed bytes, profile, source, runner digest,
compiler, checkout, arguments, cleanup, case outcome, case order, case
list, extra file and GitHub job conclusion. The original worker passed
again after restoration. Both arm64 hosts passed 56 focused tests in
each profile. Strict macOS Clippy passed. The inventory reconciled 12,879
decisions in 254 files and 5,688 blind spots. The tooling queue grew by
40 to 7,833 records. Whole-campaign acceptance remains open.

### Partial hosted replay at 9241d49

On [attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774),
Linux debug shards 1, 3, 4 and 5 replayed 508 cases and 2,031 commands.
At capture the verifier reported 132 missing Unix jobs, zero rejected
jobs and exit status 1. The [Windows publication job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774/job/151387466620)
verified both cases across debug and release with 17 commands. The
bundle still required the two local Unix receipts and both Windows
mutation profiles. Neither report certifies the full campaign.

The [Windows minimum Rust job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774/job/151386953421)
passed on clean test merge `ab92502f` with the same tree as the PR head.
Both profiles passed the Study enrollment, interactive I/O, disconnect
and quit tests.

A fresh local [archive](decisions/hosted-partial-9241d49.sha256)
restore verified the original ZIP digests, checked 6,101 Unix worker
files and reproduced both partial reports byte for byte. From the
repository root with the release xtask built, run
`bash "$extracted/replay-head"` with the absolute path to a fresh
extraction. Independent storage and restore remain pending.

### Unix artifact collection at 1d9c8af

The [capture planner](qualification-automation.md#plan-hosted-unix-downloads)
matched seven completed Linux debug shards in a later snapshot of
[attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774).
The other 129 Unix jobs were pending at capture. The seven include the
four reported above. Their ZIP sizes and SHA-256 digests matched. Replay
verified 889 cases and 3,556 commands with zero rejected receipts and
returned exit status 1 for the outstanding jobs.

Fresh local [archive](decisions/hosted-capture-1d9c8af.sha256) extraction
reproduced the download plan and partial replay report byte for byte.
Run `bash "$extracted/replay"` from the repository root with a release
xtask and the absolute path to a new extraction. NAS restore remains open.

Both macOS and Docker Linux arm64 passed 58 focused tests in each profile
and strict xtask Clippy on Rust 1.100.0. The source review reconciled
12,901 decisions across 255 files with 5,706 blind spots. The tooling
queue grew by 22 to 7,855 individual gaps. The inventory measures source
scope only.

### Hosted decision controls at 1d1b6a6

The [source ledger](decisions/current-scope.json) adds seven records
covering six short-circuit expressions and the enclosing skip decision.
The rows below use 1 for true and 0 for false. Each pair changes only
the indicated input. The full tables also account for the nested
expressions.

| Decision | Inputs in order | Independent pairs in input order |
|---|---|---|
| Count a completed success | completed, success | 01/11, 10/11 |
| Recognize a skipped optional job | skipped, publication name, empty matrix, literal matrix placeholder | 0100/1100, 1000/1100, 1001/1011, 1010/1011 |
| Accept Unix replay | verified count positive, missing count zero, rejected count zero | 011/111, 101/111, 110/111 |

The skip decision still rejects a required publication job that was
skipped. A literal matrix placeholder is valid only for an empty
schedule. The seven-shard partial capture reproduced its original
download plan and replay report with the new verifier. The reconciled
inventory retains 12,901 decisions and 5,706 blind spots. Individual
tooling gaps fell from 7,855 to 7,848. Compiler MC/DC remains separate.

Run the following on a clean checkout with locked dependencies cached.
Use separate fresh output directories for each host.

```bash
cargo +1.100.0 build --offline --locked -p xtask
target/debug/xtask mutations --toolchain 1.100.0 --case r1-hosted-guard- --output target/controls/debug
target/debug/xtask mutations --toolchain 1.100.0 --case r1-hosted-guard- --release --output target/controls/release
```

### Windows delivery trace at 9241d49

The [native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49209851774/job/151386953416)
ran the PR test merge `ab92502f`. Its tree matches `9241d49e`. Offline
replay checked the GitHub ZIP digest, 24 input hashes against Git and
170 artifact hashes. Both C and C++ DLL copies matched the relocated
package byte for byte with SHA-256
`ab001978047128ff2e8c3d8dae77e15378320306377c6c050e4aee499c83d92d`.
All 20 recorded cases matched their expected outputs and exit codes.
Both languages agreed on the 134-cell trace and the legacy trace, which
also matched the committed expected bytes. This evidence applies to the
PR test merge only.

### Evidence for the hosted controls and Windows trace

All nine controls were caught in debug and release on both macOS and
Docker Linux arm64. The [local archive](decisions/hosted-guards-1d1b6a6.sha256)
contains four clean mutation reports and the Windows trace ZIP from the
separate PR revision above. Fresh extraction checked all 136 process
records, stream lengths and cleanup verdicts. The 12 pristine tests
passed and all 36 mutations failed the intended named test. macOS also
passed 60 focused tests per profile and strict xtask Clippy.

From the repository root, use `bash "$extracted/audit"` and
`bash "$extracted/native/verify"` with an absolute path to a fresh
extraction. The latter checks Git objects and recorded bytes without
executing the Windows binaries. Off-machine restore remains pending.

### APFS precommit refill at 97eeec85

The [moving exhaustion regression](delivered-c-faults.md#apfs-space-reclaimed-during-consumer-startup)
reproduced the original failure with the CI dylib and passed with the
corrected consumer against that same dylib. Three further runs against
the local 9241d49e package and a clean combined build of 97eeec85 passed
all six cases each. All five APFS exercises refilled 16 MiB, observed
native error 28 before publication, reopened revision 3 with retained
revision 2 and retried to revision 4. Owned volumes retired successfully.
Fresh [archive](decisions/apfs-refill-97eeec8.sha256) extraction verified
the CI ZIP, exact dylib hashes, reproduced failure, local artifact hashes
and phase verdicts with `bash "$extracted/check"`.

macOS passed 63 focused tests in each profile and strict xtask Clippy.
Docker Linux compiled the shared C fixture with warnings as errors in
syntax-only mode. Source review reconciled 12,909 decisions across 255
files, 5,708 blind spots and 7,856 tooling gaps. Hosted confirmation and
independent storage remain separate.

### Partial retry history at 62726200

[Retry replay](qualification-automation.md#replay-partial-job-retries)
accepts consecutive pinned partial attempts after a complete dispatch.
It preserves the latest ID and artifact suffix for each worker. A later
unsuccessful job cannot inherit an earlier pass.

Both arm64 hosts passed 62 focused tests per profile and strict xtask
Clippy. Replaying the single-attempt capture reproduced the seven-shard
reports byte for byte. A synthetic second attempt replaced Linux debug
shard 1 with a failure, left shard 3 downloadable and rejected the old
shard 1 receipt. A changed retry pin also failed. This is a controlled
fixture, with real partial rerun evidence still outstanding. Fresh local
[archive](decisions/hosted-retry-6272620.sha256) extraction repeated
both checks using `bash "$extracted/repeat"` from the repository root
with the release xtask built. The reconciled source inventory covers
12,930 decisions across 256 files, with 5,721 blind spots and 7,877
individual tooling gaps.

### Hosted CLI regression at 6c7f792c

Both the [Ubuntu helper job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215141328/job/151403914753)
and [native Ubuntu job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215141328/job/151403914885)
failed the whole-command Clap assertion. The shared dispatch arguments
and enclosing options derived the same group ID. The original test
reproduced this locally. Giving the flattened dispatch group a distinct
ID restored debug parsing for both hosted commands.

The full helper controller passed all eight suites on both clean arm64
checkouts. Each profile passed 420 tests on Docker Linux with one
registered skip and 382 tests on macOS with three registered skips.
A fresh local [archive](decisions/hosted-cli-6c7f792.sha256) restore
checked 70 recorded artifact hashes per host, process cleanup and
the whole-command test in each profile with
`bash "$extracted/audit-help"`. Source review reconciled all 12,909
records. The control offsets changed and the decision tables stayed
the same.

### Hosted CLI confirmation and R1 preflight at a6826f5

The [Ubuntu helper job on 1426e0d6](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520542)
passed all eight suites with 420 passes and one registered skip per
profile. The debug xtask suite took 43.90 seconds and release took
12.87 seconds. Both ran the whole-CLI regression. Test merge
`16055d09` and the PR head share Git tree
`cfdb3b0558cad8fb46be33f4ff4a7b2e4c4668fe`.

The [hosted planner](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520312)
matched the independent plan and all 140 R1 job IDs. Each profile
scheduled 4,317 Linux, 4,250 macOS and 32 Windows cases. All 136 Unix
workers were pending at capture. This verifies dispatch only. No
partial retry was present. Older attempts with incomplete API pages
were excluded.

The follow-up [R1 workflow](../.github/workflows/r1.yml) runs the
whole-CLI assertion, mutation tests, planner and qualification tests
in one invocation before any worker can start. On Docker Linux arm64
the extracted workflow step failed with exit 101 on `45e863b5` at the
duplicate group assertion. It passed 63 tests on `9100c5f9` in 0.74 s
of test execution. macOS passed the same 63 tests in 1.14 s. Actionlint
1.7.12 passed. Removing the CLI result or any one of the three test
groups failed the check. Cargo exit 101 with a passing log also failed.

A fresh local [archive](decisions/hosted-checks-a6826f5.sha256)
restore verified the two GitHub ZIP digests, helper artifacts, process
cleanup, workflow step and both dispatch reports. Run
`bash "$extracted/restore"` with an absolute path to a new extraction
and the release xtask built. Hosted execution of the new preflight,
off-machine restore and full qualification remain open.

### Hosted coordinator recovery at 1426e0d6

The [Linux x64](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520553)
and [Windows x64](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520249)
jobs exercised packages built from test merge `16055d09`. The tree
matches PR head `1426e0d6`. Both packages recorded build and runtime
feature mask 3. The downloaded manifests covered 1,580 Linux files
and 1,583 Windows files. The four recovery reports agreed with their
respective package manifest hashes before upload and after extraction.

Each debug and release run on each side of the download checked four
pending restore cases. With no prior request the result was revision
5, value 42 and sequence 1. With a prior request the result was
revision 6, value 99 and sequence 2. Both forwarding choices survived
a second lost reply. All 32 recorded outcomes preserved the originals,
retained both roots and reported stable local replay.

A fresh local [archive](decisions/hosted-coordinator-1426e0d.sha256)
restore checked the four GitHub ZIP digests, package files, 16 retained
executable hashes against their respective reports, 40 command outcomes
and cleanup flags, plus the exact case lines. Run
`bash "$extracted/check"` with an absolute path to a fresh extraction.
This checks saved evidence without executing the binaries. Native
macOS package recovery and final release qualification remain separate.

### Combined hosted capture at e0ede59

The [combined download planner](qualification-automation.md#include-windows-in-the-same-download-plan)
matched 139 scheduled artifacts for PR head `1426e0d6`. The 136 Unix
entries matched the Unix-only plan. The two Windows coordinator profiles
and all Unix jobs were pending at capture. The [Windows publication job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151407106113)
had passed. The plan identified its exact job, ZIP size and SHA-256.
Publication replay verified two cases in both profiles, 17 commands
and 47 files. The replay report matched the separate Windows verifier.

Fresh local [archive](decisions/hosted-matrix-e0ede59.sha256) extraction
reproduced both collection plans and the publication receipt. Run
`bash "$extracted/check"` with an absolute path to a fresh extraction
and a release xtask built from this revision. Unit controls cover
different attempt suffixes per worker, failed jobs with uploaded ZIPs,
unplanned publication, old uploads and artifact ID reuse across hosts.
Docker Linux and macOS arm64 passed 64 focused tests per profile and
strict Clippy. The source ledger reconciled 12,938 records across 256
files with 5,722 blind spots and 7,885 individual tooling gaps. These
checks do not certify the outstanding matrix workers.

### Hosted retry decisions at e7f7486a

The [ledger](decisions/current-scope.json) binds every current AST
decision in [partial retries](../xtask/src/r1_plan/qualify/dispatch/retry.rs)
to a named test and one mutation. Run the commands below under
Rust 1.100.0 from a clean checkout with cached dependencies.

```bash
cargo +1.100.0 build --locked --offline -p xtask
target/debug/xtask mutations --case r1-retry- --toolchain 1.100.0 --output target/retry-debug
target/debug/xtask mutations --case r1-retry- --toolchain 1.100.0 --release --output target/retry-release
```

| Control suffix | Positive and negative observations |
|---|---|
| attempts, pages, jobs | Two attempts include a two-page retry and two jobs on its first page. Each loop must process the last item and terminate. A third attempt supersedes only its retried worker. |
| identity | All four identity fields match in the valid case. Changing any individual field rejects the attempt. Omitting the final workflow check admits a mismatch. |
| workflow, prefix | Standalone names need no prefix. Engine checks use the reusable workflow prefix and ignore unrelated native jobs. |
| overflow | A valid next attempt advances once. At the maximum attempt number a wrapped zero cannot replace the overflow error. |
| array, id, name | Complete pages replay. An additional malformed page, a null ID and a null name each return their own error. |
| planned, prior | A scheduled worker replaces its prior ID. An unknown worker or an absent prior ID fails before accepting a replacement. |

The missing prior ID case directly exercises inconsistent internal state.
A validated original dispatch supplies those IDs. These tests establish
directed source pairs and residual behavior. They do not measure compiler
MC/DC or expand conditions inside macros.

macOS and Docker Linux arm64 each caught 12/12 mutations in debug and
12/12 in release. All 16 pristine test runs passed. A fresh extraction
of the local [archive](decisions/hosted-retry-guards-e7f7486.sha256)
rechecked 176 commands, including log sizes, process reports, exit
codes, cleanup and the exact failed test for each of the 48 detections.
Run `bash "$extracted/audit"` with an absolute extraction path.
Off-machine archival remains pending.

On macOS all 67 focused tests passed per profile and strict Clippy
passed. Reconciliation counted 12,938 records across 256 files and
5,722 blind spots. Individual tooling gaps fell from 7,885 to 7,873.
Runtime and driver had no individual gaps in this inventory.

### One hosted replay at 05536dc0

[Combined replay](qualification-automation.md#replay-the-complete-hosted-schedule)
uses the same worker selection as the download planner. For PR #116
head `1426e0d6` and base `70e3c832`, [attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916)
scheduled 138 profile jobs and one Windows publication job. At capture,
seven Linux debug shards and Windows publication verified together
(891 cases and 3,571 commands). The verifier returned exit 1 with
131 missing and zero rejected. This is a partial run. Changing Windows
publication to report failure rejected that job on inventory mismatch.
Recalculating the inventory pin still rejected the failed provenance.
The other seven receipts remained verified.

A fresh extraction of the [local archive](decisions/hosted-combined-05536dc.sha256)
reproduced the report and both negative checks. Use a release xtask
built from `05536dc0` and run `bash "$extracted/check"` from the repository
with an absolute extraction path. macOS and Docker Linux arm64 passed
32 focused tests per profile and strict Clippy. Reconciliation found
12,946 decisions in 256 files, 5,723 blind spots and 7,881 individual
tooling gaps. The eight added tooling decisions still need individual
controls.

The standalone [historical Windows coordinator replay](#windows-coordinator-replay-at-fcfa926)
also passed with the shared profile verifier, using the original ZIP
and evidence pins for `20d26b0` and reconstructed plan
`69a384491edcfd14fdc9d678ffaf1f54ca8e3d3aaba68f2fb07b08de020d1a07`.
Each profile verified 32 cases, 137 commands and 404 files. These older
receipts do not fill the two outstanding coordinator jobs on #116.

### Hosted APFS exhaustion at 1426e0d6

The [native macOS job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520211)
passed at merge `16055d09`, with the same Git tree as PR head
`1426e0d6`. The [uploaded artifact](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/artifacts/16720605196)
and fresh [local extraction](decisions/hosted-apfs-1426e0d.sha256)
verified the ZIP, 103 file hashes, archived database and relocated
dylib SHA-256 `51e69505e7f6797d7a47a15844814709c0c03a0a2e137efd0bc86696434dade3`.
Run `bash "$extracted/check"` on a fresh absolute extraction path.

The controller released 16 MiB and the consumer refilled 16 MiB
before committing. The engine encountered native ENOSPC (28) with
zero syncs, root writes or witness writes. Visible and reopened
revision stayed at 3 while full. Retry after freeing space opened
at 3 and reached 4. Retained revision 2 survived both opens and
volume cleanup passed. In modes 0 through 5 the observed reopen
revisions were 4, 3, 4, 4, 3 and 3. All six finished at 4 with
retained revision 2. This covers hosted filesystem exhaustion.
Off-machine archive custody and release qualification remain open.

### Windows minimum-Rust job deadline on #116

GitHub [cancelled the Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520617)
at its 35-minute ceiling. The [partial archive](decisions/hosted-msrv-timeout-1426e0d.sha256)
preserves GitHub's timeout annotation and the incomplete receipt.
Run `bash "$extracted/check"` after fresh extraction. All 26 recorded
commands through debug native consumers succeeded, with verified
cleanup and 52 matching stream hashes. Release compilation had started.
The receipt explicitly records `passed=false` and `verified=false`.
Release tests and the subsequent Odin fault steps remain unqualified.

| Completed command | Previous pass at 0a2f85f | Timed out run at 1426e0d6 |
|---|---:|---:|
| Native package | 48.7 s | 249.1 s |
| Debug compile | 101.3 s | 445.2 s |
| Debug workspace tests | 273.4 s | 421.5 s |

The [previous job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49207232102/job/151378504020)
finished in 21 min 25 s. The slowdowns span packaging, compilation and
test execution. The underlying host cause is unknown. The follow-up
allows 65 minutes for this job, reserving 10 minutes each for release
compilation and workspace tests plus 10 minutes for other checks and
cleanup after a 35-minute debug phase. Per-command limits, assertions
and the artifact requirements remain unchanged. Workflow lint passed
with `mise exec actionlint@1.7.12 -- actionlint .github/workflows/check.yml`.
This change requires a hosted rerun on the new workflow revision.
The existing PR run retains the original timeout.

### Native artifact replay for #116 at 1426e0d6

The [17-ZIP checkpoint](decisions/hosted-native-1426e0d.sha256) covers
selected [attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916)
artifacts from the same merge tree as the APFS run. Verify the archive
checksum, extract into an empty directory and run
`bash "$extracted/check"` from a repository containing `1426e0d6`.
Use an absolute extraction path. The check expands one large maintenance
fixture at a time and removes its working copy after verification.
The original ZIPs remain in the archive. No archived executable runs.

Fresh replay matched 1,498 source files to Git, four combined package
manifests (1,732 file entries) and 2,468 evidence file hashes across
11 reports. Counts include repeated files. The three release headers
matched their corresponding private packages. Only the exact library
identified below receives credit for its trace or fault results.

| Private package | Library SHA-256 | Replayed scope |
|---|---|---|
| Windows x64 | `b573b979bbc5e835fe67e4341066adcb3edc99d442bb0661beb2ab6ead46ce1b` | C/C++ trace, publication faults and disk full |
| macOS arm64 | `51e69505e7f6797d7a47a15844814709c0c03a0a2e137efd0bc86696434dade3` | Publication faults and APFS exhaustion |
| Linux x64 minimum Rust with Odin | `4d9a23171498f51007747fa95259ee93a48d3416c8b2ba5f6a47243e4657c9a5` | Odin publication faults and tmpfs exhaustion |
| Linux x64 native | `74c03bc644f51cbad90feb73329c8646af8c20d207fb16232dcd22e72c419903` | Package manifest and header |

All 20 Windows trace outcomes matched expected case names, exits and
stream hashes. The 134-line C and C++ outputs matched each other and
the saved oracle. The six publication modes reopened at 4, 3, 4, 4, 3
and 3 across the three fault reports, with retained revision 2 and final
revision 4. The separate fixed NTFS disk-full run returned error 112,
reopened at 3 while full and retried to 4. The ordinary quota run
recorded revisions 3, 3, 3, 4, 4 with retained revision 2 throughout.

Backup, restore and compaction each failed after 8 MiB on APFS,
full NTFS and quota-limited NTFS. All nine failures preserved source
and backup. Retries rejected and preserved the partial copy and matched
the backup. The two additional APFS runs covered exchange refusal
(errno 28) and cleanup. All five maintenance reports preserved 64
roots, with matching revision 212 digests, a subsequent revision 213
and the final backup still at 212. These are the maintenance fixture's
own limits and digests. This checkpoint does not cover Windows MSRV
completion, release device qualification or off-machine custody.

### Shared hosted schedule and artifact decisions at e9560406

The [ledger](decisions/current-scope.json) now names controls for all
20 source decisions in `scheduled` and `plan` in
[the capture module](../xtask/src/r1_plan/qualify/dispatch/capture.rs).
The download and replay paths consume the same schedule. The following
pairs apply to both paths at the point of selection.

| Selection | Observations |
|---|---|
| Windows publication | With Windows enabled and publication scheduled, one publication receipt is required. Disabling Windows alone excludes it. Removing the publication job alone excludes it. Unix-only selection skips the lookup even when the referenced publication job is absent. |
| Host and attempt | The Unix-only planner skips Windows. Mixed selection includes both coordinator profiles, with the correct attempt per job. Unsupported and missing hosts fail. The matrix and result loops must include the last row and terminate. |
| Input errors | Invalid JSON, non-array rows, a missing worker binding and a missing publication job each propagate their own error. The caller cannot turn a schedule error into an empty plan. |
| Eligibility | Successful completion permits selection. Completed failure or cancellation reports unsuccessful. Queued or running jobs remain pending. A prior upload cannot satisfy the current attempt. |
| ZIP metadata | A complete current row permits download. An expired row has no download. Removing the ID, byte count, expiry flag or digest produces a field-specific error. |

Run from a clean offline checkout with Rust 1.100.0 and cached inputs.

```bash
cargo +1.100.0 build --offline --locked -p xtask
target/debug/xtask mutations --case r1-hosted-capture- --toolchain 1.100.0 --output target/capture-debug
target/debug/xtask mutations --case r1-hosted-capture- --toolchain 1.100.0 --release --output target/capture-release
```

macOS and Docker Linux arm64 each caught all 20 mutations in debug
and release. A fresh extraction of the [local proof](decisions/hosted-capture-guards-e956040.sha256)
verified 272 commands, 16 successful pristine runs and 80 exact named
test failures with exit 101. Run `bash "$extracted/audit"` with an
absolute extraction path. The macOS follow-up at `045b9283` passed
39 focused tests per profile and strict Clippy. Its comparison plan
against `1426e0d6` lists each new control once per Unix host across
the shard lists shared by both profiles.

Reconciliation recorded 20 named source controls across these two
functions, 12,946 decisions in 256 files, 5,723 blind spots and 7,861
remaining individual tooling gaps. Compiler MC/DC, macro expansions
and the outer capture command retain separate obligations.

### Operator replay at 4fd0e45c

The [offline verifier](qualification-automation.md#replay-operator-recovery-after-download)
replayed eight archived operator drills. All 680 command results and
2,118 recorded files matched. Counts include repeated files.

| Controller | Declared CLI source | Profiles | Hosts |
|---|---|---|---|
| `c33eab88` | `c33eab88` | debug and release | macOS arm64 and Docker Linux arm64 |
| `16055d09` | `2bc8e795` | debug and release | [hosted Linux and Windows x64](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916) |

The first row used a clean checkout, Rust 1.100.0, offline locked
builds with all engine features and an unprivileged account on each
host. Linux used ext4 with external networking disabled. The second
row reuses the historical controls on #116. Every observer reported
current revision 4 with value 21 and retained revision 2 with value
11. The coordinated checkpoint at revision 5 had value 77 and slots
0 and 1023. After the stale precondition conflict at 6 the final
observer reported revision 7 and value 111. Both offline local
acknowledgments remained at 6 and 7 respectively.

Verify the [archive checksum](decisions/incident-replay-4fd0e45.sha256),
extract into an empty directory, build with
`cargo +1.100.0 build --offline --locked -p xtask` at `4fd0e45c` and run
`bash "$extracted/audit"` from the repository with an absolute
extraction path. Fresh extraction reproduced all eight reports and
rejected nine altered cases. A changed local acknowledgment failed
both before and after recalculating the file and report hashes.

Both arm64 hosts passed 39 focused tests per profile and strict Clippy.
Source reconciliation counted 12,985 decisions in 257 files, 5,759
blind spots and 7,900 individual tooling gaps, including the new
verifier. The operator job now replays downloaded drills. Local
PowerShell 7.6.10 checks used a simulated download of the actual Windows
ZIP and a four-directory fixture using the macOS results. They rejected
a changed original pin. Actionlint 1.7.12 and 11 local job-selection
checks passed. Hosted execution of the new replay steps remains open.

The [focused MSRV run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49221450503)
and [candidate operator and compatibility run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49221637647)
target `c33eab88`, before the replay integration. Neither can replace
a PR check or prove release acceptance. Off-machine proof custody and
deployment acceptance remain outstanding.

### Read-only recovery of delivered operator images at 49a6b059

[Image verification](qualification-automation.md#reopen-the-downloaded-operator-images)
now follows the receipt check in the existing operator job. The new
`ReadOnlyDatabase::storage_identity()` returns the 16-byte identity
captured at open without further I/O. Compaction and read-only view
tests verify preservation and distinguish a different identity or slot
at full check.

On macOS arm64 and Docker Linux arm64, both debug and release observers
reopened all eight [previous drills](#operator-replay-at-4fd0e45c).
Each observer checked 184 valid databases and rejected eight damaged
headers. All 2,126 files, including the eight reports, had the same
SHA-256 before and after replay on each host. Windows-origin files
were read on Unix. Native Windows execution of the new step remains open.

| File group per drill | Required result |
|---|---|
| Original, backup, restored, damaged | Three current revisions 4 with value 21 and retained revision 2 with value 11. Only the damaged header fails. |
| Single writer and journal | Revision 4 with receipt 1, then restored revision 5 with receipt 2. Both stale copies remain at revision 3. |
| Two writers and two journals | Checkpoint 5, value 77, slots 0 and 1023. Restored server 7, value 111 with both sequence-2 receipts. The stale server pair stays at 3 and the initial slot-1023 journal at 2 has no receipt. |

Each host and observer profile rejected eight substitutions, including
a valid foreign journal at the expected revision, swapped slots, stale
server and journal images, a different checkpoint transcript, a repaired
negative control, a damaged restore and a newer journal in the stale
position. Reinstalling the originals passed. Each host passed one
read-only unit test and all 13 storage decision tests per profile,
plus strict observer Clippy. Source reconciliation found 12,993
decisions in 257 files, 5,776 blind spots and 7,908 individual tooling
gaps. No new individual runtime gaps were reported.

Four fresh drills with controller and CLIs built from `49a6b059` also
passed on the same two hosts in both CLI profiles. They added 340
verified command outcomes and 1,144 files. A local PowerShell 7.6.10
exercise substituted the prior Windows ZIP for the network download
and used the Windows receipt metadata. It ran both Cargo commands
on macOS against both extracted profiles. Actionlint 1.7.12 passed.

To replay the [local archive](decisions/incident-images-49a6b05.sha256),
keep the [earlier archive](decisions/incident-replay-4fd0e45.sha256)
under `target/archived-proof`, verify the new checksum and extract
to a fresh directory. From the source revision, run

```bash
cargo +1.100.0 build --offline --locked -p xtask
bash "$extracted/tests"
bash "$extracted/check"
```

Use an absolute path for `extracted`. Fresh extraction reproduced
the reports, read-only checks and substitutions on macOS. Final
candidate and off-machine archive acceptance remain open.

### ThreadSanitizer proof replay on macOS arm64

[Hosted run 49215925916](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520448)
on `1426e0d6` hit the workspace command deadline at 2700.54 seconds.
Cleanup succeeded. The last xtask harness had 362 passes, three ignored
and two unfinished tests. Its logs showed no reported race or failed assertion.
CPU samples of both unfinished tests on the same source showed software
SHA-256 compression during runner and fixture hashing.

With nightly-2026-11-12 and the repository's external runtime, adding
`--config profile.test.package.sha2.opt-level=3` to the TSan test command
kept instrumentation, workspace debug builds, all proof reads and the
45-minute deadline. The soak control took 258.01 seconds originally and
5.28 seconds with the override. The copied-proof control passed in 23.69
seconds with the override. The original copied-proof diagnostic was stopped
after 54.46 seconds following sampling. Concurrent local work varied between
runs, so these timings are diagnostic. The full local xtask binary on
`1426e0d6` with that override passed 364 tests with three ignored in 266.05
seconds. The [local archive pin](decisions/tsan-3bdb4db8.sha256) covers the
hosted ZIP, samples, build recipe and logs. Its restored `bash check` passed.

On `3bdb4db8`, xtask unit tests passed 374 with three ignored in both debug
and release. Formatting, strict xtask Clippy and inventory reconciliation
passed. The tooling backlog remains 7,908. Full hosted workspace TSan with
the changed command remains open.

### Focused workspace sanitizer dispatch at 3d45c22a

The [focused run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49225783048)
selected one macOS thread sanitizer job. The initial API page listed only
eight jobs. A subsequent response confirmed all 12 other jobs skipped.
[Archived routing evidence](decisions/thread-dispatch-3d45c22a.sha256)
includes both responses and 19 local job-selection cases spanning PR,
push, tag and every combination of manual switches on branches and tags.
The restored check and actionlint 1.7.12 passed. This verifies selection
only. Use the [dispatch instructions](qualification-automation.md#run-one-hosted-workspace-threadsanitizer-check)
to collect execution evidence separately.

### Sanitizer calibration and command selection at 85d3a3d3

The [sanitizer runner](../xtask/src/sanitizers.rs) now checks the expected
race marker and the volatile write frame together when examining stderr,
in addition to the bounded command's marker check. The quiet control
rejects race output. All cases require a dyld record for the selected
runtime. The existing [hosted ZIP](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151406520448)
passed all three calibration log replays. Wrong paths, missing markers,
missing frames and a race on the quiet path failed as expected. The ZIP's
original workspace timeout still stands.

| Decision | Independent inputs or alternatives |
|---|---|
| Loader line | A dyld prefix with an exact runtime path succeeds. An unrelated prefix with the same path fails. A dyld prefix with a changed suffix or missing delimiter fails. |
| Race trace | The marker and frame together pass. Removing either one fails. |
| Calibration result | Valid load and expected output pass. An invalid load with expected output fails. A valid load with unexpected output fails. |
| Diagnostic branch | Both the quiet and intentional-race arms are exercised. |
| Sanitizer name and command | Both address and thread arms have exact names, arguments and deadlines. Only thread sets the SHA-256 package optimization. |

Six [ledger controls](decisions/current-scope.json) cover three conditions
of the form A AND B and three two-arm matches. Twelve named mutations
bind to these controls. Three more check workspace scope, all features
and the dependency optimization. The full and parent-comparison plans
matched across 140 profile jobs. Both include all 15 cases once per Unix
host per profile.

On macOS arm64 and Docker Linux arm64, debug and release each caught
15 of 15, with two passing baselines and 51 commands per run. The
[local archive](decisions/calibration-85d3a3d3.sha256) restored cleanly.
Run `bash audit` from its extracted directory to check all four receipts,
process reports, expected failures, plans and calibration logs. Strict
xtask Clippy passed on macOS. Reconciliation found 12,997 decisions,
257 files, 5,776 blind spots and 7,906 individual tooling gaps. Four
decisions are newly visible outside the assertion macro. This is source
evidence only. The separate hosted TSan dispatch targets an earlier
revision and cannot qualify this checkout.

### Hosted receipt capture and 44-worker replay at 3f120995

The [capture command](qualification-automation.md#pin-extracted-hosted-receipts)
creates a sorted inventory for every downloaded job and refuses to
overwrite the original pins. On macOS and Docker Linux arm64, all 35
R1 planner tests passed in both profiles. The two release builds produced
identical bytes for the 44-worker capture. Each digest also matched an
independent sorted shasum inventory. The pins file SHA-256 was
`fce83ed21dce18f0e81c515335051abbd6075d1b244a3a7e10aea426790e0b5f`.

[Attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916)
at `1426e0d6` supplied 26 Linux debug shards, 17 Linux release shards and
Windows logical publication. These include the earlier eight receipts.
The restored [archive](decisions/hosted-44-3f120995.sha256) verified
5,463 cases across 21,856 commands. No receipts were rejected. At capture
time 95 jobs were pending, so verification correctly exited 1. To replay,
build the release xtask at `3f120995` with the candidate and base available
in Git, extract into a fresh directory and run `bash "$extracted/audit"`
from the repository root using an absolute path.

Strict macOS xtask Clippy and inventory reconciliation passed. The inventory
has 13,010 decisions, 257 files, 5,785 blind spots and 7,919 individual
tooling gaps. The 13 added tooling decisions still require individual
evidence. This partial run covers the original PR revision only.

### Hosted pin publication and error propagation at ce04c8ac

A failed write to the final filename could leave a partial index and
prevent a retry. [Capture](qualification-automation.md#pin-extracted-hosted-receipts)
now stages the complete file on the same filesystem and creates the final
name with a hard link. A test writes a prefix and returns ENOSPC, checks
that the original error survives and retries successfully. A second test
case creates a competing final file during staging. Its bytes survive
and the losing publisher reports AlreadyExists. Both paths retire their
temporary directory. This tests ordinary errors on hard-link-capable
local storage. It provides no power-cut guarantee.

The [ledger](decisions/current-scope.json) binds two iteration controls
over files and receipts, plus nine error propagation controls for replay
inventory, JSON decoding, job shape, filename conversion, capture
inventory, per-receipt digest creation, staging, writing and linking.
APFS rejected the invalid filename at creation with errno 92. The
corresponding directory-entry test and mutation run on Linux only.

The [restored evidence](decisions/hosted-pins-ce04c8ac.sha256) verified
10 mutations per profile on macOS arm64 and 11 per profile on Docker
Linux arm64. All 42 expected test failures and 158 command records passed
the archive audit in debug and release. Run `bash audit` in the extraction.
The macOS planner suite passed 37 tests per profile and strict Clippy
passed. Replaying the [44 original receipts](decisions/hosted-44-3f120995.sha256)
with the new release binary reproduced the exact pins and incomplete
result. Reconciliation found 13,012 decisions, 257 files, 5,785 blind
spots and 7,910 individual tooling gaps. The checks do not establish
compiler MC/DC or complete the hosted campaign.

### R3 indexed SQLite history comparison at 9a2584e5

The [updated comparison](sqlite-baseline.md#indexed-sqlite-history-at-9a2584e5)
replaces a repeated history scan with indexed version lookups. The large
verified restore advantage in the previous comparison disappeared.
The macOS and Docker Linux arm64 runs preserved digest
`6057635051539765093` across all eight workers and independently checked
24 restored archive images. Ten SQLite worker tests passed per host per
profile, plus strict worker Clippy on each host. The two existing version
epoch and retained-state mutations were caught in debug and release on
both hosts. The source review reconciled 13,014 decisions in 257 files
with 5,786 blind spots and 7,912 open tooling decisions. Two new error
propagation decisions remain. Deployment measurements and owner acceptance
of workload and service budgets remain open.

### SQLite indexed history rollback at 3e0239f0

The [failure table](sqlite-baseline.md#indexed-history-failure-controls-at-3e0239f0)
covers both key refresh calls, indexed reads, catalog traversal and
rollback before a successful retry. Both macOS and Docker Linux arm64
passed all 15 SQLite worker tests in debug and release and strict Clippy.
The restored archive verified 84 mutation outcomes across 296 commands
and independently reproduced three full-width SQLite images. The source
inventory reconciled 13,018 decisions in 257 files, 5,786 blind spots
and 7,895 individual tooling gaps. These checks cover the comparison
fixture. Compiler MC/DC and deployment acceptance remain open.

### R3 matched history at b432755b

The [1,024-bookmark comparison](sqlite-baseline.md#1024-retained-revisions-at-b432755b)
replaced every key at each epoch. Fresh extraction of the
[archive](decisions/sqlite-history-b432755b.sha256) reproduced the ranks
and checked all 24 images on macOS arm64, including the Docker Linux arm64
outputs. Both hosts passed 15 SQLite tests and the packed worker differential
test in debug and release, plus strict worker Clippy. The two commit-limit
mutations were caught in all four host/profile combinations. On macOS the
controller and both workers rejected 1,025 commits before creating output.
The inventory reconciled 13,018 decisions in 257 files with 5,786 blind
spots and 7,895 open tooling decisions. Deployment and service budget
acceptance remain open.

### Windows follow-up at c33eab88

[Run 49221637647](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49221637647)
passed compatibility and operator recovery on Windows x64. Both downloaded
ZIPs matched GitHub's SHA-256 digests and passed integrity checks. Six
compatibility and four recovery evidence files reported passed and verified
on this revision. The minimum Rust and thread sanitizer checks are separate.

### R1 hosted replay through all Windows workers at 73554923

[Attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916)
on `1426e0d6` supplied 66 of 139 scheduled receipts at capture. All 44
receipts from the previous capture retained identical verified entries.
The expanded set covers 8,066 case executions across 32,278 commands.
Counts include both profiles where available.

| Worker | Receipts | Case executions | Commands |
|---|---:|---:|---:|
| Linux debug | 34 | 4,317 | 17,261 |
| Linux release | 29 | 3,683 | 14,726 |
| Windows coordinator debug | 1 | 32 | 137 |
| Windows coordinator release | 1 | 32 | 137 |
| Windows logical publication | 1 | 2 | 17 |

The [archive](decisions/hosted-66-73554923.sha256) includes the ZIPs,
job and artifact metadata, original plans, pins and replay report.
With the candidate and base available in Git, build the release xtask
at `73554923`, extract into a new directory, then run
`bash "$extracted/audit"` from the repository root using an absolute path.
Fresh extraction checked ZIP sizes and hashes, matched independent file
inventories to the captured pins and reproduced the report byte for byte.
The pins SHA-256 was
`59f5647987a4182d4ab9d11a042f615e722fdd0bacbbf42b533bd8b642d0928a`.
No receipt was rejected. Verification exited 1 as required for five
missing Linux release and 68 missing macOS receipts. Windows minimum
Rust and TSan are separate gates.

### Hosted replay input bounds at 61aedb33

The [pin reader](qualification-automation.md#pin-extracted-hosted-receipts)
now enforces the 1 MiB ceiling during the read. A valid document exactly
at the ceiling succeeds. A longer stream stops at byte 1,048,577 and
fails before decoding. An I/O failure after valid JSON propagates, as
does an enumeration error after a valid directory entry. Other cases
cover missing and oversized metadata, malformed JSON, invalid value
types, non-directory artifacts and an invalid filename on Linux.

All eight dispatch tests passed on macOS and Docker Linux arm64 in debug
and release. The [restored archive](decisions/hosted-input-61aedb33.sha256)
verified 34 detections across 126 commands with matching baselines, logs,
process records and scheduled names. Run `bash audit` after extraction.
The updated macOS debug verifier reproduced the previous 66-worker
report byte for byte, including the 73 missing receipts. Strict macOS
xtask Clippy passed. The inventory reconciled 13,021 decisions in 257
files with 5,787 blind spots and 7,889 remaining tooling decisions.
File open and directory open failures still need individual controls.

### Windows minimum Rust at c33eab88 and delivery replay at 26c9f1cf

The [dedicated Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49221450503/job/151423790533)
completed all 11 steps in 21m44s. Both ZIPs matched their published
sizes and digests. The [single-platform verifier](private-delivery.md#verify-one-delivered-platform)
replayed 3,581 payloads, all four package masks, workspace checks and
the 134-cell trace against the Git source. The combined DLL SHA-256 was
`b829f0de1f44e1294969718e93d9581b4ee0310fb6c678f713aa845d5638b5d4`.

The Odin reports bind the same DLL and manifest. Fault modes 0 through
5 reopened at revisions 4, 3, 4, 4, 3 and 3 respectively. Each preserved
retained revision 2 and finished at 4. The NTFS drill recorded Windows
error 112 and reopened revision 3 with zero free bytes before and after
read-only recovery. Removing 53,542,912 bytes of ballast allowed retry
to reach 4 with retained revision 2. Private volume cleanup passed.

The [archive](decisions/windows-msrv-c33eab88.sha256) includes the
original ZIPs, job log, metadata, test logs and replay scripts. Build
`cargo +1.100.0 build --locked -p xtask` at `26c9f1cf` with the Windows
commit available, then run `bash "$extracted/audit"` from the repository
root with an absolute extraction path. Fresh replay checked both Odin
inventories and rejected a changed isolated DLL. macOS and Docker Linux
arm64 produced matching reports apart from verifier identity, rejected
wrong pin, source and lane choices, and passed seven delivery tests in
debug and release plus strict Clippy.

Separately, replaying the existing `afc92dc3` matrix with all 16 packages,
benchmark and fuzz inputs reproduced the original report apart from
verifier identity. The inventory reconciled 13,027 decisions in 257
files with 5,790 blind spots and 7,895 open tooling decisions. These
historical and single-platform checks leave same-source release
qualification open. The original PR job remains cancelled.

### R1 replay through all Linux and Windows workers at 533d3197

At capture, [attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916)
for `1426e0d6` supplied all 34 Linux shards in each profile and all three
Windows receipts. The 66 previous entries matched exactly. Each Linux
profile verified 4,317 cases across 17,261 commands. With Windows, the
71 receipts covered 8,700 case executions and 34,813 commands. No receipts
were rejected. All 68 macOS receipts were missing at capture, so the
verifier correctly returned incomplete.

The [incremental archive](decisions/hosted-71-extra-533d3197.sha256)
contains the last five Linux ZIPs and the updated plans, metadata and
pins. Keep the [66-receipt archive](decisions/hosted-66-73554923.sha256)
under `target/archived-proof`. Build the debug xtask at `533d3197` with
the candidate and base in Git. Extract the incremental archive to a fresh
directory and run `bash "$extracted/restore"` from the repository root
using its absolute path. Restoration verified both archive checksums,
reproduced the saved report byte for byte and matched the independent
inventories. The pins SHA-256 was
`da47293b1fe3be61932fbcacbdd99f499817c7c3d42d3673a4a1e8ad1460fadf`.

### Workspace delivery verification at 533d3197

The [workspace checks](private-delivery.md#workspace-process-and-transcript-checks)
now bind each command to its process outcome and both transcripts.
Using the real Windows controller at `c33eab88`, each altered input
received a fresh matching pin. The prior verifier accepted a nonzero
process exit, timeout, changed stderr digest and duplicate label with
different arguments. All four now fail. Linux arm64 replay at `afc92dc3`
accepted the original and rejected a false pass flag, cancellation,
inconsistent process ID and changed stderr length even with a refreshed
transcript digest. The unmodified 16-package, benchmark and fuzz replay
matched apart from the verifier digest.

All seven delivery tests and 14 named mutations passed in debug and
release on macOS and Docker Linux arm64. Both hosts passed strict xtask
Clippy. Running `bash audit` on a fresh extraction of the
[archive](decisions/delivery-workspace-533d3197.sha256) verified 56
detections across 188 supervised commands, the scheduled names and the
saved positive and negative results. The inventory reconciled 13,029
decisions in 257 files with 5,796 blind spots and 7,883 individual
tooling gaps. Source controls cover the named decisions. Expressions
inside unexpanded macros and compiler MC/DC remain open.

### Delivery transcript replay at 39afc738

The [workspace transcript checks](private-delivery.md#workspace-test-results)
reject empty, failed, filtered, truncated and duplicate-row Windows output.
All five passed the previous verifier after recomputing the transcript
and controller digests. Fresh extraction reproduced all five rejections,
the original Windows report and the historical 16-package matrix with
its benchmark and fuzz reports, allowing for the changed verifier digest.

Each profile produced 73 suite summaries. Counts below apply separately
to debug and release.

| Delivery | Passed | Ignored |
|---|---:|---:|
| afc92dc3 Linux arm64 and x64, each | 1,447 | 28 |
| afc92dc3 macOS arm64 | 1,400 | 21 |
| afc92dc3 Windows x64 | 1,189 | 18 |
| c33eab88 Windows x64 | 1,202 | 18 |

The first mutation run rejected two ambiguous assertion messages
beginning with libtest prefixes. Quoting the fixture text kept the
runner strict. All nine delivery tests and 18 mutations then passed in
both profiles on macOS and Docker Linux arm64. Strict xtask Clippy
passed on both hosts. The [archive](decisions/delivery-transcripts-39afc738.sha256)
verified 72 detections across 244 commands. Run `bash audit` after
extraction. To replay the original inputs, keep the afc92dc3 matrix
and c33eab88 Windows archives in `target/archived-proof`, build the
debug xtask at `39afc738` and run `bash "$extracted/reproduce"` from
the repository root using the absolute extraction path. The inventory
reconciled 13,053 decisions across 257 files with 5,809 blind spots
and 7,889 tooling decisions open. Compiler MC/DC remains open.

### Exact libtest progress notices at 1b5787b2

[PR #116 macOS debug shard 10](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49215925916/job/151407114098)
stopped before mutation because the `r1-run-bind-sources` baseline printed
a 60-second notice. The supervisor recorded exit 0, verified cleanup,
no timeout and 63.31 seconds elapsed. Libtest reported one passing test
in 62.99 seconds. The original parser treated the notice as a verdict.

Replay now permits one exact notice for the named test in the slot after
the single-test heading and before its result. A different name, extra
text, misplaced or repeated notice, absent verdict, wrong outcome or
contradictory summary fails. Timeouts, cleanup checks and test selection
are unchanged. Replaying the original 381-byte stdout against the two
Git revisions reproduced rejection at `1426e0d6` and acceptance at
`1b5787b2`. Both rejected a changed test identity and outcome.

On macOS and Docker Linux arm64, 19 mutation-runner tests passed in each
profile. The resource source-binding mutation and both notice controls
were caught in all four runs. Strict Clippy passed. The [archive](decisions/libtest-notice-1b5787b2.sha256)
verified 12 detections and 60 commands after extraction. Run `bash audit`
inside the extracted directory. From the repository root with a debug
xtask build for Rust 1.100.0 and both Git commits available, run
`bash "$extracted/replay"` using the absolute extraction path.
The inventory reconciled 13,054 decisions in 257 files, 5,810 blind
spots and 7,889 open tooling decisions. The original hosted shard is
still failed and needs a fresh run with the fix.

### Full-size resource replay at 73fdcf91

The source-binding test hashes six sparse files totaling 235,544,576
bytes per inventory. With Rust 1.100.0 at `4b1f8ef4`, two runs of the
prebuilt debug test gave the following elapsed times in seconds. The
middle column changed only the test profile for the sha2 dependency.
The final column also streams proof files through SHA-256 at `73fdcf91`.

| arm64 host | Default | sha2 opt-level 3 | Streaming and optimized sha2 |
|---|---:|---:|---:|
| macOS | 20.69, 19.81 | 3.34, 3.29 | 3.36, 3.34 |
| Docker Linux | 19.06, 18.78 | 3.33, 3.36 | 3.36, 3.31 |

Separate macOS runs with optimized sha2 measured peak RSS of 106.6
and 106.7 MiB before streaming and 8.6 MiB twice after streaming
(`/usr/bin/time -l`). These are local diagnostics on a shared machine.
The workspace test profile keeps overflow checks and debug assertions
enabled. The release profile and fixture sizes are unchanged.

Strict xtask Clippy and both debug and release selections passed on
both hosts (30 tests per profile on macOS and 31 on Linux). They
include short and interrupted reads and an error after a valid prefix.
Both `r1-proof-hash-read` and `r1-run-bind-sources` were caught in
each run. The full plan selects each once per host per profile.
Reconciliation reported 13,055 decisions in 257 files, 5,811 blind
spots and 7,889 open tooling decisions.

The restored [archive](decisions/resource-speed-73fdcf91.sha256)
passed `bash audit` with eight detections and 48 supervised commands.
The isolated delivery replay at `afc92dc3` matched the original report
after excluding only the verifier binary digest. To repeat it, build
the debug xtask at `73fdcf91`, restore the pinned matrix archive and
report under `target/archived-proof`, then run `bash "$extracted/matrix"`
from the repository root using the absolute extraction path.
Hosted qualification of the changed source remains open.

### R7 local archive restoration at a68c235d

The [macOS restore drill](proof-custody.md#local-restore-drill-at-a68c235d)
verified 89 archives (4,841,103,137 bytes) and all 50 nested pins from
the 95 checksum lists added since `70e3c832`. Verification rejected a
real disk-full partial restore. A fresh run passed all 89 transfers.
These checkpoints span multiple source revisions. Off-machine storage,
independent restoration and qualification of one frozen release remain open.

### Proof transfer errors at 9b312ce8

The [restore fault test](proof-custody.md#restore-failure-boundaries-at-9b312ce8)
reproduces the disk-full outcome and checks late failures through the
parent directory sync. All nine proof-set tests passed in debug and
release on arm64 macOS and Docker Linux. Both hosts passed strict xtask
Clippy. Six new propagation controls and the existing transfer control
were caught in each profile. The full plan selects each once per host
per profile. Reconciliation reported 13,055 decisions across 257 files,
5,811 blind spots and 7,883 open tooling decisions.

The macOS release build repeated the 89-archive drill after correcting
the listing pipeline. Its complete output matched the previous drill.
Run `bash audit` in the extracted [receipt](decisions/proof-faults-9b312ce8.sha256)
to check all 28 detections, 108 supervised commands and the replay
comparison. This covers transfer error handling and local byte equality.
The off-machine restore gate remains open.

### R1 platform routing at eefa2caa

Shared tooling changes selected every case and previously scheduled
70 macOS jobs on this branch. The [updated planner](qualification-automation.md#freeze-and-verify-a-plan)
keeps both profiles and all 4,465 distinct cases on a comparison to
`70e3c832`. Of 186 macOS cases per profile, 14 run only on macOS.
Every one of the 4,196 omitted portable repeats is scheduled on Linux.
The comparison keeps four macOS R1 jobs with 93 cases each. This count
excludes native and sanitizer jobs outside R1.

| Plan | Linux cases per profile | macOS cases per profile | Windows cases per profile | Total profile jobs |
| --- | ---: | ---: | ---: | ---: |
| Shared change with base | 4,451 | 186 | 32 | 76 |
| Full qualification without base | 4,451 | 4,382 | 32 | 142 |

Both direct plans matched the frozen case lists and matrices. Replaying
the old policy for `1426e0d6` reproduced the GitHub plan artifact
16718168772 from run 49215925916. These comparisons establish scheduling
only. The new matrix still needs hosted execution.

All 75 selected tests passed in debug and release on macOS and Docker
Linux arm64. Both hosts passed strict xtask Clippy. The shared change,
ledger policy, Linux exclusion, full macOS and native selection controls
were caught in all four runs. The inventory reconciled 13,056 decisions
and 5,811 blind spots with 7,881 open tooling decisions.
Run `bash audit` inside the extracted [receipt](decisions/planner-hosts-eefa2caa.sha256)
to verify 20 detections, 80 supervised commands and all three plan comparisons.

### R7 NAS readback through d9122921

The [SMB drill](proof-custody.md#smb-copy-and-immediate-restoration-through-d9122921)
restored 91 archives totaling 4,841,286,297 bytes. Two subsequent receipt
copies also verified. Direct staging reported unsupported sync on SMB.
The transport used local staging and POSIX fsync with immediate readback.
The strict verifier and local originals remain intact. Restore after
reconnect, independent custody and final candidate qualification remain open.

### Hosted R1 dispatch and operator replay at 817fb5ec

[Run 49248407464](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49248407464)
used base `70e3c832` for PR #116. Attempt 1 produced plan artifact
16732459125. Its GitHub digest and every ordered case list matched
the frozen plan. Dispatch verification found the planner, 70 Linux,
four macOS and two Windows profile jobs, plus the separate Windows
logical publication job. The 74 Unix selections matched local worker
listing output on macOS and Docker Linux. All 77 worker receipts were
pending at capture. This comparison establishes dispatch only.

The separate Linux and Windows operator jobs used GitHub merge revision
`ca76a308` and historical engine artifacts from `2bc8e795`. Offline
replay of the downloaded debug and release outputs checked 85 commands
per drill. The locally built observer reopened 23 images and rejected
a damaged header in each of the four drills.

Verify the [archive pin](decisions/dispatch-817fb5ec.sha256) and extract
into an empty directory. From the repository at `817fb5ec` with the
release xtask and Rust 1.100.0 dependencies available, run
`bash "$extracted/restore"` with the absolute extraction path. Fresh
extraction passed and the NAS copy under `qualification-817fb5ec/dispatch`
matched on immediate readback. Final worker receipt verification remains open.

### Coordinator package replay at d828fee1

The [offline verifier](qualification-automation.md#replay-the-coordinator-before-and-after-package-download)
reuses the recovery oracle and operator process checks. The coordinator
job now downloads the second upload by ID, checks its digest and replays
both extracted runs against the producer's two evidence pins.

PR #116 run 49248407464 produced the Linux and Windows x64 pairs at
test merge `ca76a308`. On macOS arm64 a fresh private package build
at `d828fee1` exercised both profiles and the actual PowerShell replay
step with local ZIPs. macOS and Docker Linux arm64 independently replayed
all three pairs with identical summaries. The six receipts cover 60
commands and 48 recovery schedules. No Windows executable ran locally.
Hosted execution of the new workflow step remains open.

Thirteen negative checks per hosted pair rejected mismatched pins,
reused first receipts, failed, late, missing, reordered and renamed
commands, wrong package or compiler identity, changed executable hashes,
missing build retirement, a changed recovery value with updated hashes,
and changed log bytes. All four earlier operator receipts and their 92
images passed again after extracting shared verification code.

The debug and release selections passed 20 tests each on macOS and
Docker Linux arm64. Both hosts passed strict xtask Clippy and caught
all seven binding mutations in each profile. The inventory reconciled
13,096 decisions in 258 files, 5,846 blind spots and 7,915 open tooling
decisions. The new verifier adds tooling decisions outside these pairs.

Verify the [archive digest](decisions/coordinator-pair-d828fee1.sha256),
extract into a fresh directory, then run `bash "$extracted/restore"`
from the repository at `d828fee1` with its release xtask. Fresh extraction
verified 28 detections, 104 supervised commands, all three receipt pairs
and 26 altered inputs. The NAS copy under
`qualification-d828fee1/coordinator` matched on immediate readback.

### Complete hosted worker replay across the four attempts of PR #116

[Engine checks 49248407464](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49248407464)
finished successfully on attempt four at `817fb5ec`. GitHub cancelled
the first three ThreadSanitizer jobs before runner acquisition. The
fourth ran the workspace successfully. Each partial retry also listed
the same 78 completed R1 executions under new check IDs. Their original
execution times, runner IDs and steps were unchanged. Each execution
finished before its copied check was created.

The [retry verifier](qualification-automation.md) now retains the selected
execution and artifact suffix for those copies. All 77 worker results
matched the first attempt exactly after replaying the four attempts.
This covers 9,340 case executions and 37,197 commands across the scheduled
profiles, with zero missing or rejected receipts. Counts include repeats
across hosts and profiles. This closes the worker replay for this dispatch.
A complete release matrix and compiler MC/DC remain open.

The NAS directory `qualification-817fb5ec/hosted-retries` contains the
[replay archive](decisions/r1-retry-817fb5ec.sha256) and
[mutation receipts](decisions/r1-retry-controls-817fb5ec.sha256).
Verify both manifests from that directory. Extract the archive into a
fresh directory and run `bash "$extracted/restore"` from the repository
with the updated release xtask and original commits available. Fresh
extraction verified the plan and worker ZIP digests, reproduced all
results and rejected four separately re-pinned histories with changed
steps, runner, conclusion or a simulated planner rerun. The NAS copy
matched on immediate readback. Independent custody remains open.

On both macOS and Docker Linux arm64 the 22 dispatch tests passed in
debug and release. Run `cargo +1.100.0 test --locked -p xtask --bin xtask dispatch::`
and repeat with `--release`. The five new `r1-carried-` mutations were
caught in each profile on both platforms. The twelve existing
`r1-retry-` controls were caught in both profiles on macOS, for 44
detections overall. The macOS debug xtask binary suite passed 391 tests
with three ignored. Strict xtask Clippy and workspace formatting passed.
The inventory reconciled 13,102 decisions in 258 files, 5,849 blind
spots and 7,921 open tooling decisions, including the new helper.

### Combined candidate replay for merged main at `ab15359e`

The [candidate mode](qualification-automation.md#check-a-full-candidate-against-one-source-tree)
adds eight required pins to the existing full-plan index. It replays the
campaigns and minimum-Rust controllers against the same extracted Git
tree. The tested source was `ab15359ebfa70a9dc2703b0c93254e262c57b923`.
Results from the follow-up checkout were excluded after the first local
runner reported a different revision. Rebuilding xtask inside a clean
checkout of the merge fixed the source selection.

* All sixteen private packages verified with Rust 1.100.0. Linux x64 and
  Windows x64 came from the [merge workflow](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49293802416).
  macOS arm64 ran on APFS. Docker Linux arm64 ran the database on ext4
  with memory-backed workspace build storage. Both arm64 lanes ran
  locally with Odin and all three isolated package profiles. The Linux
  trace used the existing offline registry at Cargo's default location.
* [Bounded ASan](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49293802355)
  retained 20,881 completed executions across all 22 targets. The
  macOS campaigns covered three release benchmark samples with compaction,
  a 60-second native soak with 74 completed rounds and the resource
  envelope. These are short observations without deployment thresholds.
* All eight entries verified. **The full index is incomplete.** It lists
  seven missing pins for both Unix worker sets, two Windows coordinator
  profiles, Windows logical publication and both parent coverage replays.
  The scheduled source-specific checks from #116 cannot fill those slots.
  No distribution or release qualification follows from this result.
* A negative replay swapped the Windows and fuzz pins independently,
  altered the resource archive and re-pinned a different soak revision.
  The index rejected exactly those four entries and retained the others.

The [archive digest](decisions/candidate-index-ab15359e.sha256) pins
`qualification-ab15359e/index/candidate-index-ab15359e.tar.zst` on the
NAS. Verify the digest, extract into a new directory and run
`bash "$extracted/restore"` from a repository with the original commit
and the updated release xtask. The script requires two incomplete
reports and checks their exact missing and rejected groups. Fresh
extraction from the NAS reproduced both reports byte for byte.
A separate Docker Linux release build reproduced both macOS reports
byte for byte. Immediate readback leaves independent custody open.

macOS passed 394 xtask binary tests with three ignored, 43 selected
release tests and strict xtask Clippy. Docker Linux arm64 passed 44
selected tests in each profile. Both macOS profiles caught all nine
`r1-candidate-index-` controls and the existing `r1-run-bind-revision`
control. Source review reconciled 13,117 decisions in 259 files,
5,860 blind spots and 7,936 open tooling decisions. Compiler MC/DC
and final candidate acceptance remain open.

### Windows controls and parent coverage at `ab15359e`

The same candidate now has **13 of 15 pins**. The two full Unix
mutation sets remain missing. The index rejected no receipt and still
returned incomplete with degraded coverage.

* [Engine checks, attempt 1](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49293802416)
  supplied three Windows ZIPs. Replay checked the successful job records,
  revision and archive digests. Coordinator debug and release each covered
  32 cases in 137 commands. Logical publication covered two cases across
  both profiles in 17 commands.
* Both arm64 collectors exited 1. Native verification succeeded on both
  hosts. Of 68 parents each, macOS measured 59 and Docker Linux measured
  60. Eight parents on both had no production branches in scope
  (`study-peer` CLI and service diagnostics, both macro integration tests,
  replication audit CLI and the three xtask parents). The Linux architecture
  test also had no runnable tests on macOS. Child processes remain outside
  the parent measurements. Workspace MC/DC remains open.

Verify the [digest](decisions/candidate-join-ab15359e.sha256) for
`qualification-ab15359e/join/candidate-join-ab15359e.tar.zst` on the NAS.
Extract into an empty directory and run `bash "$extracted/restore"` from
the repository with release xtask at `853a4123` and the candidate in Git.
A fresh NAS extraction reproduced the report byte for byte. The archive
includes the Linux verifier output and profiles but omits Linux build
objects. The combined replay uses the saved native verification receipts.

### Joining hosted Unix workers to a candidate plan

[Bundle replay](qualification-automation.md#include-github-workers-in-a-bundle)
can use a hosted Linux or macOS run independently. The bundle checks
the original dispatch against Git, compares that host's job rows and case
lists to the requested plan and replays the raw worker logs. Supplying
both local and hosted pins for one platform fails replay.

* The [PR #116 run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49248407464)
  at `817fb5ec` passed the complete **affected** schedule. All 70 Linux
  and four macOS worker results matched the earlier four-attempt replay.
  Both Windows coordinator profiles and logical publication passed.
  macOS and Docker Linux arm64 produced byte-identical reports.
* At `ab15359e`, the [main run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/49293802416)
  scheduled the full Linux selection. The saved in-progress capture
  verified 15 workers with 1,912 case executions and 7,645 commands.
  The 55 missing workers kept Linux incomplete. The reduced macOS
  schedule was rejected against the full plan. The candidate remains
  at 13 of 15 pins with coverage gaps.
* Separate negative checks rejected a changed jobs file, changed case
  list, wrong descriptor digest, changed inventory pins and competing
  local and hosted keys. After restoring inputs the original partial
  report reproduced exactly.

The [two digests](decisions/hosted-bundle-ab15359e.sha256) cover files
under `qualification-ab15359e/hosted-partial` on the NAS. Verify both,
extract into a fresh directory and run `bash "$extracted/restore"` from
the repository with the current release xtask. Run
`bash "$extracted/extra"` after restore. For the completed dispatch,
extract the [original archive](decisions/r1-retry-817fb5ec.sha256) into
`$extracted/hist`, then run `bash "$extracted/hist/combine"`. Compare
`hist/recheck/report.json` with `expected-817fb5ec.json` in the extracted
directory. Immediate NAS readback leaves independent custody open.

macOS passed 395 xtask binary tests with three ignored, strict xtask
Clippy and workspace formatting. The 29 selected tests passed in debug
and release on both arm64 hosts. Source reconciliation counted 13,131
decisions in 259 files, 5,864 blind spots and 7,950 open tooling records.
The four `r1-bundle-` controls and nine `r1-hosted-guard-` controls
were caught in each macOS profile. Fresh NAS extraction reproduced both
the partial Linux report and the complete historical report byte for byte.

### Automated staging of hosted R1 receipts

[Stage hosted downloads](qualification-automation.md#include-github-workers-in-a-bundle)
with `xtask qualify stage-hosted`. The command uses the dispatch plan,
original attempt, retry history and extracted inventory pins. It checks
every supplied platform before copying worker files and prints the
digest of the finished bundle index. Run `verify-bundle` separately.

* The four-attempt PR #116 capture at `817fb5ec` produced the same 77
  verified worker results as manual assembly. The earlier 15-worker
  Linux capture at `ab15359e` still reported 55 missing Linux jobs.
  Automatic staging produced identical pins and replay reports on
  macOS and Docker Linux arm64. The full candidate still lacks complete
  Unix evidence and has degraded parent coverage.
* Reusing a destination preserved its original index. Requesting the
  full schedule for the reduced macOS selection failed before creating
  output. A changed Linux case list failed inventory verification and
  left no bundle index. Restoring the original bytes and retrying in
  a new directory succeeded.
* macOS passed 398 xtask binary tests with three ignored, strict xtask
  Clippy and workspace formatting. All 32 selected release tests passed
  there and all 32 passed in both Docker Linux profiles. Reconciliation
  counted 13,179 decisions in 260 files, 5,875 blind spots and 7,998
  open tooling decisions. These checks do not prove compiler MC/DC.

Verify the [archive digest](decisions/stage-hosted-arm64.sha256) under
`qualification-ab15359e/staging` on the NAS. Extract into a fresh
directory and run `bash "$extracted/restore"` from the repository with
release xtask. It loads the two earlier captures from the NAS, verifies
their archive digests, stages both bundles and compares their pins
and reports. The separate `bash "$extracted/docker"` check uses the
local offline Rust volume and image recorded in the script.
Fresh extraction reproduced both reports and the failed-copy retry.

### Coverage replay and exact process timings

* Both [arm64 parent replays](coverage-executables.md#direct-child-and-xtask-coverage-at-ab15359e)
  at `ab15359e` now include all five direct child groups and separate
  tooling reports. The paired comparison remains incomplete with eight
  shared gaps and a ninth on macOS. Counting child or tooling branches
  as production parent outcomes would misstate coverage.
* [Exact timing replay](coverage-executables.md#exact-process-timing-replay-at-e02dc798)
  fixes a false failure found while checking the compiler diagnostics.
  The change enables exact parsing in xtask and preserves strict
  process receipt equality. All four collections of 24 compiler cases
  at `e02dc798` replayed on their native hosts and agreed across hosts.
  The original failed collection remains archived. Evidence at this
  later commit cannot fill a slot on the earlier candidate.
* On macOS arm64 both profiles passed 399 xtask binary tests with
  three ignored. Docker Linux arm64 passed all 28 targeted tests in
  each profile. Workspace formatting, strict xtask Clippy and source
  reconciliation passed. The ledger retains 13,179 decisions in 260
  files and 5,875 blind spots. Compiler MC/DC remains open.

### CLI state verification at f2e1aa8a

* [Independent CLI reads](coverage-executables.md#independent-cli-state-checks-at-f2e1aa8a)
  verify Study enrollment, current and retained state after a broken ready
  pipe, and local capture without a follower acknowledgment. Both arm64
  hosts passed 12 targeted tests and caught all 13 selected mutations in
  each of debug and release. Formatting, strict Clippy on the three
  affected packages and source reconciliation passed on macOS.
* Both full collections replayed from the NAS, including 73 direct child
  profiles per host. Production parent measurement reached 62/68 on
  macOS and 63/68 on Docker Linux. The comparison remains incomplete.
  Both macro integration parents and three tooling parents lack production
  measurements. The Linux architecture target also has no macOS tests.
  Keep compiler diagnostics, tooling, children and parent evidence separate.
* The decision inventory still has 13,179 decisions in 260 files and
  5,875 blind spots. Compiler MC/DC and same-source release qualification
  remain open. These reports do not replace any earlier revision's pins.

### Macro and Unix contract evidence at cae0b1c7

* The [paired coverage replay](coverage-executables.md#macro-and-unix-contract-replay-at-cae0b1c7)
  measured 65/68 parents on each arm64 host. All 24 downstream diagnostic
  fixtures now also check expansion errors. All six declaration orders
  produce the same explicit record encoding implementation. macOS runs
  the Unix file and simulated reopen contract alongside Linux.
* Each profile passed 62 test executions on macOS and Docker Linux.
  Both caught 17 emitted-code mutations per profile. Linux caught two
  additional architecture guards. Formatting, strict Clippy on the
  affected targets and source reconciliation passed on macOS.
* Three xtask parents remain empty in production scope. Their separate
  reports cover tooling. Keep the incomplete production comparison,
  compiler MC/DC, 5,875 inventory blind spots and final same-source
  qualification open.

### Paired tooling receipt verification

* [Verifier f6c79305](coverage-executables.md#paired-tooling-receipt-checks-at-f6c79305)
  reconciled all three tooling attachments per host from `cae0b1c7`.
  Both hosts produced identical comparisons. Five independently repinned
  inconsistencies failed as expected. The original three production gaps
  remain open. This did not rerun coverage at the verifier commit.
* The xtask binary suite passed 400 tests with three ignored on macOS
  and 438 with one ignored on Docker Linux in each of debug and release.
  Formatting, strict xtask Clippy and source reconciliation passed on macOS.
  The inventory now records 13,196 decisions across 260 files with
  5,883 blind spots. The 17 additional tooling records retain their
  independent review obligations.

### Paired direct child verification

* [Verifier 312996d8](coverage-executables.md#paired-child-receipt-checks-at-312996d8)
  checked 73 direct launches per host from the existing `cae0b1c7`
  receipts. macOS and Docker Linux produced identical comparisons.
  All 11 child and five tooling negative controls failed as expected.
  This leaves the three production scope gaps and compiler MC/DC open.
* In each profile, the xtask binary suite passed 401 tests with three
  ignored on macOS and 439 with one ignored on Linux. Formatting, strict
  xtask Clippy and inventory reconciliation passed on macOS. The inventory
  has 13,213 records in 260 files and 5,895 blind spots. The additional
  17 tooling records remain subject to independent review.

### Typed users admission, lookup and migration controls

* [Typed users at 7270d0fb](decisions/typed-example-users.md) binds 35
  named decisions and three overlapping expressions to the schema
  integration suite. The first campaign exposed three checks masked by
  later decoder errors. Revised tests make their error precedence visible.
* Both arm64 hosts passed 20 schema and 82 xtask tests in each profile.
  macOS caught 38/38 new controls and Docker Linux caught all 38 plus
  five related schema scratch controls per profile. NAS readback verified
  both campaigns.
* With 13,213 records and 5,895 blind spots unchanged, individual tooling
  gaps declined from 8,032 to 7,994. The handwritten users layer still
  has 121 open records. No compiler MC/DC or release qualification is
  inferred from these manual pairs.

### Typed decoder, writer and migration errors

* [Decoder contracts at cafa3054](decisions/typed-example-users.md#decoder-and-migration-contracts-at-cafa3054)
  exercise engine-valid descriptor mismatches, stored and default text,
  nickname updates, error propagation and whole-draft rollback.
* Both arm64 hosts passed 25 schema tests and 82 mutation and planning
  tests per profile. Each caught all 93 affected mutations in debug and
  release, including 50 new cases. Restoring the NAS bundle reproduced
  the evidence checks for all four runs.
* The clean-source inventory still has 13,213 records in 260 files and
  5,895 blind spots. The 41 named controls and two overlapping expressions
  reduce individual tooling gaps from 7,994 to 7,951. Of 78 open records
  in this example, 65 are propagation sites. Further work must distinguish
  reachable failures from guards already enforced upstream.

### Typed collection and writer allocation controls

* [Refusal paths at 5e7c838f](decisions/typed-example-users.md#refusal-paths-at-5e7c838f)
  add 43 propagation controls and one version guard. Failed setup may
  leave zero, one or two published collections. Failed transactional
  edits abort the entire draft, including an earlier unrelated edit.
* macOS and Docker Linux arm64 passed 28 schema tests, 82 mutation and
  planning tests and 137/137 affected mutations per profile. NAS readback
  verified all four campaigns and assertion values for the 44 new cases.
* Individual tooling gaps declined from 7,951 to 7,907. The typed users
  example retains 22 propagation and 12 other open records. The source
  inventory still contains 13,213 decisions and 5,895 blind spots.
  These results carry no compiler MC/DC or candidate qualification claim.

### Coverage parent receipt consistency

* [Verifier 14c12c9d](coverage-executables.md#parent-receipt-checks-at-14c12c9d)
  checks raw profile attribution for every parent and reconciles covered,
  uncovered and total branches. Both arm64 hosts reproduced the previous
  incomplete comparison. All 28 altered receipts failed as expected on
  macOS, including after extraction from the NAS.
* In debug and release the xtask binary suite passed 403 tests with three
  ignored on macOS and 441 with one ignored on Docker Linux. Strict xtask
  Clippy, formatting and inventory reconciliation passed on macOS. The
  inventory now has 13,223 decisions, 5,898 blind spots and 7,917 open
  tooling records. The ten additional decisions need independent review.
* The three empty production scopes remain visible. The full R1 plan
  against `8e89e1c0` selects 4,822 controls across 78 profile jobs.
  Running that full campaign and qualifying one candidate remain open.

### Soak controller and process agreement

* [Soak replay at d4e1c9b3](soak.md#invocation-and-clock-replay-at-d4e1c9b3)
  checks build and workload commands, process receipt, log bounds and
  elapsed time. macOS rejected all 13 altered receipts previously
  accepted by standalone replay. Both arm64 hosts passed fresh round
  and duration stops. NAS extraction reproduced the five soak summaries
  and the rejection checks.
* The earlier `ab15359e` candidate report replayed byte for byte with
  all eight supplied groups verified and the same seven missing pins.
  New runs cannot supply historical evidence. Deployment soak and
  same-candidate qualification remain open.
* Per profile the xtask binary suite passed 404 tests with three ignored
  on macOS and 442 with one ignored on Docker Linux. Formatting, strict
  xtask Clippy and inventory reconciliation passed on macOS. The inventory
  now has 13,230 decisions, 5,902 blind spots and 7,924 tooling gaps.

### Benchmark workload and process evidence

* [Benchmark replay at bc73677b](private-delivery.md#benchmark-workload-replay-at-bc73677b)
  checked all 13 base cases and four compaction cases. macOS and Docker
  Linux arm64 each replayed three samples per mode from both hosts.
  The four comparisons were identical across hosts. NAS restoration
  reproduced them and the six rejections previously missed by standalone
  benchmark checks within the candidate index.
* In each profile macOS passed 405 xtask tests with three ignored and
  Linux passed 443 with one ignored. Both passed two benchmark driver
  tests. Formatting, strict xtask Clippy and source reconciliation passed
  on macOS. The inventory has 13,245 decisions, 5,911 blind spots and
  7,939 tooling gaps. The new records remain subject to independent review.
* These benchmark-only reports leave 14 evidence groups missing at the
  tested revision. The earlier eight-group index remains incomplete.

### Concurrent rotating records and retained history

* [Native lifecycle runs at e49628c5](soak.md#rotating-workload-at-e49628c5)
  cover 4, 132 and 1,024 records on macOS and Docker Linux arm64.
  At 1,024 records both reached revision 2,106 after 32 rounds under
  the 16 MiB engine cap. Each checked every current and retained pair
  across compaction, reopening, backup and restore. Longer deployment
  runs, additional payload shapes and service budgets remain open.
* Each profile passed two driver tests and the xtask binary suite
  (406 passed, three ignored on macOS and 444 passed, one ignored on
  Linux). NAS readback reproduced the six runs, one historical run
  and four negative controls. Formatting and strict Clippy passed on
  both changed targets on macOS. Source reconciliation counted 13,249
  decisions, 5,912 blind spots and 7,943 open tooling records.

### Nested records and compaction headroom

* [Nested lifecycle checks at b079946a](soak.md#nested-workload-at-b079946a)
  reached revision 2,106 with 1,024 keys and eight retained roots on
  macOS and Docker Linux arm64. Both checked every byte after compaction
  refused an 8 MiB budget at revision 588, reopened all roots and retried
  at 16 MiB. Two larger list layouts still hit the 16 MiB cap. Both
  hosts verified the two preserved images after refusal and after a
  32 MiB retry. Identify peak allocations and measure the crossover
  before changing compaction.
* Debug and release each passed three driver tests and the xtask
  binary suite (408 passed and three ignored on macOS, 446 passed
  and one ignored on Linux). Formatting and strict Clippy passed
  locally. NAS readback reproduced six runs, one earlier receipt,
  five negative controls and both larger-image recoveries. Source
  reconciliation found 13,264 decisions across 260 files, 5,925
  blind spots and 7,958 tooling gaps. Independent review remains open.

### V2 compaction headroom

* [The eaf3c5e8 experiment](compaction-headroom.md) measured both
  retained list fixtures across 468 native attempts on macOS and
  Docker Linux. V2 append staging drove the peak. A 64 KiB streaming
  prototype reduced peak charges by 70–77% and matched every output
  byte. NAS readback reproduced the timing and budget tables.
* Integrate the bounded writer for private native replacement scratch,
  preserve staged backup and generic copy semantics, and qualify the
  changed interruption order and tighter refusal boundaries. The
  prototype has no production or Windows qualification.

### Bounded private V2 scratch at ae98c7ad

* [Native integration](compaction-headroom.md#native-integration-at-ae98c7ad)
  reproduced both one-byte boundaries over 156 trials and retained the
  empty-destination budget guarantee for staged V2 backups. Both hosts
  completed the 32-round nested lifecycle drill and replayed the earlier
  driver receipts. The simulator exercised failures at all 51 tail writes.
* Debug and release each passed 940 tests on macOS (seven ignored) and
  989 in Docker Linux (five ignored). Both profiles on both hosts caught
  all five selected mutations. Three CLI tests, formatting and strict
  Clippy passed on macOS. Fresh NAS extraction reproduced the review.
* Source reconciliation found 13,268 decisions in 260 files, zero
  individual runtime gaps, 7,959 tooling gaps and 5,925 blind spots.
  These counts leave independent review, compiler coverage, broader
  resource pressure and full candidate qualification open. Repeat the
  near-cap interruption and space-exhaustion campaigns with the new
  scratch write order.
