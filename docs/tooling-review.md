# Reviewing qualification tooling

Use the [source summary](qualification.md) for the size of each queue.
The [engine support guide](current-support.md) and
[release gates](remaining-roadmap.md#follow-up-implementation-and-qualification)
describe separate questions. A clean source queue alone cannot certify a
database, a platform or an artifact.

## Assign the cost of review according to the effect of a mistake

| Tier | A mistake could… | Expected evidence |
| --- | --- | --- |
| A | Turn a failure into a pass, drop a required check or accept evidence for the wrong build | Independent expected outcomes, positive and negative controls, source decision pairs where feasible, and mutations that fail the intended test |
| B | Break an operation such as setting up a workload, copying a package or filling a test volume | Successful execution, representative failures and cleanup, with pairs for consequential guards |
| C | Break a demonstration or a diagnostic explanation | Build and smoke tests with observable results |

An unclassified function defaults to A. The [policy](../tools/decision-inventory/src/tooling.rs)
lists specific source files and owners eligible for B or C. This makes
A a conservative queue that includes functions still needing triage.
Review changes to those functions against their callers. If the same
function can admit evidence and run an operation, keep the higher tier.
Revisit the rule whenever a new target reuses a helper. For example,
the package copier is B and export verification is A. The preview's
explanation is C and its rebuild check is A. Benchmark validation,
including reading retained inputs, stays in A.

Each record uses the resolved Cargo target scope. Only tooling records
get a tier. The planner adds suggestions to open records after strict
reconciliation. It cannot issue a disposition, mark a case as executed,
exclude a record or relax the CI plan. Changing tier never closes a gap.

## Which CI jobs run on a pull request

[Engine checks](../.github/workflows/check.yml) uses the complete Git
diff from the merge base to the pull request head, including both sides
of renames. The [selector](../tools/decision-inventory/tests/catalog/impact.rs)
recognizes only the inventory test tree, the three Tier A replay ledgers,
this review guide, the roadmap, the summary and the associated evidence
references. It compares the rest of the scope manifest as structured data.

| Diff | Engine checks |
| --- | --- |
| Review inputs only | Select the scope, then verify the review on Linux. |
| Only the routing workflow and optionally review inputs | Run the engine jobs and the Linux review. |
| Any other change | Run the ordinary engine and R1 selection, including the existing full fallback. |

A change to a test binding, control definition, worker, R1 workflow,
manifest source pin, target or unknown field keeps the ordinary route.
A Git or parsing error fails selection. An absent output defaults to
ordinary CI. Pushes to main, scheduled runs, manual dispatch, tags and
the separate bounded fuzz workflow retain their existing selection.

The Linux review checks CLI and worker preflight, both inventory builds,
Clippy, strict reconciliation, the checked-in summary and the complete
plan tests. It also runs the tracked fixtures in debug and release, audits
the observations and exercises the operational smoke test. It uploads
the compact reports. It never represents an omitted mutation campaign
as a successful qualification. Use full R1 for release evidence.

## Work from a reproducible queue

Run the following from the repository root. CI also compares the
checked-in summary and exercises the independent replay.

```sh
cargo +1.100.0 r1-review
cmp target/r1/review/qualification.md docs/qualification.md
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test plan -- --include-ignored --nocapture
```

To batch propagation checks by target, file and function, use the
generated report. Replace `propagation` with `iteration` to find loops.

```sh
jq -r '.records[]
  | select(.tooling_tier == "A" and .suggestion.work == "propagation")
  | [.target, (.id | split(":") | .[-4]), .suggestion.owner] | @tsv' \
  target/r1/review/review.json | sort | uniq -c | sort -nr | head
```

| Suggestion | Review before recording evidence |
| --- | --- |
| `propagation` | Compare success with the first failing call. Check the exact error, side effects, cleanup and whether the caller can still publish a pass. Group identical contracts only when the same fixture demonstrates them. |
| `iteration` | Check empty, singleton and multiple inputs as applicable. Include a bad later element so taking only the first item cannot pass. |
| `predicate` | Review the ordered source conditions, feasibility, masking and the observable effect of each pair. |
| `alternatives` | Identify each match arm, pattern or early exit and exercise its distinct effect. |
| `manual` | Review predicates wider than 64 inputs separately. This bound limits draft size only. |

For the exact source of a predicate, join on the complete decision ID.

```sh
jq -n --slurpfile inv target/r1/review/inventory.json \
      --slurpfile rev target/r1/review/review.json '
  INDEX($inv[0].decisions[]; .id) as $source
  | first($rev[0].records[]
      | select(.tooling_tier == "A" and .suggestion.work == "predicate")
      | {id, conditions: [$source[.id].conditions[].source],
         pairs: .suggestion.draft_pairs})'
```

Pair `i` flips only input `i`, in source order. The first string should
evaluate to false and the second to true. For `a && (b || c)`, the pair
for `b` is `100` and `110`. Each sibling gets the neutral value of its
parent operator. The planner treats each occurrence as an independent
atom. Real inputs may be correlated, unreachable or skipped by short
circuiting. Review those cases individually before adding controls.
The [existing mutation workflow](mutations.md) still requires an
unmodified baseline and a detected change. Retain the small reviewed
table and the receipts. Regenerate the complete queue on demand.

## Trust boundary and next batches

The [invariant ledger](decisions/tooling-invariants.md) covers 30
constrained sites. Reconcile both the rationale and the whole source
files. The [domain audit](../tools/decision-inventory/tests/trace/domains.rs)
requires each applicable profile to supply exactly the feasible rows
and rejects edited event sets. The abstract classifier continues
to report missing outcomes. These source arguments remain separate
from execution and compiler MC/DC.

Two [command matches](decisions/tooling-dispatch.md) use a separate
compiled routing model. It checks the prologue, declarations, platform
gates, command patterns and destination expressions. A successful
model run gives no evidence of downstream operations. A closed queue
can have zero draft pairs. The plan verifier still checks the tooling
population, gap counts, source bindings and every eligible operand.

1. Keep the [hand-authored verdict and planner fixtures](decisions/tooling-boundary-current.md)
   independent of the planner. A separate [integration test](../tools/decision-inventory/tests/plan.rs)
   evaluates every emitted pair from the root of the postfix tree. It
   checks scope, row identity, changes to one input and both outcomes.
   The replay shares the scanner's expression representation. It cannot
   discover an expression the scanner missed or prove compiler MC/DC.
2. Prioritize Tier A functions that decide whether a run counts. Start
   with missing and stale evidence, supervisor completion, candidate
   identity and coverage aggregation. Use one valid fixture and break
   one obligation at a time. Manually inspect the expected rejection
   and the output that the runner would publish.
3. Reassess the remaining A defaults by function before spending the
   same effort on workload setup or examples. Keep unresolved native
   and delegated obligations visible in the release gates.

## Compare executed rows

The [plan replay](../tools/decision-inventory/tests/plan.rs) checks the
work category, owner, target and ordered alternatives of every open
tooling record. It evaluates the proposed Boolean pairs separately.
The [observation test](../tools/decision-inventory/tests/trace.rs)
answers a different question. Which inputs reached the source when
the existing tests and examples ran?

To reproduce the macOS arm64 observation, fetch the locked dependencies
for the root workspace, decision inventory, fuzz library, SQLite baseline,
atomic models, serialization scale and resource envelope first. Use a Git checkout with Rust 1.100.0.
The commands below use only the local Cargo cache.

```sh
cargo +1.100.0 r1-review
manifest=tools/decision-inventory/Cargo.toml
for mode in debug release; do
  flag=
  if [ "$mode" = release ]; then flag=--release; fi
  cargo +1.100.0 test --locked --offline --workspace --all-features $flag
  cargo +1.100.0 test --locked --offline --manifest-path "$manifest" $flag
  cargo +1.100.0 test --locked --offline --manifest-path "$manifest" $flag \
    --test plan replay_every_tooling_pair -- --exact --ignored --nocapture
  cargo +1.100.0 test --locked --offline --manifest-path "$manifest" $flag \
    --test trace observe_tooling -- --exact --ignored --nocapture
done
cargo +1.100.0 test --locked --offline --manifest-path "$manifest" \
  --test trace check::compare_profiles -- --exact --ignored --nocapture
```

The final command enforces the macOS ledger, including the APFS
checks in `xtask/src/macos_volume.rs`. Linux excludes that module.
To measure Linux, run both observations there and use
[`obligations::audit_all`](#find-the-missing-outcomes-for-every-tier-a-site)
for the last step. Keep its reports separate from the macOS run.
For the four Linux quota modules, also run the
[quota comparison and replays](#linux-quota-replay).

The opt-in trace copies tracked files into a fresh directory under
`target/r1/observed/<profile>` and checks source hashes before adding
probes. Each target gets its own edits. The next target starts with the
original files. The exact-selector test reads source text, so it runs
only in the unmodified workspace suite. The instrumented run excludes
constant functions and the native child setup inside `pre_exec`. A
[private transcript](../tools/decision-inventory/tests/trace/supervisor_inputs.rs)
exercises setup in the parent, recording session and file-limit requests
and checking error order. Native launches register the original digest-pinned
block outside all instrumented spans. No probe runs between fork and exec.
The runner leaves
cross-package includes of the fuzz library alone except for the coordinator
modules, the study peer protocol, shared study record and three derive modules.
The peer fixture checks both enrollments, command arguments, conflicting
writes and retry after an uncertain outcome. For the derives the
runner points the fuzz harness at private copies, leaving the proc-macro
dependency untouched. Macro expansions, unsupported expressions,
platform-specific paths and unselected binaries can remain unobserved.
The probes can affect timing and temporary lifetimes. Use the normal
suite for acceptance and performance measurements.

A failed run leaves its checkout for diagnosis. Move that checkout aside
before retrying. A successful run removes its copy and writes
`observations.json` with source and probe fingerprints, suite counts and
the first reporting thread for each outcome. The `witnesses` map also
records every distinct thread name observed for that outcome. A name
is a lead until an exact test reproduces the event.
The [independent comparison](../tools/decision-inventory/tests/trace/check.rs)
requires matching fingerprints and evaluates each profile separately.
It produces `target/r1/observed/comparison.tsv`, keyed by full decision ID.
A row marked `complete` satisfies the observation rule below. A row
marked `partial` has at least one event. `unseen` means no event.

| Construct | Observation rule per profile |
| --- | --- |
| Residual | The operand of `?` both continued and returned an error or absence. |
| Iteration | The iterator yielded one and multiple items and reached exhaustion for empty, singleton and longer inputs. A break alone supplies no exhaustion event. |
| Match | Every indexed arm body ran. |
| Pattern, let-else or simple predicate | Both outcomes occurred. |
| Compound predicate | For each atom, a false and a true evaluation changed the result and all other jointly evaluated atoms agreed. The checker replays the result and short-circuit mask. A skipped atom cannot witness its own pair. |

The trace stores up to 15 atoms in a 32-bit row. Bit zero is the result.
Each two-bit field from bit one upward encodes skipped, false or true as
0, 1 or 2. Wider expressions remain unobserved. This is source-level
masking evidence and cannot establish compiler MC/DC, a particular error
code, cleanup, or detection of a changed implementation.

The comparison checks the new named verdict controls and requires the
observations in the following ledgers on replay. The ledgers store compact
witness references. Keep the raw profile outputs local.

| Ledger | Required evidence | Disposition |
| --- | --- | --- |
| [Examples and diagnostics](decisions/tooling-observed-examples.md) | The site ran and the program produced its checked output | E for Tier C smoke coverage |
| [Verdicts](decisions/tooling-observed-verdicts.md) | Both profiles satisfy the source rule | G pending control review |
| [Campaigns](decisions/tooling-observed-campaigns.md) | Both profiles satisfy the source rule | G pending control review |
| [Inventory and comparator](decisions/tooling-observed-inventory.md) | Both profiles satisfy the source rule | G pending control review |
| [Deterministic replay](decisions/tooling-observed-replay.md) | Both profiles satisfy the source rule | G pending control review |

## Find the missing outcomes for every Tier A site

After both source observations, run the [independent audit](../tools/decision-inventory/tests/trace/obligations.rs).
It reads both profiles in a single invocation. Use `--release` before
`--test` to repeat the audit with the optimized checker.

```sh
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace obligations::audit_all -- --ignored --exact --nocapture
head target/r1/observed/obligations.tsv
```

The file contains one row per open decision. Look up its ID in
`target/r1/review/inventory.json` for the operand text and source location.
Each profile has its own column. Two empty columns mean the source rule
passed in both profiles. Review effects and mutation controls before
recording a disposition.

| Missing entry | Fixture to add |
| --- | --- |
| `continued`, `residual` | Reach a successful operand or the first real failure of the selected call. |
| `first`, `later` | Yield an item, then a second item. |
| `end-empty`, `end-one`, `end-many` | Exhaust the iterator after zero, one or at least two items. |
| `arm-N` | Enter the zero-based match arm, including its guard. Repeated pattern text still identifies different arms. |
| `true`, `false` | Exercise the missing binary outcome. |
| `atom-N` | Supply an independent pair for that zero-based operand. |

For compound conditions the audit builds an expression tree and enumerates
Boolean inputs using Rust short circuiting. Two observed rows must admit
full inputs that differ only at the selected atom and change the result.
This cross-checks the observation classifier's mask arithmetic. A row with
an impossible skip or result fails the audit. Each current decision fits
the trace's 15-atom limit.

The audit also tests the classifier with a complete set of possible rows,
removes the evidence for each required outcome, and duplicates the surviving
rows. Each distinct removal must prevent a complete verdict. The same
controls run on complete natural evidence within each profile. These
controls test the classifier. Synthetic inputs never enter the observation
report or qualify a site. Keep the generated TSV local.

### Generate fixture inputs

The same audit writes `target/r1/observed/fixture-plan.tsv`. Each open ID
has separate debug and release rows. Sort by owner to find decisions that
can share setup. The plan distinguishes targets outside the suite, unseen
sites, partial inputs and sites ready for control review. The last column
gives a reporting thread per existing event. For each obligation the
planner prefers a pair that reuses observed inputs. It prunes redundant
additions and checks that the classifier needs each remaining suggestion.
Correlated inputs may make a suggested row infeasible.

For a compound predicate, `0-=0` means the first atom is false, the second
is skipped and the result is false. For a binary decision use 0 and 1.
Match events are zero-based arm numbers. Loop events 1 through 5 mean
first item, later item, exhausted empty, exhausted singleton and exhausted
multiple. Use `needed` for their names. Only a rerun with real fixture
inputs can change the observations.

Use [fixture reuse](../tools/decision-inventory/tests/trace/reuse.rs)
to find a smaller set of setups to extend. The audit writes
`target/r1/observed/fixture-reuse.tsv` with one row per open decision and
observed event, or a single unseen row. Within a target, a numbered
batch shares a qualified thread name for that exact event in both builds.
The planner takes the test covering the most remaining events, breaking
ties by target and name. This is a greedy starting point. It does not
establish a minimum or confirm that a thread is a runnable test.
Single-profile events and events without a shared name stay unassigned.
Join on the decision ID in `fixture-plan.tsv` for the missing inputs.
A replay still has to verify each control separately.

The runner appends [tracked fixtures](../tools/decision-inventory/tests/fixtures)
after the original module in disposable builds. Put xtask test modules
under `artifacts`, `planning` or `workloads` mirroring the path relative
to `xtask/src`. For other modules, mirror the full repository path under
`local`. Stage the file before observing. Both observation and
mutation builds use the same fragments and fingerprint their contents.
A private inline module can use a dedicated fragment, currently
`workloads/maintenance_space/native.rs`. The runner parses the module
and inserts the fragment just inside its closing brace. It refuses to
move any inventoried decision or operand. The module's original platform
configuration still applies.

Use isolated directories and fixed transcripts for local decisions.
A replayed transcript cannot qualify the recorded platform or executable.
The two resource-envelope binaries run their own unit tests. Their
replays accept only `tests_local` witnesses. The fixtures use small
databases, fixed digest expectations and private scratch directories.
The base binary runs with its default features so the original feature
check executes unchanged. The compound binary enables fault injection.
The near-cap benchmarks and quota campaigns still require separate runs.

### Detect missing comparisons

An edit can skip a verification loop and every assertion inside it.
For selected model tests and the calendar driver, the disposable build
redirects unqualified `assert!` and `assert_eq!` calls through
[forwarding macros](../tools/decision-inventory/tests/trace/checked.rs).
They run the original check once, then record the argument text on the
calling thread while collection is active. Only the macro path changes.
Its width stays fixed so the original operand offsets remain valid.
Appended test assertions and nested modules stay outside the rewrite.

Derive counts from the input sequence. For example, the calendar fixture
expects eight current task lookups plus eight per retained day. The
namespace fixture expects three persistence layers per publication and
none after a refused lease. Choose a distinct expression prefix without
whitespace. A missing, extra or renamed comparison fails the test.
The counter has no access to the selected mutation. Counts supplement
the value checks and never supply missing natural branch outcomes.

Use `absent` only for a check that must never run for the selected
input. Pair it with a positive control. A misspelled prefix alone
would otherwise satisfy the expectation.

The namespace and packed-image tests each run in a separate process
during observation. Each starts with a fresh `OnceLock` independent
of the parallel suite's execution order. The suite excludes these
two tests and the summary counts each once. The nonblocking pipe fixture
also gets its own process, so a concurrent fork cannot keep its writer
open. It deliberately holds a second writer, verifies that draining the
buffer does not signal EOF and checks EOF after the last writer closes.

The lifecycle fixture supplies three real revisions to the example's
nested verifier, including two retained snapshots. The test dispatch
replaces only the directory argument block. A separate invocation still
runs the native example through backup, restore and compaction.

### Packaging probe

The [Rust probe fixture](../tools/decision-inventory/tests/fixtures/local/probe/rust/src/lib.rs)
checks kind selection, ownership, cloning, map replacement, retained
values, depth and width in the standalone Rust test binary. The disposable
manifest has its own workspace so Cargo cannot enroll the copy in an
outer checkout. In addition to construction, clone and collection
operations, two read fixtures can suppress a successful handle or
type binding in `wp_read_bytes`. They check exact, short and empty
reads, busy close and release. Four additional fixtures exercise 21
[guard sites](../tools/decision-inventory/tests/trace/probe_guards.rs).
The adapter pins the probe source digest and restricts each site to a
named fixture. A control can reject a valid request or suppress a valid
copy or drop. It cannot allow an invalid pointer through a guard.
The handle overflow test supplies a synthetic saturated count.
These tests do not identify a delivered library or verify a C consumer.

### Offline storage drills

The [native inputs](../tools/decision-inventory/tests/trace/native_inputs.rs)
adapter builds the two feature-free examples as disposable Unix test
executables. It checks substitution counts and preserves decision offsets.
The [disk-full fixture](../tools/decision-inventory/tests/fixtures/local/examples/native_faults.rs)
scripts permission, ballast and failed maintenance responses. It reopens
the simulator's durable bytes in a scratch directory and runs real backup,
restore and compaction on retry. A missing backup and partial restore
distinguish the two cleanup paths.

The [quota fixture](../tools/decision-inventory/tests/fixtures/local/tools/quota/fixture.rs)
locates one write and all three syncs on an independent copy. It fails each
in turn on a fresh simulator, supplies the expected native diagnostic and
compares the controller's in-memory output with independently formatted
current and retained rows. Seed, inspection and retry use a real scratch
file. These checks exercise controller behavior. Native quota, disk
exhaustion and writeback qualification still require their own platforms.

The [resource build fixture](../tools/decision-inventory/tests/fixtures/local/tools/resource-envelope/build.rs)
compiles a private copy of the build script as an integration test. It
compares all Cargo directives for an archived engine with the allocation
hook and one with a similarly named function. Cargo still uses the
unmodified script when it builds the package.

### Atomic models and transport setup

The [Loom fixtures](../tools/decision-inventory/tests/fixtures/local/tools/atomic-model/src)
exercise reservation, budget admission, peak sampling and final-owner
release in a single model thread. A recorder forwards unconditional
stores and checks their values independently of the final counters.
Additional fixtures run the three-thread models with their existing
preemption bound. The handle check starts with room for both workers
and repeats at saturation. Scripted arguments select normal release,
relaxed release and omitted rollback. The negative cases require the
specific model diagnostic. The bounded joins use a separate cleanup guard.
Keep the standalone scheduling campaign and native lifetime tests.

Only the pre-worker socket setup loops in the private Rust consumer and
CRDT migration example are eligible for the additional loop controls.
The fixtures read back the timeouts on the real loopback endpoints.
Worker creation, transport operations and joins are outside these controls.

The fuzz library imports both the derive implementations and the
replacement publisher directly. The [staging helper](../tools/decision-inventory/tests/trace.rs)
redirects those imports to separate copies inside the disposable
fuzz crate. The linked database and proc macro compile the original
files. Only the named six-step publication test may exercise the
replacement probes. The scripted directory collision and refusal tests
virtualize both acquisition and retirement, including unwinding. The
FFI fixture records all 17 call sites in a digest-checked copy and
checks ownership and the operation sequence across all six dispatch
arms. Pointer conventions belong to this fixture. Crash calibration
uses a scripted bound to reach its cap. The commit fixture also tests a
missing and duplicate sync in a copy of a real trace. Invalid transcripts
must reject before selecting a fault step.

The allocator fixture delegates to one owned, aligned 16-byte block.
It checks request counts, refusal, successful retry, the preserved
prefix after growing from 8 to 16 bytes and final retirement. It
simulates failure without exhausting the system allocator. For these
four sites and malformed configuration arguments, the review queue
can propose a paired assertion when no propagation binding exists.
Both builds must witness success for `reject/0` and failure for
`accept/1`, detect each corresponding control and have complete
natural outcomes. A single rejection cannot replace a propagation
contract. The configuration fixture reuses previously parsed arguments.

### Offline controller inputs

The CLI fixture supplies dry-run arguments, checks the tracked-file
request and records the exit code. The check and mutation list fixtures
also observe the printed plans, including the order of the two build
profiles and case names. Archive discovery under replay gives Git a
ceiling at the private test directory so a sample with no repository
cannot discover the developer's checkout. A sample can still initialize
its own repository and observe it from a subdirectory.

Both copies of the Windows identity helper use synthetic open, query
and length replies on Unix. The adapter removes the native handles,
pointer reads and copies before the first observation. A length of zero
or 69 must fail and 68 must fit. This checks branching in the helper.
Windows still owns verification of the native calls.

The [adapter](../tools/decision-inventory/tests/trace.rs) checks each
call site's spelling and multiplicity before replacing it in a disposable
copy. Padding keeps byte offsets fixed, including a trailing `?`. The
controller and its error handling run with these inputs in both the
baseline and the changed binary.

The Windows compatibility fixture records the controller's final stop
flag after the scoped worker joins. A successful server can exit before
the controller decides whether to stop it. Checking both the server
report and the final flag catches a late, unwanted stop in either order.

| Controller | Scripted input | What the test checks |
| --- | --- | --- |
| [Fault delivery](../tools/decision-inventory/tests/fixtures/workloads/faults.rs) | Host and worker command reports, private files for full volume and retry | Reject missing phases, changed bytes, repeated process identity and invalid cleanup or package evidence. Check all six expected modes for both consumers. |
| [Package](../tools/decision-inventory/tests/fixtures/local/xtask/src/package.rs) | Private tools, package contents and ABI invocation recorder | Bind the build configuration, revision, notices and consumer inputs to the relocated tree. |
| [Minimum Rust](../tools/decision-inventory/tests/fixtures/local/xtask/src/msrv.rs) | Local scripts for the toolchain and child tasks, private filesystem description | Require both build profiles and a final lock check. |
| [Replica observations](../tools/decision-inventory/tests/fixtures/local/xtask/src/replica_progress.rs) | Per-thread CLI replies and exit records | Distinguish the local revision from the follower receipt. Reject stale identities and incomplete cleanup. |
| [Unix supervisor](../tools/decision-inventory/tests/fixtures/workloads/supervise/unix.rs) | Per-thread process table, scripted clock, child, memory samples and signal log | Track ownership across PID reuse, expiry, partial output, failed observation and failed cleanup. |
| [Linux quota guest](../tools/decision-inventory/tests/fixtures/local/xtask/src/quota_guest.rs) and [host](../tools/decision-inventory/tests/fixtures/local/xtask/src/quota_host.rs) | Synthetic space, inode, credential and command reports in a private directory | Distinguish quota from device exhaustion, require cleanup of owned resources and reject incomplete trials. |
| [Windows consumers](../tools/decision-inventory/tests/fixtures/artifacts/windows_trace.rs) | Inert packages and scripted consumer, fault and volume replies | Require complete language traces, a disabled control, recovery and retry. A simulated receipt cannot attest to native execution. |
| [Windows mutations](../tools/decision-inventory/tests/fixtures/artifacts/mutations_windows.rs) | Tracked sources copied into scratch, scripted Git and compiler reports, inert test files | Check selection, profile binding, changed bytes, assertion identity and restoration. Write only a private simulation report. |
| [Windows compatibility](../tools/decision-inventory/tests/fixtures/artifacts/windows_compatibility.rs), [processes](../tools/decision-inventory/tests/fixtures/artifacts/windows_process.rs), [volumes](../tools/decision-inventory/tests/fixtures/artifacts/windows_volume.rs) and [quota](../tools/decision-inventory/tests/fixtures/artifacts/windows_quota.rs) | Scripted job, identity, volume and command results | Check ownership, distinguish quota from volume capacity, retry after raising the limit and preserve failed images. |
| [Artifact relocation](../tools/decision-inventory/tests/fixtures/artifacts/artifact_trace.rs) and [toolchain](../tools/decision-inventory/tests/fixtures/artifacts/toolchain.rs) | Private manifests, library bytes and compiler transcripts | Reject a mismatched seed or publishable manifest. Check build order and cleanup. |
| [APFS exhaustion](../tools/decision-inventory/tests/fixtures/workloads/apfs_exhaustion.rs) and [volume lifecycle](../tools/decision-inventory/tests/fixtures/workloads/macos_volume.rs) | Scripted geometry, device identities and remounts | Check exact block counts, retry after releasing space and reject drift before cleanup. |
| [Study](../tools/decision-inventory/tests/fixtures/workloads/study_soak.rs), [snapshot](../tools/decision-inventory/tests/fixtures/workloads/snapshot_month.rs) and [resource campaigns](../tools/decision-inventory/tests/fixtures/local/xtask/src/resource_campaign.rs) | Private files, scripted peer replies, clocks and command records | Check restart state, selected image bytes, complete sample rows and retirement. |

These fixtures check the controller's reaction to a report. Native
qualification must still establish the loader, storage, compiler and
transport behavior behind that report. An admission change to the
historical target list must first reproduce all existing decision records
without transferring evidence between binaries. Only then review the
new target's exact witnesses and repeat its pinned campaigns.

The private Rust consumer, recovery scale, serialization scale and
native soak targets passed that admission check. Recovery uses sizes
1, 2, 4, 8 and 16. Serialization checks eight retained epochs with
eight keys through backup, restore and compaction using default features.
The counter probe needs a separately patched engine.

The [soak fixture](../tools/decision-inventory/tests/fixtures/local/tools/soak/src/main.rs)
prepares eight full-width bookmarks using batched transactions. It runs
the ninth round with 256 slots and checks the refusal, retained values
and leftover paths. The [sustained workload fixture](../tools/decision-inventory/tests/fixtures/local/tools/resource-envelope/src/breadth_sustained.rs)
and [compound fixture](../tools/decision-inventory/tests/fixtures/local/tools/resource-envelope/src/compound.rs)
run selected worker closures synchronously with bounded batches or
small marker values. They record start requests and barrier visits.
This makes the sequence and row checks attributable to the named test.
Concurrency, scheduling and sustained throughput still need native runs.

The live month fixture actually transfers database snapshots over a local
Unix socket pair. Seven days of three 64-byte rows exercise a lost follower
receipt and retry. This test keeps the local commit and the follower's
durable receipt separate. It makes no claim about TLS or a month of uptime.
Coordinator code included by the fuzz target retains that target's identity.

### Reuse a fixture group

Start from one action, target, file and owner in
[`review-batches.tsv`](#triage-a-whole-replay-partition). Look up each
ID in `review-queue.tsv` for its missing natural outcomes and in
`gap-trials.tsv` for the failed operator or test. Share the setup and
check the result of each operation independently. A common setup does
not transfer credit, even between binaries compiled from shared code.

The [comparison fixture](../tools/decision-inventory/tests/trace/comparison.rs)
uses the same five commits, three-key writes, five-key space and two
reopens in both the engine and SQLite binaries. It checks scheduled
and immediate writes. The expected digest covers the current state at
epoch 5 and retained states at epochs 2, 4 and 5. Both binaries must
report `7356208835827641349` and the correct number of samples. These
tests supply local arguments and capture the output. They do not measure
performance or establish the provenance of a delivered package.

| Fixture group | Input and independent check |
| --- | --- |
| [Quota maintenance](../tools/decision-inventory/tests/fixtures/local/xtask/src/quota_host.rs) | Script block and inode exhaustion, recovery and retry. Check published revision, scratch ownership and cleanup after faults at separate journal barriers. |
| [Inventory](../tools/decision-inventory/tests/fixtures/local/tools/decision-inventory/src/discovery.rs) | Change a metadata input between snapshots, check that the controller detects drift and keep actual Cargo discovery for unscripted calls. |
| [Windows fallback](../tools/decision-inventory/tests/fixtures/local/xtask/src/support.rs) and [process table](../tools/decision-inventory/tests/fixtures/workloads/supervise/unix.rs) | A private child transcript distinguishes timeout from exit. On macOS, replay Linux stat rows for missing, dead, malformed and unrelated processes. Check the exact member count and resident pages. |
| [Incident observer](../tools/decision-inventory/tests/fixtures/local/tools/incident-recovery/src/main.rs) | Build databases for slots 0 and 1023 with separately encoded journal bytes. Check checkpoint and handoff identities, values and revisions. |
| [Replica progress](../tools/decision-inventory/tests/fixtures/local/tools/replica-progress-fixture/src/main.rs) | Reopen at revisions 3 and 4 and verify the retained value at revision 2 after replacing the current value. |
| [Renamed dependency](../tools/decision-inventory/tests/fixtures/local/crates/weekend-db-typed/tests/renamed/src/main.rs) | Exercise the consumer's own unique lookup. For propagation, distinguish two different typed errors by their field IDs after conversion. |

The controller fixtures also check archived coverage, tooling and child
reports, command plans, upgrades and soak results. Scripted success here
cannot qualify LLVM coverage, a compiler, a filesystem or a remote peer.
The private platform fixtures exercise UTF-8 path conversion, command
and permissions errors, MSRV tool selection and upgrade preparation.
The legacy allocation caller runs its original arm and reset sequence
with the current test allocator. This does not exercise an archived engine.
Five native status controls can reject a successful query. Real failures
still short-circuit before any output is read. A separate RSS control
checks bytes versus KiB. Private copies use runtime versions of two
constant functions. Platform command transcripts, including replica
key generation arguments, verify dispatch only. The compound writer
fixture checks the commit count after joining the worker. Its control
can suppress a recovery rejection without changing synchronization.

Loop and propagation discovery can try up to four eligible witnesses
for each open site. Each attempt starts with a fresh contract. The first
complete attempt supplies the whole row. If all attempts fail, the first
row remains in the report. The campaign log records incomplete attempts.
An invalid process result aborts the campaign. A reviewed site always
uses exactly its pinned test, even during discovery.

## Linux quota replay

The [replay selector](../tools/decision-inventory/tests/trace/scope.rs)
assigns four files in the `xtask::xtask` target to Linux. They are
`xtask/src/quota_guest.rs`, `quota_host.rs`, `quota_oracle.rs` and
`quota_writeback.rs` in the same directory. The default replay keeps
all other bindings, including `quota_append.rs` and `quota_enospc.rs`.
To verify all three ledgers, run both partitions. Each needs its own
observations in **both** profiles from the same checkout and host.
The full inventory and obligation audit still include every site.

On Linux, reconcile the ledger with `cargo r1-review` and run the two
source observations above. Then run the following in a subshell.

```sh
(
  set -eu
  export WDB_R1_REPLAY=linux-quota
  manifest=tools/decision-inventory/Cargo.toml
  trace() {
    cargo +1.100.0 test --offline --locked --manifest-path "$manifest" "$@" \
      -- --exact --ignored --nocapture
  }
  trace --test trace check::compare_profiles
  for flag in '' --release; do
    for suite in tier_a tier_a::loops tier_a::propagation; do
      trace $flag --test trace "${suite}::campaign"
      trace $flag --test trace "${suite}::replay_reviewed"
    done
  done
  for test in tier_a::compare_campaigns tier_a::loops::compare \
      tier_a::propagation::compare obligations::receipts::check_replays; do
    trace --test trace "$test"
  done
)
```

Linux writes these reports to `target/r1/tier-a-linux-quota/`. The
default replay uses `target/r1/tier-a/`. Join their `gap-trials.tsv`
rows by decision ID and profile when reviewing the entire queue. Reports
with another OS, architecture, partition or a mixed set of sites fail
verification. Unknown selectors and Linux selection on other hosts fail.

The fixtures use private files, scripted command transcripts and
in-memory inputs. They test how the controller interprets receipts,
orders retries and checks ownership. They do not mount a filesystem,
install quotas or qualify kernel writeback behavior.

The host transcript keeps the controller's effective UID check. For
the complete Linux partition use an isolated container running as its
default root user, with no host devices or elevated capabilities. An
unprivileged run exercises the rejection path and cannot reproduce
bindings beyond that gate. The guest's synthetic status and ownership
inputs are confined to the disposable test copy.

## Tier A assertion replay

The regular plan job [reparses Tier A source](../tools/decision-inventory/tests/plan/source.rs)
with a separate syntax visitor. It checks the source file hash, target-qualified
decision ID, kind, operand slices and hashes, Boolean tree, and alternative
labels. For every record it rejects a wrong target, wrong hash, changed
route, invalid operand end and surplus operand. It also binds the [reviewed controls](decisions/tooling-observed-tier-a.md)
to exact rows and checks the operator sequence. This shares the Rust parser
and starts from the inventoried sites. A missing site, an unexpanded macro
or a bad runtime oracle can still escape these structural checks.

For behavioral replay, run the [two source observations](#compare-executed-rows)
first. On the same Unix checkout, run the following from the repository root.
The short replay verifies the pinned tests in the ledger.

```sh
manifest=tools/decision-inventory/Cargo.toml
for flag in '' --release; do
  cargo +1.100.0 test --offline --locked --manifest-path "$manifest" $flag \
    --test trace tier_a::replay_reviewed -- --exact --ignored --nocapture
done
```

To explore the remaining eligible sites, rerun the loop with
`tier_a::campaign` in place of `tier_a::replay_reviewed`. Then compare those
full runs. The comparison requires both full reports.

```sh
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::compare_campaigns -- --exact --ignored --nocapture
```

The [runner](../tools/decision-inventory/tests/trace/tier_a.rs) builds
a separate unmodified supervisor and one test binary per participating
target in a disposable copy. It checks the binary hashes again before
execution. Each exact baseline and each single-use change gets a fresh
process and temporary directory with a 20 second deadline and a 1 MiB
output limit. The process
report must agree with both captured lengths and verify cleanup. A timeout,
missing test or inconsistent report stops the run. A change must emit the
matching activation once before a named assertion failure. The baseline
must pass. Unreached changes, surviving changes, unwraps and other failures
earn no credit. For a reviewed row, losing any outcome or detection fails
the replay even if another test would catch it.

The exploratory run keeps the first reporting thread per observed outcome
and tries up to eight more eligible leads, preferring small local fixtures.
It skips incomplete natural rows. A pattern control gates a successful
binding without constructing a value. An `if let` with a single binding
and its nested pattern have separate site IDs. Each must activate and
fail in its own process.

For a flat `if` chain joined by `&&` with one or more `let` patterns,
the observation counts successful operands before entering either
branch. This identifies the first failed operand and the skipped suffix.
The original expression runs once. An early return before either branch
produces no chain verdict. Each nested conjunction has its own prefix,
and a masked pattern produces no observation. A pattern operand can
only be gated on success. Boolean operands still require inversion.
The independent plan checks the operator at each position.

For a single binding followed by a parenthesized Boolean expression,
the probe records the binding and each evaluated leaf separately.
For example, in `if let Some(i) = next()? && (valid(i)? || fallback(i))`
the right side is skipped for a missing binding. A successful `valid`
skips `fallback`. The probe emits the final row only at branch entry.

For a [match](../tools/decision-inventory/tests/trace/redirect.rs),
`redirect/i` runs the next independent arm's original expression once
when arm `i` is selected. The last arm wraps to the first. With at least
three arms, discovery can also try `previous/i`, which searches backwards.
Both searches skip bodies that may use any pattern binding. At least
two independent destinations are required so every arm can change.
Discovery tries both directions where available. A redirect may trigger
an overflow panic in debug and reach a fixture assertion in release.
Selection first intersects the exact operator, arm and detecting test
across profiles. Both profiles must fail an assertion in the same named
test. They can fail at different assertion lines. The ledger records
the exact direction for each arm. A replay uses only that direction.
The scrutinee still runs once. Each test must have witnessed its own
arm in both profiles. Any arm without a detected control keeps the
entire decision open. Guards stay with
their original patterns. A binding used only in the guard can participate
when no arm body names it. This conservative text check includes implicit
format captures and names shadowed by other arms. Attributed arms, guards
with `let`, and unsupported patterns stay out. An alias such as
`mode @ 0..=1` contributes both its own name and the names inside
its pattern to the exclusion set.

For dependent bodies or equivalent destinations, a separate
[arm substitution table](../tools/decision-inventory/tests/trace/arm_value.rs)
lists reviewed alternatives by source file, owner and scrutinee.
For example, the SQLite arrival clock can return elapsed time before
waiting, or report zero after the deadline. Each `arm-value/i` control
replaces only the selected body with a typed wrong result, early
return or omitted unit effect. The original patterns and guards still
run in order. The selected payload stays in its original scope. This
does not construct a payload for another variant or duplicate a read.

The table fixes one expression per arm. A row needs the operator for
every arm, an exact natural witness for that arm in each build and an
assertion failure in the same named test for the same change in both
builds. A redirect
cannot stand in for a substitution. Unsupported arms and attributed
patterns still need separate review. Check changes to the table with
the corresponding source and fixtures, especially any cleanup effects.
The simulated removal failure in `finish_output` can stop before the
second subdirectory. The enclosing scratch owner removes the test tree.

For `while`, the condition needs both a body entry and a false evaluation.
The `while let Some` loops over CLI arguments, the ancestry stack and
JSON sequence and map inputs record each pull once. A `break` or a
decoder error cannot supply the missing `None`. Only successful
bindings can be gated.

For an ordinary Boolean the first trial inverts its first evaluation.
If no test detects that change, discovery can try other evaluations
in fresh processes for tests that reached the operand.
`transition` remembers the first value at the selected operand and inverts
only its first opposite value. A constant trace cannot activate it.
The `second` control instead counts evaluations of that exact operand
and flips only the second. For patterns, `second-gate` counts successful
bindings only. A second evaluation can expose a missing check even if
the first change broke fixture setup. The report retains all attempts.
A reviewed row pins just the detecting operator, operand and test.

Discovery can also try `third` through `eighth` and their
`-gate` forms. For Boolean operands alone the search extends through
`twelfth`, covering late soak rounds and the final benchmark image.
Each counts only its selected site and operand. A
`let … else` gate runs the original diverging fallback immediately after
a successful binding. A mismatch still takes the original path. The
initializer runs once. The fallback cannot refer to a name bound by
the pattern. The check includes implicit format captures and ignores
ordinary words in messages with no formatting braces.

A custom message on `assert!` replaces the standard panic text. In
disposable builds the [diagnostic pass](../tools/decision-inventory/tests/trace/diagnostics.rs)
prefixes a literal message inside selected tests with `assertion failed: `.
The pass leaves the condition, arguments and formatting intact and skips
closures, nested functions and files with potentially conflicting macro
imports or declarations. This relies on the reviewed modules using the
standard macro, including through `super::*` imports. The baseline and
mutation run with the same diagnostics. Generic panics and unwraps
remain ineligible.

A test that changes a child process
without reporting its activation in the parent needs its own fixture.
The two profiles can select different leads. Review requires
the same detecting test per slot, every input of a predicate, both directions
of a fallible unit check and the independent observation rule in each
profile. Review the actual expected effects before adding an E row. The
runner never edits a ledger. Unobserved paths, unsupported error types,
ambiguous return types, unmodeled SQLite borrows, unsupported bindings,
live operations and process lifecycle code need separate fixtures.

Reports live in `target/r1/tier-a/{debug,release}`. The short replay writes
`reviewed.json`. The full replay writes `results.json`. The comparison checks
the source, observation and runner fingerprints and writes suggestions to
`target/r1/tier-a/candidates.json`. The receipt verifier reads the runner
inputs from disk independently. The Unix test
`receipt_inputs_match_the_compiled_campaign_runner` compares that digest
with the compiled runner before the long campaigns.

A failed run may leave a disposable
`checkout-assertions` there for diagnosis. Inspect and remove only the
failed copy before retrying. Keep raw results local. Each family has
separate checkout, build, supervisor and report paths. Different families
can run in parallel after both observations finish. Within a single runner,
up to four workers on macOS and six on Linux share the regular cases.
The first worker drains the disk queue before helping with regular cases.
Cases with any disk-heavy lead stay together on that worker. All distinct
baselines finish before mutation begins. Workers serialize the snapshot replay,
repeated hash checks on copied resource proofs, resource space tests,
interrupted compaction retries and native maintenance workloads.
Four particularly expensive tests run alone within a runner. These check
maintenance build inputs, owner quota copies, controller copyback and
large-edit refusal. The wait happens before launch. Each
child keeps the same deadline and cleanup checks. This coordination does
not extend across processes. Run one invocation per family and profile
at a time. On a busy machine run debug and release
sequentially so the snapshot and resource fixtures do not contend for
the same disk. Keep the deadline unchanged on retries.

### Preview open decisions in a fixture group

The [current ledger](qualification.md) has no open Tier A decisions.
Use [incremental verification](#incremental-development-checks) or
`preview_pinned` for an existing binding. Open-only examples below
require an inventory with an eligible G record in the selected scope.
They fail on an empty selection, even after a helper edit.

When a new decision enters the queue, run a fresh search for open
decisions in one target before or after a commit.

```sh
WDB_PREVIEW_TARGET=xtask::xtask \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::changed::preview_gaps -- --exact --ignored --nocapture
```

This observes the whole target once and runs eligible open assertion,
iteration and propagation trials. It skips every reviewed binding.
Success means the search finished and found trials. Inspect the printed
rows for inactive controls, survivors and failures. No preview grants
review credit. Use the full campaigns for verification.

For changes to tracked test fragments, start with a current inventory
and review, then select one target. Stage new fixture files first.

```sh
WDB_PREVIEW_TARGET=xtask::xtask \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::changed::preview_changed -- --exact --ignored --nocapture
```

The [selector](../tools/decision-inventory/tests/trace/changed.rs)
compares the current fixtures with `HEAD`, including staged changes.
It resolves test names against the instrumented target's libtest list.
For edits limited to unpinned tests, it observes those inputs first.
If they yield no eligible trial, it observes the target to find
complementary inputs. An edit limited to unpinned tests can still leave
no eligible trials. A failed control stops the preview.
For edits to pinned tests it observes the whole target once and
checks all their bindings, including those for other source files.
New files, helper edits, removed tests and ambiguous names widen the
preview to the entire target. A missing tracked fixture is an error.

### Incremental development checks

To keep checking every open control while editing an existing fixture,
start with a whole-target run. Edit the fixture, then repeat the same
command. Use a current `cargo r1-review` inventory and stage new files.

```sh
WDB_PREVIEW_TARGET=weekend-db::native_quota WDB_PREVIEW_TIMINGS=1 \
  cargo test --locked --offline --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::changed::preview_incremental -- --exact --ignored --nocapture
```

The [incremental selector](../tools/decision-inventory/tests/trace/incremental.rs)
always observes the entire target afresh. Every eligible open trial
remains in scope, including complementary witnesses from other tests.
Only the replay of previously reviewed controls can narrow. For a change
confined to a private test body with stable line layout and a unique
libtest name, it reruns all controls bound to that test in all three
ledgers. The unit of selection is one target in one partition and
profile. Use `--release` before `--test` for a separate optimized preview.

A successful whole-target preview stores input digests under
`target/r1/<partition>-preview/<profile>/incremental/`. Partial previews
never advance that baseline. No observation, binary or passing verdict
is restored from it. A missing or damaged baseline, no isolated edits,
new or removed tests, unknown macro expansions, helper edits, ambiguous
names or an empty selection trigger the whole target. The digest includes
tracked source and modes, fixture scaffolding, manifests, instrumentation,
operators, supervisor, expected ledger and inventory inputs, Cargo and
rustc versions, build environment and Cargo configuration. A changed
dependency broadens the preview. References to an edited test in other
tracked Rust fragments, local Cargo patches, configured replacement
directories and compiler overrides also trigger a whole-target run.
Cargo graphs with native linkage also broaden, except for the pinned
ring build from locked sources. In particular, the SQLite comparator
always gets a whole-target preview because its system library can change
without a checkout edit.
The timing switch alone leaves the selection unchanged.
Missing required files, stale ledger
bindings, mid-run input drift or a failing trial stop it. The selector
does not track every external input to arbitrary test code. Run the
whole campaign for qualification.

### Reading trial costs

Set `WDB_PREVIEW_TIMINGS=1` on a preview to print the path for each
contract. Each directory contains `trials.jsonl` and a `summary.json`
with totals and exact fixture names ranked by cumulative trial time.
The target, contract, profile and partition identify each group. A
null choice denotes an unmodified baseline. Compare sample counts
before comparing sums. Missing phases are null.

- `queue_ns` includes waiting for a worker on the first trial of a
  case and any wait for the disk-intensive fixture lock.
- `wall_ns` starts after that wait. It includes `supervisor_ns`, the
  outer process round trip, and `retirement_ns`, removal of trial files.
- `reported_ns` is the supervisor's own elapsed interval. Its difference
  from the outer interval estimates startup **and** protocol overhead.
  On Unix a disposable instrumented supervisor also measures `child_ns`
  from spawn through observation, including polling, and `cleanup_ns`
  through retirement and output collection.

Intervals overlap. Sums across parallel lanes are cumulative costs.
Use the harness elapsed time for end-to-end comparisons including
observation, compilation and checkout setup. Telemetry never determines
a verdict or enters a campaign fingerprint. Full discovery and independent
replay ignore the preview selector and timing option.

All three automatic previews share a fresh observation and a supervisor build across
three sequential passes. Each pass recreates a clean checkout at the
same path because the supervisor resolves its build-time workspace.
Run only one fresh preview per checkout and build profile at a time.
All targets and partitions share the same observation directory for
that profile, including the standard and Linux quota partitions.
Each trial still has its own child process. The preview prints the
selection, pin counts and open trials. It cannot qualify an entry or
certify changes to the runner or production code. Repeat for each
affected target and partition. For quota controllers select
`WDB_R1_REPLAY=linux-quota` on Linux.

While changing a fixture, use `preview_fixture` to observe just one
libtest target and try the selected controls against those fresh results.
Start with a current inventory and review. For example, replay the study
peer's command routing after changing its local fixture.

```sh
WDB_PREVIEW_KIND=assertions WDB_PREVIEW_TARGET=weekend-db-fuzz::weekend_db_fuzz \
WDB_PREVIEW_FILE=apps/study-peer/src/native/protocol.rs \
WDB_PREVIEW_TEST=peer::tests_local::both_actors_and_every_command_have_distinct_outcomes \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::preview_fixture -- --exact --ignored --nocapture
```

Omit `WDB_PREVIEW_TEST` to explore open sites. This mode requires an
exact target. It skips standalone example runs and keeps the observations
in memory. Its propagation search uses the local profile's fresh leads.
Full campaigns rank leads from the same debug observation in both profiles
and still require separate full observations, comparisons and pinned replays.

The next two examples require eligible open sites. For a closed queue
use the `preview_pinned` example that follows them.
To try a small set of inputs for open sites, pass comma-separated exact
test names in `WDB_PREVIEW_INPUTS`. Each runs in its own process. For
example, check the nested JSON reader without running every xtask test.

```sh
WDB_PREVIEW_KIND=propagation WDB_PREVIEW_TARGET=xtask::xtask \
WDB_PREVIEW_FILE=xtask/src/delivery.rs \
WDB_PREVIEW_INPUTS=delivery::tests_artifacts::nested_json_keeps_every_member_and_rejects_duplicate_escaped_keys \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::preview_fixture -- --exact --ignored --nocapture
```

Include every input needed for the decision. Incomplete outcomes can
leave no eligible trials. Empty names, duplicates, missing tests and
combining the input list with a pinned test all fail. A pinned fixture
preview needs observations from its whole target.

After observing the current fixtures in both profiles, select a contract
and optionally narrow it by exact target, file and owner. For example,
run only the unpinned assertion trials for the readiness controller
on macOS.

```sh
WDB_PREVIEW_KIND=assertions WDB_PREVIEW_TARGET=xtask::xtask \
WDB_PREVIEW_FILE=xtask/src/assurance.rs WDB_PREVIEW_OWNER=ready_process \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::preview_open -- --exact --ignored --nocapture
```

Use `assertions`, `loops` or `propagation`. Omit all three filters to
exercise all eligible open controls of that kind. Add `--release` before
`--test` for release. Keep the Linux quota selector for those four files.
The runner prints individual trial outcomes, including survivors. An empty
selection fails. A passing preview means the selected trials ran. It
cannot establish a binding. Reobserve after changing fixtures.

To check a fixture edit against its existing controls, select the exact
libtest name from the ledger. The same target, file and owner filters
apply. The pinned preview checks the selected operator and witness,
including the return diagnostic or loop invocation when applicable.

```sh
WDB_PREVIEW_KIND=assertions WDB_PREVIEW_TARGET=xtask::xtask \
WDB_PREVIEW_FILE=xtask/src/supervise.rs WDB_PREVIEW_OWNER=descendants \
WDB_PREVIEW_TEST=supervise::unix::controls::discovery_walks_known_ancestors_and_never_reuses_a_reaped_root_pid \
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::preview_pinned -- --exact --ignored --nocapture
```

Preview uses its own `-preview` directory under `target/r1`. It runs
the exact baselines and supervised children, writes no campaign JSON
and cannot replace a discovery or replay result. The full commands
ignore all preview variables. A lost pinned assertion stops the campaign
after listing all lost assertion controls in the same target. Discovery
cannot substitute another operator for a failed pin.

### Triage a whole replay partition

After all three discovery comparisons, before changing any ledger, run
this command on each host with the same selector used for discovery.

```sh
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace obligations::receipts::queue::review_queue -- --exact --ignored --nocapture
```

The [queue builder](../tools/decision-inventory/tests/trace/queue.rs)
writes `review-queue.tsv` beside the candidate files. Each open decision
has one row with its owner, both trial states, missing natural outcomes
in each build and any proposed binding. Loops require the bounded
second-item contract. For `?` the queue prefers the owner-return
contract. If that proposal is absent, it can accept a paired assertion
with both `reject/0` and `accept/1` controls and complete natural
outcomes in both profiles. A single assertion cannot substitute for the
pair. Each site receives at most one proposal.

| Action | Next step |
| --- | --- |
| `reach-site` | Find a fixture that enters this code in each build. |
| `add-input` | Use `fixture-plan.tsv` to supply the missing outcome or loop length. |
| `add-control` | Check why the runner could not instrument an observed site. |
| `inspect-trial` | Review the failed control or the disagreement between builds. |
| `check-witness` | Recheck the proposed test, operand slots and its trial in each build. |
| `review-target` | Check whether the manifest admits this target before reviewing its bindings. |
| `review-binding` | Inspect the actual assertion and return boundary before adding a row. |

The queue checks the source, probe, runner, host and observation digests
and matches each proposal to its exact test in both sets of trials.
For arm redirects it requires the corresponding arm, for propagation a
successful operand and for ordinary loops exhaustion after multiple items.
The two `break-0` sites instead require the designated pressure fixture
to reach later items without exhaustion. The queue cannot edit ledgers.
Reconciliation and exact replay still apply.

The same command writes three more files for each partition.

- `review-drafts.tsv` contains one proposed ledger row per
  `review-binding` decision, its ledger name, source digest and missing
  natural outcomes in each profile. Inspect the witness and its
  assertion or return boundary before recording the row.
- `review-batches.tsv` groups every other open ID by action, target,
  file and owner. Larger groups come first, with lexical ties. Use
  the IDs to look up the individual trials before sharing a fixture.
  Two targets compiling the same file stay separate.
- `review-operands.tsv` expands assertion decisions marked `inspect-trial`
  by zero-based arm or operand. Each profile lists the last test and
  verdict for each attempted operator. Check `no-trial` and `no-assertion`
  first. For `different-witnesses` both builds detected a change, but
  no operator and test agree across builds. A `shared-assertion` can still
  lack a valid natural witness or an eligible operator. This diagnostic
  does not select bindings or change the queue.

### Verify reviewed replays against exploration

After all three comparisons, reconcile the ledgers and run the three
short replays in debug and release. With those reports still in place,
check them together from the repository root.

```sh
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace obligations::receipts::check_replays -- --exact --ignored --nocapture
```

After checking all six replay reports, this command writes
`target/r1/tier-a/gap-trials.tsv`. Join it to `fixture-plan.tsv` by
decision ID and profile. The historical target flag identifies which
targets the current manifest admits for ledger reconciliation. For open
loops and propagation sites the report distinguishes missing input from
an unattempted control and gives the first failed trial number, counting
from one. The last column lists the binding, test and trial count. For
other decisions it lists each operator, operand slot, last test and
verdict. An inspection flag calls for review even when a trial passed.
The report cannot change the manifest or assign a disposition.

The [receipt check](../tools/decision-inventory/tests/trace/receipts.rs)
recomputes the observation digest and runner fingerprint. Each pin must
have one short result and the same detection in the full campaign.
Exploration can try other witnesses before finding a detecting assertion.
The short run must use only the pinned one. Propagation and loop trials
must agree in order, activation and result. Run the source and ledger
checks first so the review matches the current checkout.

## Bounded loop replay

The [loop ledger](decisions/tooling-loops.md) normally requires a natural
multiple-item exhaustion, bounded prefix trials and a full run where the original test
detects the omitted second item. The five prefix trials check the original
body's entry counts and positions. They normally stop at loop completion. The final
omission trial runs without this stop. A probe assertion alone cannot
qualify a loop. Review empty and singleton reachability, malformed inputs
and other effects independently.

Two resource tests have a different success condition. Both must break
on a real refusal before exhausting the range. `break-0` is restricted
to their exact sites and fixtures. The natural run must witness first
and later items, then break after more than two entries with equal pull
and entry counts. The five prefix trials still apply. A separate full
omission must fail a workload assertion. The fixtures record actual
draft ordinals and key attempts. A break cannot replace exhaustion for
any other loop.

For nine [synchronization loops](../tools/decision-inventory/tests/trace/sync_inputs.rs),
cleanup guards discharge outstanding sends and joins on omission and
prefix unwind. The observer distinguishes explicit completion from
cleanup. Only three post-barrier soak sites may select a named worker.
One worker claims the trial and the caller observes its outcome after
joining. The stop control can request an early stop and cannot suppress
a real stop.

Some loops validate an ordered sequence. Omitting item one can make the
body reject item two before the iterator gets another request.
`ordered-N-HASH` requires a second independent run without the prefix
bound. Both runs must deliver item two to the first body entry and
then fail the named fixture assertion at the same source location
with the same assertion header. The hash binds both fields. A break,
another pull, a probe assertion or an unwrap cannot establish this
pair. Neither rejection counts as exhaustion. The natural run,
zero-, one- and two-item prefixes, bounded second omission and final
unbounded second omission must all still pass their own checks.
If a second omission survives, `ordered-N-HASH-calls-A-B` records the
later invocations using the same rules below. The first omission pair
is still mandatory. All intermediate omissions must activate and survive.

The unsaturated native fault sink deliberately panics at its write
ceiling. Only that exact test and loop can use `caught-0-HASH`.
An extra unmodified baseline and the natural run must both emit only
the expected ceiling panic, apart from the natural activation markers.
Omitting item two must produce the same panic and then the original
count assertion on the same thread (255 instead of 256). The verifier
compares the complete diagnostics, including source locations, allowing
the numeric thread ID to differ between processes. It rejects extra
output. The hash pins the two expected diagnostics. This exception
does not apply to any other panic or omission.

Some validation loops return early only for invalid input. For these,
put a valid multiple-item input immediately before the invalid input
in the same fixture. The `prefix-N` controls still require the full
protocol at invocation N. If the unbounded omission at N activates
and the fixture passes cleanly, `next-N` can try the same omission
at N+1 in a fresh process. This eighth trial must fail the original
fixture assertion. The later call supplies no exhaustion evidence.
If short calls intervene or an omission survives, discovery can try
up to six later calls that actually pull two items. Each trial changes
one call in a fresh process. A `calls-0-3-5` binding means that omissions
at calls zero and three activated and survived separately, and an
omission at call five triggered the named assertion. Every survivor
must be clean. Both profiles must reproduce the same sequence.

```sh
manifest=tools/decision-inventory/Cargo.toml
for flag in '' --release; do
  cargo +1.100.0 test --offline --locked --manifest-path "$manifest" $flag \
    --test trace tier_a::loops::replay_reviewed -- --ignored --exact --nocapture
done
```

For exploration substitute `tier_a::loops::campaign` and then run
`tier_a::loops::compare` once. It requires matching invocation ordinals,
test names and results across profiles. Review the proposed bindings in
`target/r1/tier-a/loop-candidates.json`. Failed copies use `checkout-loops`.

## Propagation at a function boundary

The ABI lookup fixture admits one exact unsafe method body for
propagation replay. It preserves the original lookup and can inject
an error only after success. Genuine errors pass through unchanged.
No control constructs a library symbol or calls a fabricated pointer.

Use the [propagation ledger](decisions/tooling-propagation.md) for a
specific question. When a successful operand of `?` is replaced by an
error, does this invocation return that diagnostic without continuing?

Start with `cargo +1.100.0 r1-review` and both [source observations](#compare-executed-rows).
Run the following in the same Unix checkout. Failed propagation copies
use `checkout-flow`.

```sh
set -e
manifest=tools/decision-inventory/Cargo.toml
phase=replay_reviewed
for profile in debug release; do
  flag=
  if [ "$profile" = release ]; then flag=--release; fi
  cargo +1.100.0 test --offline --locked --manifest-path "$manifest" $flag \
    --test trace "tier_a::propagation::$phase" -- --ignored --exact --nocapture
done
```

Set `phase=campaign` to explore new sites alongside all pinned checks.
After that run, compare both reports and group the remaining work.

```sh
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test trace tier_a::propagation::compare -- --ignored --exact --nocapture
tail -n +2 target/r1/tier-a/open.tsv | cut -f2,5 | sort | uniq -c
```

The [runner](../tools/decision-inventory/tests/trace/propagation.rs)
uses standalone unit fixtures in xtask, the inventory, the SQLite
comparator and private copies of the derive modules in the fuzz test
target. For an unpinned site it tries the same ordered list of eligible
debug witnesses across both profiles, since scheduling can change which
test reports first. Both profiles must agree on the winning test. Each
build must actually reach the site. Each named fixture first has to
pass with injection disabled. A new process then runs each trial under
the same deadline, output and cleanup checks as the assertion replay.
The debug xtask copy optimizes the SHA-256 dependency for large fixtures.

1. Keep the first successful operand. Require the continuation, the
   pinned function outcome and a passing test.
2. Replace that operand with a typed error. Require an early return and
   the exact sentinel diagnostic.
3. Swallow the injected error by using the original success value.
   Require the continuation, the pinned outcome and rejection by the
   return assertion.
4. Substitute a second error. Require an early return with the second
   diagnostic and rejection by the same assertion. The ledger distinguishes
   a substitution at the operand from one after conversion.

For `propagate` the pinned outcome is success. A fixture may also
deliberately reject a later step. In that case `later-<sha256>` binds
the original diagnostic in both profiles, including when the injected
error is swallowed. An empty, substituted or changing diagnostic cannot
satisfy that contract. A different error later in the function can no
longer stand in for the injected one.

The [workspace fixtures](../tools/decision-inventory/tests/plan/catalog.rs)
exercise the production discovery code against temporary Cargo projects.
They run as ordinary plan tests. In a disposable copy the same tests are
appended after the last inventoried byte of the inventory binary's entry
point. The [CLI fixture](../tools/decision-inventory/tests/fixtures/local/tools/decision-inventory/src/main.rs)
also supplies arguments through a thread-local iterator. The runner replaces
one `env::args()` call with an equal-length `cli::args()` call in that copy.
Argument parsing, scope discovery and reporting still use the original
functions and all source offsets stay fixed.

In the disposable copy, the original `?` still performs the conversion.
The [probe](../tools/decision-inventory/tests/trace/flow_probe.rs) wraps
the ordinary `Result` function body in a closure and observes its return.
During a fault trial a private unwind payload transfers that result to
the fixture adapter. Unrelated panics propagate. Only the exact activation,
return event and expected assertion for that trial count. The adapter
stops the fault trial at the function boundary. It cannot establish caller
behavior, cleanup, rollback, concrete error identity or compiler MC/DC.

Real failures remain untouched. The probe can construct I/O, string,
static string slice, boxed error, JSON I/O, SQLite conversion, TOML,
regex, syn and selected anyhow errors. For integer parsing, UTF-8
decoding and interior NUL errors, it obtains two real failures from the
standard library. Their full messages must be distinct and nonempty.
Only an exact match after conversion identifies either error. A later
failure with the same message as either injected error disqualifies the
trial.

Some errors, including a failed path prefix check and a narrowing integer
conversion, have only one diagnostic. The [return control](../tools/decision-inventory/tests/trace/flow_probe.rs)
uses the same typed operand failure for trials two and four. In trial
four it requires a real early return with the full original diagnostic,
then replaces the actual error in the owner's `Result` before the observer
reads it. A missing error, unsupported owner type, continuation or
unexpected diagnostic leaves the trial incomplete. `exit-propagate` and
`exit-later-<sha256>` pin this control separately. These rows establish
that the return assertion detects substitution after conversion. They
cannot distinguish two source errors with identical display text.

For a TOML parse error the sentinel includes its full rendered text,
including the trailing newline. The typed example can inject an engine
error before conversion and check its exact schema error wrapper at
the return boundary.

For the typed example, CRDT examples and replica progress controller,
the runner uses pairs of distinct existing error variants. The disposable
controller renders its private `Rejection` enum with its debug variant
name. The return probe recognizes the controller's `Observed<T>` result
alias. A change of type or an unexpected wrapper can prevent identification
and leaves the check open.

Synchronous block closures with an explicit
`Result` return type, syn's `parse_nested_meta` callbacks and immediately
invoked zero-argument closures ending in `Ok(...)` get their own return
probe. An error inside one of these callbacks qualifies
only at its own boundary. The outer call needs a separate trial.
The calendar driver's synchronous `write`, `update` and expression-bodied
`read` callbacks and
the SQLite comparator's `query_row` callbacks record their own returns
and let the enclosing operation finish before reporting the result.
For a synchronous `map` directly followed by
`collect::<Result<_>>()`, an error inside the mapping closure is checked
at the element return. The same rule applies when a plain `collect()`
is the direct tail expression of a known Result frame. A local variable
or a nested, untyped closure does not inherit this inference.
The outer collection needs its own trial.

The JSON visitor fixtures create two distinct errors through
`serde::de::Error::custom`. The visitor can borrow input, so its error
does not need a static lifetime. Each trial observes the return of
`visit_seq`, `visit_map` or `visit_f64`. The enclosing deserializer
cannot stand in for any of them. On Linux the missing-tool fixture
uses two distinct diagnostics of the quota controller's own error type.

In the example, delivery matrix and coverage fixtures the probe also recognizes block
callbacks ending in `Ok(...)` without an explicit result annotation.
This inference stays disabled for process and maintenance controllers.

The transcript fixtures use a separate rule for synchronous callbacks
to snapshot `serve`, incident `service`, maintenance `ready_process` and
quota `held_fixture`. A callback records its own result before returning
it unchanged to the controller. The enclosing call must return before
the probe transfers that verdict to the fixture. This gives the
controller time to retire its helper. A later controller error cannot
substitute for the callback error. The private macOS and Windows volume
adapters also check immediately invoked closures ending in `test(...)`.
The same deferred check covers candidate receipt callbacks, the typed
model's read callback, offline Windows result handling, APFS detach
retries and the quota cleanup transcript. APFS phase reads have their
own synchronous return boundary.

The StudyProgress native upgrade, client readiness and live-month
shipment fixtures defer their callback verdict until controller return.
In the private Rust consumer and CRDT example the two adjacent
`?` operators after `join` have separate trials. One handles a failed
join and the other handles the returned worker result. No probe enters
the spawned closure. In the SQLite comparator, the `items` fixture
keeps the prepared statement, borrowed rows and collection in the same
expression. Each operation needs its own trial.

These results describe local transcripts and private test processes.
They cannot certify hardware, administrative commands or a deployment.
The probe skips absence, unsupported conversions, other closures,
async bodies and pre-exec hooks. Use dedicated fixtures for
native operations and process lifetimes.

The short replay writes `propagation-reviewed.json` and exploration writes
`propagation.json` under `target/r1/tier-a/{debug,release}`. Comparison
checks the source, probe, observation and runner fingerprints, matching
tests and all four outcomes. It writes `propagation-candidates.json`
and `open.tsv` under `target/r1/tier-a`. The TSV includes each open
decision's original observation in each profile. Review the function
contract before pinning a candidate. Injected trials never fill missing
natural observations. Keep generated reports local.

## Operational checks and examples

The [Tier B ledger](decisions/tooling-operations.md) maps individual sites
to setup, failure and cleanup checks. The [Tier C ledger](decisions/tooling-observed-examples.md)
uses the same example names and expected output as the uninstrumented
smoke run. The preview diagnostic has its own exact stderr test.

On Linux or macOS, start from a Git checkout with the locked dependencies
cached for the root, decision inventory, fuzz, serialization-scale and
resource-envelope workspaces. Stage any new fixture files before replay.

```sh
export RUSTUP_TOOLCHAIN=1.100.0
for profile in debug release; do
  flag=
  if [ "$profile" = release ]; then flag=--release; fi
  cargo test --locked --offline -p xtask --bin xtask $flag -- \
    operations_ diagnostic_distinguishes_compile_error_survivor_and_missing_logs
  cargo test --locked --offline --manifest-path tools/decision-inventory/Cargo.toml \
    $flag --test trace operations::smoke -- --exact --ignored --nocapture
done
```

The [runner](../tools/decision-inventory/tests/trace/operations.rs) copies
tracked files to a private directory under `target`. Seed generators
embed the manifest path at build time. Running a binary built in the
source checkout would overwrite the files under comparison. Each
generator starts with an obstructed output, retries in an empty directory
and must reproduce its own file count and all bytes. Additional corpus
inputs stay outside these counts. If bytes intentionally change, review
the reason and preserve distinct historical inputs.

The example table covers eight binaries and nine invocations. The same
run verifies six cache publications after reopening, exercises budget
pressure and checks the worker start clock. At the end it injects a
single interrupted write per call into selected helpers in the copy.
Both the injection marker and a passing named test are required. The
runner drops its directory on success or unwind.

The existing Ubuntu native job runs the debug checks. The two-profile
replay above is for local review. Native maintenance, journal recovery,
quota, writeback, follower and monthly runs have their own prerequisites
and evidence in the ledger. The operation checks do not replace those
campaigns. An operational disposition does not grant a missing source
pair or remove any requirement from the observation replay.

## Process verdict controls

For ordinary success, start with exit zero, verified cleanup, no error
and no stop, timeout or cancellation. Toggle each condition separately.
For an intentional stop, start with the stop flag and the expected kill
status. A timeout or cancellation still vetoes it. The operation that
requested the stop must explicitly accept this outcome.

The campaign fixture checks three positive rows. They are ordinary
success, a positive exit with a matching nonempty stderr marker, and
that same failure with its exact supervisor diagnostic. A mismatched
diagnostic, missing status, signal, disabled cleanup proof, cleanup
error, stop, cancellation or timeout invalidates the result. An empty or
absent marker cannot establish an expected failure. The nested condition
`no failure || (expected && exact diagnostic)` uses the no-failure,
wrong-diagnostic, unexpected-diagnostic and exact-diagnostic paths.
The manifest stores the input vectors for every conjunction prefix and
the two branches of the expected-outcome match.

Run the 19 new mutations and the revised baseline mutation from a clean
checkout. The previous baseline mutation used `Report::success()`, which
now rejects the same interrupted outcomes. Its replacement removes all
checks except the exit code. Use the same selection with `--release` and
a separate output directory.

```sh
cargo +1.100.0 xtask mutations --toolchain 1.100.0 \
  --case r1-batch- --case r1-tier-baseline-report --output target/batch-debug
```
