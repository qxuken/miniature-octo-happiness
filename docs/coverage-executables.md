# Separate executable coverage qualification

`cargo xtask coverage-executables` measures each test executable against profiles from
its own process. It does not compute workspace coverage. The existing pooled
coverage driver still rejects LLVM mapping warnings; this companion does not
relax that gate.

```sh
cargo test --offline --locked -p xtask --bin xtask coverage
cargo test --offline --locked --release -p xtask --bin xtask coverage
cargo xtask coverage-executables \
  --mode condition --toolchain nightly-2026-10-09 \
  --output target/coverage-executables-new \
  --select weekend-db::values --select weekend-replicate::cli
```

Omit `--select` to attempt every eligible test artifact. Output must be new.
The driver is currently POSIX-only. It uses locked, offline Cargo builds, the
existing three-case instrumentation calibration, and the existing source-path,
nonzero-denominator and LLVM-warning checks. Condition instrumentation is not
MC/DC; no MC/DC qualification is inferred from branch totals.

## Attribution and rejection rules

Cargo's `compiler-artifact` messages must identify an executable with
`profile.test = true` and a library, binary-test or integration-test target kind.
Custom `harness = false` targets and benchmarks are excluded. Non-test production
binaries are recorded but never executed as libtest. Each test uses its package's
manifest directory, with dynamic Rust standard-library/dependency search paths
supplied as Cargo normally does.

Each execution has a new profile directory, a captured parent PID, and a bounded
wait (180 seconds by default, configurable up to 1,800). A timeout kills the
POSIX process group and rejects the result. Successful exit and a positive final
libtest summary are required. Empty tests and empty measured-source branch scopes
are explicitly unqualified; they do not stop subsequent targets. Test failures,
changed binaries, invalid profile names, missing parent profiles, LLVM warnings,
and source/tool drift reject qualification. Build timeout is 600 seconds.

Each parent merge uses only `%p-%m.profraw` files matching its exact PID. Child raw
profiles, their PIDs and hashes are retained **unqualified**. Their executable
identity is not inferred from PID alone. Build-time profiles are separately
retained and unqualified. Every discovered executable is recorded, including
unselected and excluded ones. The report binds source hashes, compiler, flags,
object hashes, profile hashes and LLVM diagnostics.

Reports are independent object views. Shared source appears in many views;
percentages must not be added or averaged, and uncovered branches in one view
need not be uncovered elsewhere. A CLI integration parent may exercise no
application code in its own address space. Such a report does not qualify the
spawned CLI: dropping those children from a global claim would be misleading.
The command exits nonzero if any selected artifact is rejected or unqualified;
`degraded-separated-reports` can still contain individually qualified reports.
There is no successful whole-workspace coverage claim hidden behind that status.
Doctests are not executed by this companion. There is no projectwide source-region union.
[Direct CLI replay](#direct-cli-replay-at-79aab53) covers three named harnesses separately.

## Controls and scope

Nine deterministic boundary tests cover artifact admission, custom harness
rejection, package cwd, exact PID attribution, malformed/missing profiles,
failed/empty test summaries, an actual failing subprocess, changed objects,
source drift and successful-exit LLVM warning rejection. An actual subprocess
malformed-profile test verifies rejection metadata is written and the next
execution can proceed. Invalid raw names remain inventoried with a null PID;
they never become eligible parent profiles. The retired Python controls map to
Rust debug/release tests in the conversion ledger. Command logs and process
reports are stored at the campaign root with `object-NNN` stage labels; each
object keeps its own terminal evidence, raw profiles, export and HTML report.

The real initial controls used an isolated archive/checkout of
`21e5d2638c24c6254ced35d0077c55bb30a287b2` with explicit coverage-tool overlays,
Rust nightly `2026-10-09` (LLVM 23.1.3) and condition instrumentation. Values ran
seven tests; snapshot CLI ran one. Each parent-only merge, report, export and HTML
command completed without warnings. The CLI's fifteen child profiles remain
unqualified. Merging those children into the parent deliberately reproduced a
real LLVM mapping warning, which the guard rejected. Evidence is retained under
`target/coverage-executables-controls` and
`target/coverage-executables-negative`; these are local qualification artifacts,
not committed test fixtures.

## Historical expanded exact-21 run

The final isolated run retained the same exact engine checkout with only
`tools/coverage.py`, this companion and its boundary test overlaid. Command:

```sh
mise exec rust@1.99.1 python@3.14.8 -- python tools/coverage-executables.py \
  --mode condition --toolchain nightly-2026-10-09 \
  --output /Users/qxuken/projects/weekend-db/target/coverage-executables-workspace-final
```

Rust was `1.101.0-nightly`, commit
`a30aa9064df6a504b6a323c6884a2f4cfbfff666`, target `aarch64-apple-darwin`,
LLVM 23.1.3; flags were `-C instrument-coverage -Z coverage-options=condition`.
All source/tool checks remained stable. The driver discovered 65 executable
artifacts and attempted 48 libtest harnesses. Their 397 executed tests passed.
Thirty-six independent object reports qualified, with no LLVM diagnostics;
six targets had zero tests and six had no measured-source branch denominator.
Those twelve remain explicitly unqualified. The command therefore returned 1
with `degraded-separated-reports`, not a workspace percentage. Seventeen
noneligible executable artifacts were recorded without execution. The 209 child
profiles and 68 build profiles are retained, unqualified.

Empty tests: typed library, benchmark test harness, file-worker test harness,
weekend-admin test harness, and both task-tracker library/binary harnesses.
Empty measured-source scopes: study CLI integration, macro compile-fail/generated
integrations, admin decisions, snapshot audit CLI, and coordinator writers.
This is expected for several parent harnesses whose application code runs only
in children; it is not evidence that their child processes had no coverage.

Evidence: `target/coverage-executables-workspace-final/evidence.json`, SHA256
`71f4b697f0599c6bfe1dbf29a58c1ccc2b89eee630936a17094e6059e4950c46`.
Companion SHA256:
`48f2ce1929dd117958f1920098ee20456da1439bf39212da1c553ab7de9e171e`;
boundary test SHA256:
`ef212a650af92145949238a9b07620ce13913ea51728b6773a9a513603da120f`.
The earlier exploratory all-target run lacked Cargo's dynamic library search
path for the macro harness; the final run fixed that invocation and its five
macro unit tests passed. Earlier evidence is retained, not silently overwritten.

A useful gap-finding view is the macro unit executable: 96 of its 100 branch
outcomes were covered. Its four zero outcomes concern duplicate model `type_id`
and three malformed resolution attributes. Those outcomes may be exercised by
compiler children of compile-fail tests; this report alone does not establish a
whole-project testing gap. Follow up with targeted source/decision review, not
percentage aggregation.

## Failure-metadata correction and current controls

Review found that malformed profile names were rejected correctly during
selection, but the final inventory reparsed their PID and raised a second error,
preventing the per-target evidence file from being written. Inventory now
preserves invalid names with `pid: null` and `name_valid: false`; qualification
still rejects them. Nine boundary tests pass normally and under `-O`.

The expanded run above remains bound to its recorded previous driver hash; it
was not rerun after this metadata-only fix. Current-source values and snapshot
CLI controls were rerun against the same exact-21 checkout/tool overlay, using
the documented `--select` command with output
`target/coverage-executables-controls-fixed`. All eight tests passed, both parent
reports qualified, all LLVM diagnostics were empty, fifteen child profiles
remained unqualified, and source hashes stayed stable.

Current companion SHA256:
`32cc2fb9e8edcef6f5ab6e5e9f82357e4744a93f9f5f00562eda9adc5b48e014`;
current boundary tests:
`2b1448578cd52eede429190b0b528b32f456e5a84b740a9b7dbaac63fdd56120`.
Current control evidence SHA256:
`7da028f3cfb01e671329a6fd2bd66b81bccddd47e7000b494dc3e52a389f9149`.

## Parent test verdicts at 913f23b

The previous parser concatenated stdout and stderr. A regression with a
zero exit, empty stdout and a success message on stderr recorded two
passing tests and advanced to the profile check. The missing profile
still prevented qualification in that fixture.

The [runner](../xtask/src/coverage_executables.rs) now reads the final
nonempty stdout line as a complete libtest summary. Earlier nested
summaries must also be well formed and successful. Only the final count
qualifies the executable. A final zero count stays unqualified, even
with a positive count on stderr. A positive stdout summary still has to
pass the independent profile and LLVM checks. This rule assumes the
default libtest output format of the qualified toolchain.

The nine module tests cover these stream cases, CRLF, overflow, truncation,
failure, nested summaries, exact parent selection and profile discovery.
The profile iterator accepts injected directory errors so a partial listing
cannot silently qualify. Tests inject an invalid UTF-8 path directly because
APFS rejected the name during fixture creation. They also check a file
disappearing before metadata lookup and a symlink to a valid profile.

### macOS arm64 condition run

The command at the top of this page ran at `913f23b` with
`nightly-2026-10-09` and the two named selectors. Calibration covered
2, 6 and 6 of 6 branches for partial, branch-complete and complete.
All LLVM commands returned zero with empty stderr.

| Executable | Passed tests | Parent profiles | Unqualified child profiles | Covered / reported branches |
|---|---:|---:|---:|---:|
| weekend-db::values | 6 | 1 | 0 | 109 / 1,545 |
| weekend-replicate::cli | 4 | 1 | 99 | 282 / 1,545 |

Each row describes its own executable. The values binary also ignored one
test. The CLI result excludes child behavior. These measurements cannot
establish workspace coverage or compiler MC/DC.

## Artifact identity and harness selection at 5cbca9b

A test reproduced order-dependent eligibility by giving two Cargo artifact
messages the same binary through a symlink and toggling the test profile.
The previous map silently used the last message. The runner now coalesces
identical canonical rows and rejects disagreement before executing any
selected target. Both message orders are tested for profile, package ID,
target name and target kind. The row also binds the package directory,
eligibility and executable hash. Two distinct paths remain separate even
when their target labels match.

### Selection cases

The `COV-SELECT-` controls in the [decision ledger](decisions/current-scope.json)
cover every inventoried record in `libtest_target` and `artifacts`. The
following inputs witness the compound pairs. Short-circuited operands
describe the value implied by the input when evaluated independently.

| Decision | Inputs that change the result |
|---|---|
| Nonempty kinds and all library kinds | A single library qualifies. The empty list fails the first condition even though all elements satisfy the predicate vacuously. A mixed library and binary list fails the second. |
| Custom harness | A matching binary with harness enabled stays eligible. A matching binary with harness disabled is excluded. A differently named binary stays eligible. A library with harness disabled is excluded even without an entry name. These also exercise both terms of the inner OR. |
| Skip message | A compiler artifact with an executable is processed. Changing only the reason to a compiler message or giving an artifact a null executable skips it. A non-null value of the wrong type rejects discovery. |
| Test profile and supported harness | Test binary, production binary and test-profile benchmark exercise the positive case and each negative condition. An ordinary production profile also skips parsing malformed target kinds. |

Single-condition controls cover section selection, message iteration and
duplicate lookup. Propagation controls require errors for invalid target
kinds, unavailable or malformed manifests, broken Cargo output, unknown
packages, invalid profile and identity fields, missing parent directories,
canonicalization errors and an unreadable object. In the last case a
directory occupies the file path, so canonicalization succeeds first.

### Live inventory comparison

On macOS arm64 the condition command above produced 89 executables from
eight packages. Independent replay matched every executable path, hash,
package ID, target label, kind, working directory and profile against
the saved Cargo messages and package metadata. The independent eligibility
comparison checked that the eight manifests had no explicit harness
override. Synthetic manifests cover custom harnesses.

All 68 declared test targets were eligible. The remaining 21 objects
were nine ordinary binaries and twelve examples. Only the two requested
objects were executed. The values suite passed six tests with one ignored.
The replication CLI passed four and produced 99 unqualified child profiles.
Each parent produced one raw profile. Re-exporting the saved objects with
only those profiles reproduced both LLVM exports, including 109 of 1,545
reported branches for values and 278 of 1,545 for the CLI. The earlier
CLI observation was 282. These are separate run observations. Neither
an aggregate nor an MC/DC percentage is inferred.

## Full workspace run at 6f81e7b

On macOS arm64 the following command ran every eligible parent on
the exact tree of `6f81e7bdb22c241b9ebc67d67945a0a933613971`. The
[per-object table](decisions/r1-workspace-6f81e7b.csv) records the results.
Blank branch cells mean no export was attempted.

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=3 \
cargo +1.100.0 xtask coverage-executables --mode condition \
  --toolchain nightly-2026-10-09 --output target/full --timeout 600
```

The controller returned 1 with `degraded-separated-reports`. All 68
eligible executables exited successfully. The parent summaries counted
1,442 passed and 20 ignored tests. No execution was rejected. Of the 89
discovered objects, 21 were ineligible and did not run.

| Outcome | Objects | Tests passed |
|---|---:|---:|
| Measured parent | 53 | 1,065 |
| Empty measured production scope | 9 | 377 |
| No passing tests | 6 | 0 |

The nine empty production scopes were Study CLI and service diagnostics,
the three macro integrations, replication audit CLI and all three xtask
harnesses. The configured scope excludes xtask and test code, and compiler
and application children have separate mappings. The typed library,
benchmark, file-worker, Linux architecture test on macOS and both task
tracker unit harnesses ran zero tests. Each harness produced a parent
profile. Only the 62 nonempty runs went to LLVM. All 917 child profiles
and 97 build profiles remain unqualified.

The [archive checksum](decisions/r1-workspace-6f81e7b.sha256) covers
`target/archived-proof/r1-workspace-6f81e7b.tar.zst`. Extract into an
empty directory on macOS arm64 and run `sh restore.sh` with Git, tar,
shasum, Node.js 26 and the matching nightly LLVM tools. Fresh extraction
verified the source tree, all 89 executable hashes and Cargo identities,
324 process receipts and 245 LLVM diagnostics with empty stderr. Merging
only each nonempty parent's raw profiles reproduced all 62 LLVM exports
and the CSV. The archive omits build caches and rendered HTML. No union
or compiler MC/DC result is inferred.

## Macro parent follow-up at 9b3db51

The macro unit executable at `6f81e7b` still had 96 of 100 reported
branch outcomes. Four existing integration controls already tested the
diagnostics, but their execution was outside the macro unit object.
Additional rows in the unit fixtures exercise duplicate model type IDs,
a struct-level resolve marker, an unknown resolution option and a
duplicate field marker. Production expansion code is unchanged.

The [targeted result](decisions/r1-macro-9b3db51.csv) at `9b3db51`
measured 100 of 100 outcomes in that parent on macOS arm64. Repeat the
full command above with `--select weekend-db-macros::weekend_db_macros`
and a new output directory. The same replay procedure and prerequisites
apply to [this archive](decisions/r1-macro-9b3db51.sha256). Fresh
extraction reproduced the export, four mutation receipts in each of
four lanes and their exact passing baselines.

Rust 1.100.0 passed all 48 macro package tests in debug and release on
macOS and Docker Linux arm64, plus strict Clippy. Repeat with
`cargo +1.100.0 test --offline --locked -p weekend-db-macros --all-features`
and the following commands, adding `--release` for the second profile.

```sh
mkdir -p target
printf '%s\n' r1-derive-model-type-id r1-derive-resolution-struct-marker \
  r1-derive-resolution-option r1-derive-resolution-duplicate-marker > target/macro-cases
cargo +1.100.0 xtask mutations --toolchain 1.100.0 --cases-file target/macro-cases
```

The focused follow-up does not supersede the earlier full run. Compiler
MC/DC remains unmeasured.

### Rust replay at 736fd9c

The private Unix verifier reads archived executable and profile bytes
without running saved commands or tests. It checks the independently
pinned campaign against a fresh Git archive, local Cargo metadata,
the selected object set, process receipts and profile inventory. It
merges parent profiles and compares fresh LLVM exports to the originals.
Use the original host and toolchain layout, including the Cargo home
and rustup paths in the exclusion policy, nightly-2026-10-09 with LLVM
tools, cached dependencies and both source commits. The fixture commits
identify the original isolated checkouts.

From the repository root with the two local proof archives available,
run the following in a fresh shell.

```sh
set -eu
scratch=$(mktemp -d)
repo=$PWD
for tag in workspace-6f81e7b macro-9b3db51; do
  dest="$scratch/${tag%-*}"
  mkdir "$dest"
  (cd target/archived-proof
   shasum -a 256 -c "$repo/docs/decisions/r1-$tag.sha256"
   tar -xf "r1-$tag.tar.zst" -C "$dest" full)
done
export CARGO_HOME="$HOME/.cargo"
cargo +1.100.0 build --release --locked --offline -p xtask
target/release/xtask verify-coverage \
  --revision 6f81e7bdb22c241b9ebc67d67945a0a933613971 \
  --fixture-commit 297c48f5cc964a9ab366cf551afcf56f8b008853 \
  --evidence-sha256 dd34b74cba871abb7ce15ff62cf43a9fc5b89fd6d2861ad5ba1ff5ffaf1d4df1 \
  --input "$scratch/workspace/full" --output "$scratch/all"
target/release/xtask verify-coverage \
  --revision 9b3db518f385cc085af0ae7f114c60a03585e25a \
  --fixture-commit cac2b91ec671c7489bf5216939ce76dff8c9166b \
  --evidence-sha256 ccc8b3d273f1d3964bd9670e96e399cf42a7348275e95f5b30a2f76a9f408441 \
  --select weekend-db-macros::weekend_db_macros \
  --input "$scratch/macro/full" --output "$scratch/one"
cmp "$scratch/all/reports.csv" docs/decisions/r1-workspace-6f81e7b.csv
cmp "$scratch/one/reports.csv" docs/decisions/r1-macro-9b3db51.csv
```

Require successful exit and inspect the final `evidence.json`. A full
qualification gate requires `.passed and .verified and
.replay.all_selected_qualified and (.replay.selection == [])` for the
expected revision and evidence digest. A successful replay alone proves
integrity. The workspace reproduced 62 exports, 53 measured reports and
15 unqualified objects. Only the targeted macro replay qualified its
entire selection with 100/100 branch outcomes. Neither measures MC/DC.

Both CSVs matched byte for byte. Twelve negative probes rejected a bad
digest, wrong revision, truncated stdout, failed cleanup, stderr-only
verdict, extra target, missing or swapped executable, changed selection,
changed export, changed profile and a child substituted for its parent.

The xtask binary tests passed in debug and release on
macOS arm64 (324 passed, three ignored per profile) and Docker Linux
arm64 (356 passed, one ignored per profile). Strict Clippy passed in the development
profile. The two full R1 plans matched across 136 profile jobs. This
compares plans only. The [local replay archive](decisions/r1-replay-736fd9c.sha256)
contains the verifier source, test logs, plans and summary receipts.
A fresh extraction reproduced the source tree and checked the tables,
plans and verdicts. Raw inputs remain in the two separate original archives.
Independent storage transfer is pending.

### Typed and task parents at 4f9f435

At `1febce68` the typed library, task library and task binary gained four
direct tests. The codec distinguishes absent, null and empty fields and
rejects invalid list elements and UTF-8. A rejected duplicate slug leaves
the counter, index and revision intact. The CLI open helper refuses to
overwrite a database and reopens the saved task. Both packages passed
strict Clippy and 80 tests per profile with one ignored documentation
example in debug and release on macOS and Docker Linux arm64.

Only two ledger files changed between that test tree and `4f9f435`.
The typed ledger requires one current pin for its abbreviated codec paths.
The historical digest remains in prose. Comparing all 12,357 decision
IDs, dispositions, historical rows and controls against `a35cb90` found
no changes. All three production files retain their previous bytes as
a prefix followed by a test-only module declaration.

The collector resolves the source root from its build location. An initial
run with a binary built in the developer checkout failed the source check.
The [accepted archive](decisions/r1-parents-4f9f435.sha256) used a collector
built inside the clean fixture. Its [three parent exports](decisions/r1-parents-4f9f435.csv)
replayed before and after local archive restoration with identical CSVs.
The counts are covered branch outcomes over all mapped production outcomes
in each executable, including linked dependencies. They do not establish
complete branch coverage.

| Parent | Passing tests | Branch outcomes |
|---|---:|---:|
| Typed library | 2 | 36 / 1,553 |
| Task binary | 1 | 379 / 1,697 |
| Task library | 1 | 184 / 1,679 |

Use the [Rust replay procedure](#rust-replay-at-736fd9c) with the extracted
`full` directory and these arguments.

```sh
target/release/xtask verify-coverage \
  --revision 4f9f43590cd23968bd337c57892733dd96304cb0 \
  --fixture-commit 74979f18b1a0bef9753bb0db97cc217249cfeefd \
  --evidence-sha256 2d0c9bd62a81c0e720c24ae0fec4756564de8ee9060713c641e23de3bc727dc3 \
  --input "$scratch/full" --output "$scratch/three" \
  --select weekend-db-typed::weekend_db_typed \
  --select weekend-tasks::weekend_tasks --select weekend-tasks::weekend-tasks
```

### Full workspace at 4f9f435

A separate all-features run on the same clean macOS arm64 fixture
executed all 68 eligible parents. Every test process exited zero with
1,452 passing tests and 20 ignored across the suite. The controller
returned 1. The [full report](decisions/r1-workspace-4f9f435.csv)
has 56 measured parents, nine with no production scope and three with
no passing tests. Each of the three targeted rows above matches this
run byte for byte, including executable hashes.

The remaining empty tests are the benchmark and file worker binaries
under excluded tools and the Linux-only architecture suite. The nine
empty production scopes belong to Study CLI and service diagnostics,
three macro integration tests, the replication audit CLI and three
xtask executables. Track child processes and tool-only work separately.
Keep the parent-only exclusion policy and verify Linux behavior on Linux.

The [full archive](decisions/r1-workspace-4f9f435.sha256) retains exact
executables by digest, source, raw profiles, process logs and exports.
After extraction into a fresh directory, replay reproduced all 65
nonempty parent exports and the same CSV. Independent storage is pending.
Use the preceding command with the full archive, omit every `--select`,
choose a fresh output and set `--evidence-sha256` to
`98de2d1963ca8ded227e46c668811ca733687b94067e2975c6f06483b749e0b3`.
The expected verdict is verified with `all_selected_qualified=false`.

### Docker Linux arm64 at 4f9f435

A clean checkout reconstructed from the archived tree and original Git
commit ran on `aarch64-unknown-linux-gnu`. Rust 1.100.0 passed all three
`linux_architecture` tests in both debug and release with all features.
They exercise native file admission errors and preservation of an existing
file, native commit and reopen, and in-memory and simulated-disk commits.
The unsupported-architecture branches remain outside this run.

The [Linux workspace table](decisions/r1-linux-4f9f435.csv) records all
68 parent exits at zero, 1,499 tests passed and 27 ignored. The controller
returned 1 as expected for a degraded run. The same 68 labels occur in
the [macOS table](decisions/r1-workspace-4f9f435.csv). Only
`weekend-db::linux_architecture` changes status. It measured 257 of 1,578
mapped production branch outcomes on Linux. No parent totals are pooled.

| arm64 host | Measured | Empty test run | Empty production scope | Exports replayed |
|---|---:|---:|---:|---:|
| Docker Linux | 57 | 2 | 9 | 66 |
| macOS | 56 | 3 | 9 | 65 |

The [Linux archive checksum](decisions/r1-linux-4f9f435.sha256) binds
`target/archived-proof/r1-linux-4f9f435.tar.zst`. The archive includes
the original commit and source, toolchain and test logs, executable
objects by digest, raw profiles, exports and controller receipts. After
local extraction we checked every manifest entry, reconstructed the Git
tree and commit, re-exported all 66 nonempty parents and matched both
summary JSON and CSV byte for byte. Off-machine custody remains pending.

To reproduce, use the clean revision on Linux arm64 with cached locked
dependencies, Cargo home `/q/cargo`, rustup home `/bench/rustup` and
`nightly-2026-10-09` with LLVM tools. The source and coverage output
were on tmpfs. Native test files used the container's temporary directory.
This is a coverage run and establishes no power-loss or ext4 guarantee.
After verifying and extracting the archive to `$scratch`, run from the
clean checkout with a new output directory.

```sh
unset CARGO_TARGET_DIR
cargo +1.100.0 build --offline --locked -p xtask --release
target/release/xtask verify-coverage \
  --revision 4f9f43590cd23968bd337c57892733dd96304cb0 \
  --evidence-sha256 9db00965ddd0ebf3db294ebd2158bcd29ac5587cccd9196799388455d4ab9065 \
  --input "$scratch/full" --output "$scratch/replay"
cmp "$scratch/controller/reports.csv" "$scratch/replay/reports.csv"
cmp "$scratch/controller/summary.json" "$scratch/replay/summary.json"
```

Expect successful verification with `all_selected_qualified=false`.
The benchmark and file worker have empty test runs. The same nine
integration and tooling parents have empty production scopes on both hosts.

### Coverage replay controls at 4438380

The verifier gained two tests and extended four existing fixtures. The
[ledger](decisions/current-scope.json) records 12 directed pairs, two
matches with all arms and 12 propagation controls. The 28 named mutations
use the prefix `r1-cov-replay-`. Repeated AST nodes such as a guard and
its inner short-circuit expression share the same inputs. Conditions
listed for a skipped operand describe the input, not an observed evaluation.

| Decision | Positive and negative witnesses |
|---|---|
| Digest width AND ASCII hex | Six hex bytes pass. Five and seven hex bytes fail. A non-hex final byte fails at width six. |
| Parent path guard | In-tree parent components remove one part. An extra parent at the root fails. A different checkout propagates the prefix error. |
| Verdict iteration and prefix | Empty output and trailing text fail. A final summary with CRLF passes. Malformed earlier summaries and separate overflows in each counter fail. |
| Binary OR integration test | One binary and one test select their respective sections. A single library selects neither. |
| All library kinds | A library plus cdylib uses the library section. A mixed library and test falls through. A bench also falls through. |
| Manifest entry | Missing sections, a disabled library and named lists exercise the three arms. A scalar in place of a list fails. |
| Cargo test flag AND enabled harness | An ordinary enabled test passes. The same target with its test flag clear fails. A named disabled harness fails even when Cargo requests testing. |
| Profile discovery | A raw profile participates in the exact set. An unrelated text file stays outside it. |
| LLVM tool AND non-version stage | Export and merge require matching diagnostics. The version query and Cargo build do not. Missing, duplicate, unknown and malformed references fail. |

The propagation controls also cover missing target names, malformed kind
arrays, absent command and diagnostic arrays, and invalid stage names.
An unknown diagnostic must fail at the command lookup. A later generic
failure would miss a skipped lookup.

Run the following on macOS and Linux against the clean revision.

```sh
cargo +1.100.0 xtask mutations --case r1-cov-replay- --toolchain 1.100.0
cargo +1.100.0 xtask mutations --case r1-cov-replay- --toolchain 1.100.0 --release
```

### Compare two full native replays

Run `verify-coverage` on each native host first. Preserve the SHA-256
of each verifier's `evidence.json` independently. Under a common input
directory, make `mac/` and `linux/` with these two files in each.

| File | Origin |
|---|---|
| `replay.json` | The verifier's complete `evidence.json`, including its verified flag and replay summary |
| `collector.json` | The corresponding full collection's `evidence.json`, hashed in the replay summary |

Use the original bytes. The following command compares their parent
reports on either Unix host. It requires the candidate commit in Git.

```sh
cargo +1.100.0 xtask qualify compare-coverage \
  --revision "$sha" --input "$pair" \
  --mac-sha256 "$mac_replay_pin" --linux-sha256 "$linux_replay_pin" \
  >target/parent-comparison.json
```

The comparison checks both pins, collector digests, source inventories,
arm64 compiler targets, condition mode, full selection, eligible objects
and individual outcomes. It derives the measured counts and requires
the native verdicts to agree. Malformed inputs fail before producing a
report. A valid incomplete pair emits the per-label gaps and exits
nonzero. Empty tests, empty production scopes, fixture revisions or a
dirty verifier checkout keep the pair incomplete.

The report covers the two parent collections only. A successful comparison
does not imply full branch coverage, compiler MC/DC, child process coverage
or release acceptance. The original per-host LLVM replays and trusted
digests remain necessary. The comparison reads their evidence without
executing binaries or merging profiles.

For the historical pair, extract the two archives after checking their
[macOS](decisions/r1-workspace-4f9f435.sha256) and
[Linux](decisions/r1-linux-4f9f435.sha256) digests. Both collectors are
`full/evidence.json`. The macOS verifier is `clean/evidence.json` and
the Linux verifier is `controller/evidence.json`. Use these values.

```sh
sha=4f9f43590cd23968bd337c57892733dd96304cb0
mac_replay_pin=22bff3a1c6a95235b3245267de791547bb72201eab852934270f4c7c6ffd06d4
linux_replay_pin=06c30747a8336cd3ad64de536d6edf1bf88e6e38d5ff68200eec611509162229
```

Expect exit 1 after the report. The macOS collector used fixture commit
`74979f1` with the same scoped source hashes and its verifier recorded
a dirty checkout. Linux recorded a clean candidate for both stages.
Nine empty scopes and two empty tests overlap. The macOS parent for
`weekend-db::linux_architecture` adds one more empty test. Both the
identity differences and the missing parent measurements remain visible.
### Benchmark and file-worker parents at 31d9322

Two previously empty test harnesses now exercise the database directly.
The benchmark seeds 32 keys, retains the original root, commits a
16-key batch and rejects a competing writer. After reopen it compares
every key in both revisions, including the untouched half of the batch.
A separate test checks that timing stops at the first failed operation.
The file worker arms its native tracing store after seed and retention.
It requires writes followed by a flush in each of three publication
phases. Writable recovery must read the image, stabilize the root and
write and sync its witness. The test checks both keys on the current
root and the original value and absent second key on the retained root.

The first draft of the test incorrectly assumed a write-free reopen.
The implementation already requires witness stabilization. The test
now checks the two recovery syncs with witness writes between them.
Production code and the exclusion expression are unchanged. The counts
below are for the production sources linked into each executable.
They do not measure the excluded tools themselves.

Use separate clean checkouts of `31d9322d8e96bda8ebf1a99cef0085c574139d06`.
Use an absolute, new output path outside the checkout for each campaign.

```sh
export RUSTUP_TOOLCHAIN=1.100.0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3
unset CARGO_TARGET_DIR
cargo +1.100.0 build --offline --locked --release -p xtask
target/release/xtask coverage-executables --mode condition \
  --toolchain nightly-2026-10-09 --timeout 1200 --output "$scratch/full"
```

The default 180-second per-executable deadline expired in the instrumented
xtask suite on both hosts. Both supervisors verified cleanup.
The first macOS runs also failed the downstream macro diagnostic check
because its nested Cargo process selected Rust 1.99.1 outside the project
directory. Pinning Rust 1.100.0 in the environment fixed both standalone
macro tests. The explicit nightly argument still selects the instrumented
workspace compiler. The final runs started fresh on the same revision.

All 68 parent processes exited successfully per host. The collector
returned 1 for both hosts because the remaining empty scopes prevent
qualification. The [comparison](decisions/r1-coverage-31d9322.json)
reports clean matching collector and verifier revisions. Relative to
`4f9f435`, the same 68 labels appear and only the benchmark and file
worker changed classification. These are independent object counts.

| arm64 host | Passed | Ignored | Measured parents | Benchmark outcomes | Worker outcomes | xtask elapsed |
|---|---:|---:|---:|---:|---:|---:|
| [macOS](decisions/r1-mac-31d9322.csv) | 1,467 | 20 | 58 | 256/1,545 | 260/1,545 | 492.76 s |
| [Docker Linux](decisions/r1-linux-31d9322.csv) | 1,514 | 27 | 59 | 256/1,578 | 257/1,578 | 480.28 s |

Check the [macOS](decisions/r1-mac-31d9322.sha256) and
[Linux](decisions/r1-linux-31d9322.sha256) archive digests under
`target/archived-proof`. Extract each archive into an empty directory
on the corresponding platform. From that directory, run
`bash evidence/restore`, then `RUSTUP_TOOLCHAIN=1.100.0 bash evidence/replay mac`
or `bash evidence/replay linux`. The Linux replay uses Cargo home
`/bench/cargo` with registry linked to `/q/cargo/registry`, rustup home
`/bench/rustup` and proxies under `/q/cargo/bin`. Both hosts need the
locked dependencies cached and nightly-2026-10-09 with LLVM tools.
The archives retain prior rejected attempt logs separately. The macOS
archive includes the paired inputs for `qualify compare-coverage`.
Use the recorded replay digests from the comparison. Expect exit 1
with nine shared empty production scopes and one additional empty
Linux architecture harness on macOS.

## Direct CLI replay at 79aab53

The collector enables test-only launch recording for the three harnesses
below. The harness writes one new file per direct child, named by PID,
containing the path it gave to `Command`. The record contains no arguments,
environment values, credentials or service responses. The collector pins
the launch map in each object result and the campaign. Keep the complete
campaign digest separately.

The optional `verify-coverage --require-children` check requires at least
one supported harness and checks every selected supported harness. It
rechecks the pinned parent, original raw profile set and Cargo build
inventory first. For each harness, every launch must have exactly one
nonparent profile, with distinct PIDs and the expected executable path.
The path must identify the unique production binary for the same package.
The verifier checks its digest and rechecks the individual profile hashes
before merging. Each merge uses a single binary and a single harness.
LLVM mapping diagnostics, missing application source mappings and zero
branch denominators reject replay. Output is recorded in `children.json`
and the verifier's `child_replay` field.

| Harness | Child profiles per host | macOS arm64 covered / mapped | Linux arm64 covered / mapped |
|---|---:|---:|---:|
| `study-peer::cli` | 9 | 23 / 1,737 | 23 / 1,770 |
| `study-peer::service_diagnostics` | 23 | 382 / 1,737 | 384 / 1,770 |
| `weekend-replicate::audit_cli` | 9 | 19 / 1,749 | 19 / 1,782 |

These are observations from [macOS](decisions/r1-children-mac-79aab53.json)
and [Docker Linux](decisions/r1-children-linux-79aab53.json). Each includes
the binary's linked production code. The two Study rows use the same binary
on each host. Adding their outcomes would double count shared code.
The three parent scopes remain empty. This evidence depends on trusted
test harnesses and the original campaign pin. It provides no attribution
for compiler children, other harnesses or unrecorded grandchildren.

Use clean revision `79aab534b81ad5b896339f478ae7208481e7ede7` with
absolute paths for a fresh collection and replay. The parent collector
returns 1 for the empty scopes. Check the three process exits and the
replay result before accepting any child report.

```bash
export RUSTUP_TOOLCHAIN=1.100.0 CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=3
unset CARGO_TARGET_DIR
cargo build --release --offline --locked -p xtask
runner=target/release/xtask
cases=(--select study-peer::cli --select study-peer::service_diagnostics \
       --select weekend-replicate::audit_cli)
"$runner" coverage-executables --mode condition --timeout 1200 \
  --output "$scratch/full" "${cases[@]}"
# Supply the digest saved at collection time.
"$runner" verify-coverage --require-children --revision "$(git rev-parse HEAD)" \
  --input "$scratch/full" --output "$scratch/controller" \
  --evidence-sha256 "$pin" "${cases[@]}"
```

Check the [macOS archive](decisions/r1-children-mac-79aab53.sha256) or
[Linux archive](decisions/r1-children-linux-79aab53.sha256) under
`target/archived-proof`. Extract into a fresh directory on the original
platform and run `bash evidence/restore mac` or `bash evidence/restore linux`
with the same LLVM tools, nightly and cache paths described above.
The replay builds the verifier from source and compares the parent
summary, CSV and child report byte for byte.

## Separate xtask reports at 85036e2

Use `verify-coverage --xtask-report` to measure the three xtask test
executables from an existing parent campaign. The option requires all
three harnesses, the original raw profiles, binary objects and the rest
of the normal replay evidence. Each extra export uses the parent profile
rebuilt during verification. The verifier checks the binary and profile
digests after export. It resolves shared source paths within the recorded
checkout and rejects duplicate mappings, unexpected project files and
counts inconsistent with LLVM's uncovered totals. External dependencies
are excluded. Unmapped xtask source files are listed separately.

The following command replays a restored `31d9322` campaign with the
verifier built from `85036e2`. Both commits must be present locally.
Use the same platform, locked dependencies and LLVM tools as the original
collection. Set `archive` to the extracted directory and use a fresh
absolute output path. Supply the collector digest from the corresponding
[paired report](decisions/r1-coverage-31d9322.json).

```sh
cargo +1.100.0 build --locked --offline -p xtask --release
target/release/xtask verify-coverage --xtask-report \
  --revision 31d9322d8e96bda8ebf1a99cef0085c574139d06 \
  --input "$archive/full" --evidence-sha256 "$pin" --output "$out"
cmp "$archive/controller/summary.json" "$out/summary.json"
cmp "$archive/controller/reports.csv" "$out/reports.csv"
```

The separate `xtask.json` records per-file regions and branch outcomes.
The binary includes inline tests and two shared SQLite workload modules.
The commands and supervise rows cover only their integration test sources.
No subprocess data enters these counts. Zero mapped branches remain
explicitly unmeasured even when LLVM reports covered regions.

| arm64 host | Harness | Files mapped | Covered / mapped branch outcomes | Covered / mapped regions |
|---|---|---:|---:|---:|
| [macOS](decisions/r1-tooling-mac-85036e2.json) | xtask | 73 | 3,019 / 4,425 | 28,100 / 49,631 |
| [Docker Linux](decisions/r1-tooling-linux-85036e2.json) | xtask | 75 | 3,212 / 5,089 | 30,356 / 53,563 |
| Each host | commands | 1 | No mapped branches | 111 / 113 |
| Each host | supervise | 1 | 11 / 14 | 284 / 291 |

Both replays matched the original production CSV and summary byte for
byte. Their three parent scopes remain empty under production exclusions.
Tooling results provide test leads and do not establish compiler MC/DC.
The shared largest gap was `replica_progress.rs` at 176 of 298 outcomes.
On Linux, `quota_host.rs` measured 56 of 312 and `quota_writeback.rs`
measured 49 of 286. These test binaries do not exercise an entire native
quota campaign. All four Windows-specific files remained unmapped on
both hosts. Each report lists its additional platform-specific omissions.

## Commands harness children at c09c523

The Unix `xtask::commands` integration harness records each direct child
using the same test helper as the application CLIs. Seven calls list
mutations, three reject invalid shard arguments and two exercise failing
Cargo commands. Each record contains the PID and executable path only.
The fixture's shell script has no Rust coverage mapping.

For this harness, `verify-coverage --require-children` requires exactly
12 distinct non-parent profiles, the same set of launch records and
one matching non-test Cargo binary in the parent package. The verifier
checks the binary digest, merges only those profiles and requires covered
regions in `xtask/src/main.rs`. It checks the tooling file allowlist and
source inventory and returns per-file counts under
`direct_children[0].tooling` in `children.json`. The application CLI
reports retain their production filters. Full replays of earlier campaigns
without xtask launch records can still verify the parent objects. For
the old direct-child comparison use the original three selections.

Use a clean checkout of `c09c5239`, the pinned nightly with LLVM tools
and a fresh absolute scratch directory outside the checkout. Build with
the same Rust 1.100.0 environment as the preceding direct CLI replay.

```sh
runner=target/release/xtask
"$runner" coverage-executables --mode condition --timeout 1200 \
  --select xtask::commands --output "$scratch/full"
# Expect exit 1 and degraded-separated-reports for the parent.
# Supply the independently saved digest of full/evidence.json.
"$runner" verify-coverage --require-children --select xtask::commands \
  --revision "$(git rev-parse HEAD)" --evidence-sha256 "$pin" \
  --input "$scratch/full" --output "$scratch/controller"
```

All three tests passed on each host. The numbers below apply to the
non-test CLI binary for these 12 launches alone.

| arm64 host | Profiles | Branch outcomes | Regions |
|---|---:|---:|---:|
| [macOS](decisions/r1-toolcli-mac-c09c523.json) | 12 | 44 / 5,527 | 228 / 33,879 |
| [Docker Linux](decisions/r1-toolcli-linux-c09c523.json) | 12 | 45 / 6,027 | 231 / 36,298 |

Verify the [macOS](decisions/r1-toolcli-mac-c09c523.sha256) or
[Linux](decisions/r1-toolcli-linux-c09c523.sha256) archive under
`target/archived-proof`. Extract on the corresponding host and run
`bash evidence/restore mac` or `bash evidence/restore linux` from the
extraction root with the same toolchains and cache paths as the
[earlier CLI campaign](#direct-cli-replay-at-79aab53).

## Supervision children at c84c776

Use the [commands replay](#commands-harness-children-at-c09c523)
at `c84c776` and pass both `--select xtask::commands` and
`--select xtask::supervise` to both commands. The two integration
harnesses use the same non-test binary. They keep independent PID
inventories, raw profile directories and merged profiles. Each host
verified both parent objects and their distinct child profiles.

| arm64 host | Parent | Tests | Children | Child branches | Child regions |
|---|---|---:|---:|---:|---:|
| [macOS](decisions/r1-supervise-mac-c84c776.json) | commands | 3 | 12 | 44 / 5,525 | 228 / 33,879 |
| macOS | supervise | 6 | 15 | 140 / 5,525 | 873 / 33,879 |
| [Docker Linux](decisions/r1-supervise-linux-c84c776.json) | commands | 3 | 12 | 45 / 6,025 | 231 / 36,298 |
| Docker Linux | supervise | 6 | 15 | 140 / 6,025 | 884 / 36,298 |

Supervision covers four supervisor or process-table launches, ten
admission or setup failures and one cancelled fault campaign. Both the
supervisor cancellation and campaign cancellation reached their cleanup
assertions. Child coverage includes only direct xtask launches. Shell
fixtures and grandchildren have no attributed measurements. The two
parent production scopes are still empty by design.

Verify the [macOS](decisions/r1-supervise-mac-c84c776.sha256) or
[Linux](decisions/r1-supervise-linux-c84c776.sha256) archive checksum.
Use the same native restore procedure as for the commands harness.

## Macro expansion parents at 5560c6d

On both hosts the archived `31d9322` expansion test ran 38 tests
but the parent report was empty. Re-exporting the original binary
and profile without exclusions showed that LLVM spelled each production
path as `crates/weekend-db-macros/tests/../src/<module>.rs`. The tests
directory matched the exclusion expression before normalization.
The test driver itself had three of four branch outcomes covered.

The integration harness now includes each unchanged module using its
absolute Cargo manifest directory. Both new exports contain exactly the
three expected source files. The test driver stays excluded. The
production source and LLVM exclusions match the earlier revision.

| Expansion source | macOS arm64 | Docker Linux arm64 |
|---|---:|---:|
| `model.rs` | 56 / 56 | 56 / 56 |
| `record.rs` | 24 / 24 | 24 / 24 |
| `resolution.rs` | 20 / 20 | 20 / 20 |

The [macOS](decisions/r1-expansion-mac-5560c6d.csv) and
[Linux](decisions/r1-expansion-linux-5560c6d.csv) results also include
the five-test macro library parent. Each parent independently covered
100 of 100 branch outcomes. Do not add the counts across executables.

From a clean checkout of `5560c6d` with the pinned nightly and LLVM
tools, use a new absolute scratch path outside the checkout.

```sh
export RUSTUP_TOOLCHAIN=1.100.0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_TARGET_DIR
cargo build --release --locked --offline -p xtask
runner=target/release/xtask
set -- --select weekend-db-macros::expansion_guards \
       --select weekend-db-macros::weekend_db_macros
"$runner" coverage-executables --mode condition --timeout 1200 \
  --output "$scratch/full" "$@"
# Supply the SHA-256 of full/evidence.json retained at collection time.
"$runner" verify-coverage --revision "$(git rev-parse HEAD)" \
  --input "$scratch/full" --output "$scratch/controller" \
  --evidence-sha256 "$pin" "$@"
```

Require both exits to be zero and `all_selected_qualified` to be true.
Verify the [macOS](decisions/r1-expansion-mac-5560c6d.sha256) or
[Linux](decisions/r1-expansion-linux-5560c6d.sha256) checksum, extract
into a fresh directory and run `bash evidence/restore mac` or
`bash evidence/restore linux` with the native toolchain and cache layout
from the [full campaign](#benchmark-and-file-worker-parents-at-31d9322).

## Generated Record and Resolution controls at 2ce9573

The generated-code integration test exercises the actual derives against
an independent one-byte field implementation. Source branch accounting
cannot distinguish all their decisions. On macOS arm64 the unfiltered
nightly-2026-10-09 export mapped five functions named for Composite
or Empty with zero branch regions. The reported branches belonged to
the Byte test doubles and the resolution test. Removing the tests
exclusion would count harness code. Keep the production filter and
the empty parent classification.

The four tests bind the following behavioral controls. The suffixes
refer to `r1-emitted-` in the mutation registry.

| Test | Cases exercised | Mutations |
|---|---|---|
| `emitted_codec_has_explicit_wire_order_and_exact_length_guards` | Lengths 0, 2, 3, 4 for three bytes and 0, 1 for Empty. Rejection leaves the output intact. Check wire bytes and reconstruction before merge | `encode-short`, `encode-long`, `decode-short`, `decode-long`, `wire-order`, `merge-input` |
| `emitted_calls_stop_at_the_first_field_error` | Fail encode, decode and peer validation at each of three positions in wire order 2, 1, 3. Check exact error, actor, call prefix and output suffix | `encode-error`, `decode-error`, `peer-error`, `peer-direction`, `peer-actor` |
| `resolution_stops_at_each_selected_field_and_preserves_the_suffix` | Fail field 1 or 2 through the direct and automatic paths. Keep prior changes and stop at the failing field in declaration order | `field-error`, `field-order`, `resolve-error` |
| `automatic_resolution_flag_and_field_selection_are_independent` | Enable, disable and omit automatic resolution. Forward actor 7 and skip the unmarked field | `resolve-enabled`, `resolve-disabled`, `resolve-actor` |

These controls address the emitted methods described in the
[original macro audit](decisions/macros.md#m4-generated-recordresolution-behavior).
A partial output prefix can survive a field error. The transaction
provides database atomicity. The independent engine tests exercise
convergence, retained state, retry and repeat-sync behavior.

From a clean checkout of `2ce9573`, use fresh absolute output paths
and the cached dependencies for Rust 1.100.0.

```sh
export RUSTUP_TOOLCHAIN=1.100.0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_TARGET_DIR
cargo build --locked --offline -p xtask --release
for mode in debug release; do
  flag=
  if test "$mode" = release; then flag=--release; fi
  cargo test --locked --offline --all-features $flag -p weekend-db-macros
  cargo test --locked --offline --all-features $flag -p weekend-db --test crdt
  target/release/xtask mutations --case r1-emitted- --toolchain 1.100.0 \
    --output "$scratch/$mode" $flag
done
```

On macOS and Docker Linux arm64 each profile passed all four baselines
and caught all 17 controls. Removing short-buffer rejection reached the
field split with insufficient bytes. The original tests require a
returned error before any field call. Compilation errors and empty
selections cannot count as a detection.

Verify the [archive checksum](decisions/r1-emitted-2ce9573.sha256)
under `target/archived-proof`, extract into a fresh directory and run
`sh restore.sh` with Git, tar, shasum and jq. On macOS arm64 with
nightly-2026-10-09 and LLVM tools the restore also merges the raw profile
and reproduces the unfiltered generated-test export. The archive contains
no compiler MC/DC result.

## Downstream compiler diagnostics at e67d738

The normal macro integration test and `coverage-macros` share 24
[reviewed cases](../crates/weekend-db-macros/tests/ui/cases.rs).
The test asks Cargo for short, uncolored diagnostics. It requires
exit 101 with the exact error text, file, line, column and single-error
summary. An echoed identifier such as `unknown` cannot satisfy this
check. The uninstrumented nested Cargo check still isolates host
proc macros from parent sanitizer flags.

The separate Unix command builds the locked proc-macro library with
condition instrumentation. Each invalid input runs under its own
nightly-2026-10-09 rustc process with an explicit library path. Exit 1
is required for these invocations only. Each must have one primary
error, the expected JSON summary and one nonempty raw profile named
for the observed PID. The export must show one executed derive entry
and regions in the intended expansion module alone among the three.
The command records both region and branch counts. It keeps the
compiler and library digests, command arguments, source inventory,
process logs and individual profiles.

Run from a clean checkout of `e67d738` on either native arm64 platform.
Use a fresh absolute scratch path outside the checkout, locked
dependencies in the Cargo cache and the pinned nightly with LLVM tools.

```sh
export RUSTUP_TOOLCHAIN=1.100.0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
cargo build --release --offline --locked -p xtask
runner=target/release/xtask
"$runner" coverage-macros --output "$scratch/collection"
# Retain the SHA-256 of collection/evidence.json separately as pin.
"$runner" coverage-macros --input "$scratch/collection" \
  --evidence-sha256 "$pin" --output "$scratch/replay"
```

Use the independently retained digest on replay. The verifier checks
the same clean source and installed tools, revalidates the diagnostic
against the fixture, merges each raw profile again and compares the
merged bytes, LLVM summary and per-case report. It never runs a saved
compiler, command or macro. Require exit zero and `passed` for both
campaigns. The [paired results](decisions/r1-proc-e67d738.json) agree
on all inputs, locations, messages and counts. Each range below gives
the smallest and largest hit counts in a single compiler invocation.

| Derive | Cases | Branch hits | Region hits |
|---|---:|---:|---:|
| Model | 10 | 1–18 | 5–92 |
| Record | 7 | 9–12 | 43–58 |
| Resolution | 7 | 0–5 | 9–22 |

Resolution shape errors in cases 20–23 returned before a conditional
branch. The reports retain those zeros. These runs measure the loaded
proc-macro code. They establish neither compiler internals coverage
nor workspace MC/DC. Keep the original compile-fail parent classification.

Verify the [macOS](decisions/r1-proc-mac-e67d738.sha256) or
[Docker Linux](decisions/r1-proc-linux-e67d738.sha256) archive under
`target/archived-proof`. Extract into an empty directory on the same
platform and run `bash proof/restore mac` or `bash proof/restore linux`
using the cache layout of the [parent campaign](#benchmark-and-file-worker-parents-at-31d9322).
Compare `.report` in the original collection, replay and fresh
`recheck/evidence.json`.

## Full workspace replay at dbd69a2

Both arm64 hosts collected the same 68 executable labels from clean
`dbd69a265a8f325c40158949c97a4503fd50e0e5`. All 136 test processes
returned zero. The [paired report](decisions/r1-coverage-dbd69a2.json)
still records eight shared empty production scopes. The Linux architecture
harness also has no tests on macOS. Compared with `31d9322`, the only
classification change on either host was `expansion_guards`, now measured
with 100 of 100 branch outcomes.

| Host | Tests passed | Ignored | Measured parents | xtask process | xtask unit branch outcomes in separate tooling report |
|---|---:|---:|---:|---:|---:|
| [macOS](decisions/r1-workspace-mac-dbd69a2.csv) | 1,486 | 20 | 59/68 | 401.19 s | 3,186/4,675 |
| [Docker Linux](decisions/r1-workspace-linux-dbd69a2.csv) | 1,539 | 27 | 60/68 | 610.70 s | 3,390/5,337 |

The collection used the [earlier workspace command](#benchmark-and-file-worker-parents-at-31d9322)
with the 1,200-second per-process timeout. Each native verifier ran with
`--require-children --xtask-report`. It checked 68 direct launch profiles
across five parents per host. Study CLI contributed 9, service diagnostics
23, audit CLI 9, commands 12 and supervision 15. All three xtask parents
have separate tooling reports. A separate `coverage-macros` run on each
host reproduced the 24 compiler diagnostics. These scopes overlap.
Adding their counts would overstate production coverage.

The [scheduled bundle](decisions/r1-bundle-dbd69a2.json) reproduced the
paired result under the 138-job plan. Collection, comparison and bundle
verification each returned 1 as expected. The verifier rejected no
submitted receipts. It marked coverage degraded and listed five missing
inputs for this revision, covering the two Unix audits, both Windows
coordinator profiles and Windows publication. No historical receipts
were substituted.

Verify the [macOS](decisions/r1-workspace-mac-dbd69a2.sha256) and
[Linux](decisions/r1-workspace-linux-dbd69a2.sha256) archives in
`target/archived-proof`. Follow the extraction and toolchain instructions
for `31d9322` above. Each archive includes both comparison inputs and
the schedule. Fresh extraction verified 7,428 macOS and 7,498 Linux
manifest entries. The first macOS rebuild ran out of space after manifest
verification. Removing redundant working copies freed enough space
to complete the rebuild from the same extraction.

Both rebuilt verifiers reproduced the parent CSV, summary, direct children,
tooling and paired reports byte for byte. All 24 compiler case reports
matched their originals on each host. The archived macOS planner also
reproduced the bundle index byte for byte.

## Exact process timing replay at e02dc798

A clean `ab15359e` macOS `coverage-macros` run built the derive library
successfully but rejected its own build receipt. The duration was
2 seconds and 567,910,959 nanoseconds. Both JSON files contained
`2.5679109589999998`. The live `f64` had bits 4612964840219053914.
The default JSON parser returned 4612964840219053915. A comparison
between two reloaded files could miss this difference because both
would undergo the same conversion.

The private xtask now enables serde_json's `float_roundtrip` feature.
The verifier still compares the whole process record exactly.
`process_receipt_preserves_exact_elapsed_time_before_and_after_reload`
reproduced the bit mismatch before the fix. It now verifies both live
and reloaded comparisons and rejects the adjacent representable value.
The feature change is confined to the tooling manifest.

On clean `e02dc798463efa863573f0048168b610d2cc447d`, macOS and Docker
Linux arm64 each ran two independent `coverage-macros` collections with
nightly-2026-10-09 and replayed each using its own evidence digest.
All four sets matched across hosts on input hashes, diagnostics,
locations and expansion module counts for 24 cases. Individual branch
hit ranges were 1–18 for ten Model cases, 9–12 for seven Record cases
and 0–5 for seven Resolution cases. A copy of a macOS process receipt
with its build time moved up one representable value failed replay
against the original collection pin. These reports remain separate
from parent coverage and do not establish compiler MC/DC.

Check the [archive digest](decisions/macro-timing-e02dc798.sha256) in
`qualification-e02dc798/timings` on the NAS. Extract into an empty
directory, then from the clean commit run `bash "$extracted/restore" mac`
or `bash "$extracted/restore" linux` on the corresponding host with the
pinned compiler, LLVM tools and cached dependencies. The Linux run used
`/bench/cargo` and `/bench/rustup` as above. Fresh NAS extraction reproduced
both saved reports on each host. The archive also includes the original
failed macOS collection under `mac/collection`. Its source differs from
the fixed campaign. Immediate readback leaves independent custody open.

## Direct child and xtask coverage at ab15359e

Native replay used `--require-children --xtask-report` on both arm64
hosts. macOS reused the pinned collector from the
[earlier bundle](decisions/candidate-join-ab15359e.sha256). Its original
temporary checkout was gone, so the replay used the archived executables
under their SHA-256 names. Linux collected a fresh full workspace run
at the same commit because the earlier archive omitted its build objects.
All 68 test processes exited successfully on each host. The macOS harnesses
reported 1,523 passed and 20 ignored. Linux reported 1,576 passed and
27 ignored. Counts include tests in tools and examples.

Each host bound 68 direct launch profiles across five parents. Entries
below are covered branch outcomes divided by mapped outcomes per object.
The final three rows measure tooling parents and include inline tests.

| Scope | Profiles per host | macOS | Docker Linux |
|---|---:|---:|---:|
| Study CLI children | 9 | 23/1,737 | 23/1,770 |
| Study service diagnostics children | 23 | 382/1,737 | 384/1,770 |
| Replication audit children | 9 | 19/1,749 | 19/1,782 |
| xtask commands children | 12 | 44/6,007 | 45/6,507 |
| xtask supervision children | 15 | 140/6,007 | 141/6,507 |
| xtask commands parent | 1 | 1/2 | 1/2 |
| xtask supervision parent | 1 | 12/16 | 12/16 |
| xtask unit parent | 1 | 3,477/5,119 | 3,677/5,781 |

These scopes overlap. The parent comparison still exited 1 with 59
measured macOS parents and 60 measured Linux parents. Neither the direct
launches nor the later timing fix change the eight shared empty production
scopes or the Linux-only architecture test's empty macOS run.

Check the [archive digest](decisions/coverage-direct-ab15359e.sha256) under
`qualification-ab15359e/supplemental` on the NAS. Extract into an empty
directory. From a clean `ab15359e` checkout with the same toolchains,
run `bash "$extracted/replay-host" mac` or `bash "$extracted/replay-host" linux`
on the matching arm64 host. The archive stores executables by hash and
keeps the raw profiles. The script compares the parent CSV, summary,
child and tooling reports. Run `bash "$extracted/pair"` from the repository
with a release xtask to check the recorded gaps in the paired report.
Fresh NAS extraction reproduced all four report files byte for byte on each host.

## Independent CLI state checks at f2e1aa8a

Both arm64 hosts ran all 68 executable parents from clean
`f2e1aa8a1961f7acb684c74463b322fa4c3eaef7` with condition instrumentation
on nightly-2026-10-09. Three harnesses now check durable state through
independent library reads after the CLI exits.

* [Study enrollment](../apps/study-peer/tests/cli.rs) refuses replacement
  and preserves the original bytes. Reopening checks actor, collection,
  generation and the original revision 2 record.
* [Study service diagnostics](../apps/study-peer/tests/service_diagnostics.rs)
  breaks the ready pipe after seeding a real edit. The file stays byte
  identical. Revision 4 retains lesson 7 and 25 minutes of practice, while
  the bookmark still reads the initial record at revision 2.
* [Snapshot capture](../apps/weekend-replicate/tests/audit_cli.rs) checks
  the exported length and SHA-256, runs a full check on both databases
  and reads values 42 and 41 at revisions 4 and 2 respectively. The CLI
  reports an empty follower. Reopening it independently returns neither
  a durable acknowledgment nor an installed replica.

Each ratio counts covered branch outcomes in one object and scope.
The launch count applies separately on each host.

| Harness | macOS parent | Docker Linux parent | Launches | macOS children | Docker Linux children |
|---|---:|---:|---:|---:|---:|
| Study CLI | 184/1,545 | 184/1,578 | 11 | 174/1,737 | 180/1,770 |
| Study diagnostics | 263/1,545 | 263/1,578 | 23 | 384/1,737 | 390/1,770 |
| Replication audit | 298/1,545 | 308/1,578 | 12 | 290/1,749 | 296/1,782 |

With 12 xtask command and 15 supervision launches, each host verified
73 distinct direct child profiles across five groups. Parent and child
counts overlap. Use the verifier from the collection revision because
the required launch counts changed with the tests.

Both native replays passed with `--require-children --xtask-report`.
The collectors and paired comparison still exited 1. Parent measurement
rose from 59 to 62 on macOS and 60 to 63 on Linux relative to
`ab15359e`. The two macro integrations (`compile_fail`, `generated`) and
all three xtask parents have empty production scopes on both hosts.
`weekend-db::linux_architecture` has no tests on macOS. The separate
tooling report does not close these gaps or establish compiler MC/DC.

On both hosts, debug and release passed nine CLI integration tests
and three targeted xtask tests per profile. Each profile caught all
13 existing mutations selected by the three integration targets.
These controls exercise existing CLI behavior. They do not independently
mutate every new assertion.

Verify the [archive digest](decisions/coverage-cli-f2e1aa8a.sha256) in
`qualification-f2e1aa8a/cli` on the NAS. Extract into an empty directory.
From a clean checkout of the measured commit, set `extracted` to the
absolute extraction path. With Rust 1.100.0, the pinned nightly, LLVM
tools and cached dependencies, run the matching host command.

```sh
bash "$extracted/replay-host" mac
# On Docker Linux arm64
bash "$extracted/replay-host" linux
```

Each replay compares the parent CSV, summary, child and tooling reports
byte for byte. With a release xtask built, run `bash "$extracted/pair"`
to check both replay pins, the exact remaining gaps and the four
mutation result sets. The script expects an incomplete comparison.

Fresh extraction from the NAS reproduced all four reports byte for byte
on both arm64 hosts. This immediate readback leaves independent custody
and the remaining production gates open.

## Macro and Unix contract replay at cae0b1c7

The clean revision `cae0b1c716e455f7e0ed678a3bd3a5f9e565e5a2` ran all
68 parents on both arm64 hosts using condition instrumentation with
nightly-2026-10-09. Each host measured 65 parents. Compared with
`f2e1aa8a`, the two macro integration parents gained in-process evidence
and macOS now exercises the Unix file contract.

| Parent | Tests per host | macOS branches | Docker Linux branches |
|---|---:|---:|---:|
| Macro compile failures | 9 | 100/100 | 100/100 |
| Generated records | 7 | 24/24 | 24/24 |
| Unix architecture | 3 | 251/1,545 | 257/1,578 |

The [diagnostic test](../crates/weekend-db-macros/tests/compile_fail.rs)
requires exactly one expansion error matching the message in each of the
24 UI cases. The downstream compiler check still verifies the exact source
position, output and exit status. The [wire-order test](../crates/weekend-db-macros/tests/generated.rs)
parses the real composite fixture and compares Record expansions across all
six declaration permutations. Changing the explicit wire order must change
the expansion. The independent byte and call-order assertions still test
compiled output.

Each macro harness includes production expansion modules and their inline
tests. The two branch totals overlap and include those tests. Neither
measures compiler subprocesses or establishes MC/DC. The [architecture
target](../tests/linux_architecture.rs) keeps its original Cargo name.
It checks native entropy, file error classification and reopen on macOS,
while Linux still distinguishes supported and unsupported architectures.
Both measurements here exercised supported arm64 adapters.

Both profiles on each host passed 62 test executions across the macro
package and architecture target. The repeated inline tests make this an
execution count. All 17 emitted-code mutation controls were caught per
profile on each host. Docker Linux also caught both architecture guards.
The archive records the distinct case lists and baseline results.

### Remaining instrumentation scope

Both replays verified all 73 direct launches and all three tooling parents.
The production comparison exited 1 with three shared empty scopes and
no host-specific gap. The separate tooling reports include inline tests.

| Tooling parent | macOS branches | Docker Linux branches |
|---|---:|---:|
| xtask commands | 1/2 | 1/2 |
| xtask supervision | 12/16 | 12/16 |
| xtask binary | 3,534/5,195 | 3,734/5,857 |

Verify the [archive digest](decisions/coverage-unix-macros-cae0b1c7.sha256)
in `qualification-cae0b1c7/unix-macros` on the NAS. Extract into an empty
directory and set `extracted` to its absolute path. From the clean measured
revision with the pinned Rust and LLVM tools and cached dependencies, run
`bash "$extracted/replay-host" mac` or `bash "$extracted/replay-host" linux`
on the corresponding host. With a release xtask built, run
`bash "$extracted/pair"` to check both pinned replays, exact gap labels
and mutation selections. It expects the incomplete comparison.

Fresh NAS extraction reproduced the CSV, summary, tooling and direct
child reports byte for byte on each host. Linux retried the pinned
toolchain download after a connection closed during setup. Independent
custody and compiler MC/DC remain open.

## Paired tooling receipt checks at f6c79305

The [pair verifier](../xtask/src/r1_plan/qualify/comparison.rs) now
checks attached tooling reports when comparing full native collections.
Both hosts must supply the reports together. Historical pairs without
either attachment still support parent comparison. The verifier checks
the report scope, revision, collector pin, exact three target names, parent
status, object and profile digests and test counts. The [shared aggregation
code](../xtask/src/coverage_verify/tooling.rs) checks source membership,
recomputes totals from per-file counts with checked addition and rebuilds
the missing source list. Each host keeps separate per-target results under
`tooling.targets`. The production verdict still uses only parent measurements.

Running verifier `f6c79305` on the pinned `cae0b1c7` receipts produced
byte-identical JSON on macOS and Docker Linux arm64. Removing the two
tooling sections reproduces the previous comparison. The xtask binary
lacks eight source mappings on macOS and six on Linux. Four Windows
modules appear on both missing lists. The quota modules are missing
on macOS and the APFS modules are missing on Linux. The three empty
production scopes remain visible and the command still exits 1.

Five modified macOS receipts were each given a fresh outer pin. The
verifier rejected a missing attachment, a changed command branch count,
an erased unmapped list, a substituted supervision binary digest and
a changed main-file region count before printing any comparison.
This checks receipt consistency. The original native replay is still
needed to establish the underlying measurements.

Verify the [archive digest](decisions/tooling-pair-f6c79305.sha256) in
`qualification-f6c79305` on the NAS. Extract to an empty directory, set
`extracted` to its absolute path and run from the verifier checkout.

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/compare" "$extracted" target/release/xtask "$extracted/repeated.json"
cmp "$extracted/repeated.json" "$extracted/mac2.json"
cmp "$extracted/repeated.json" "$extracted/linux2.json"
bash "$extracted/negative"
```

The comparison script requires the incomplete exit and nonempty output.
The negative script creates a new input directory for its five controls.
Fresh NAS extraction on macOS reproduced both hosts' JSON and the five
failure messages. This archive contains receipts and check logs. Raw
profiles remain in the original `cae0b1c7` archive.

## Paired child receipt checks at 312996d8

When either native replay includes direct child results, the [pair
verifier](../xtask/src/r1_plan/qualify/comparison.rs) requires both.
It checks the revision and collector pin, then checks all five reviewed
groups using the [same binding rules](../xtask/src/coverage_verify/children.rs)
as native replay. Pairs without either attachment retain parent comparison.
Use a verifier with the collection's launch policy. The older nine-launch
Study and audit runs require their original verifier.

Each group binds a single non-test binary from the parent's package to
the recorded PID-to-executable map. The comparison reconstructs the
parent and child partitions from the raw profile inventory, checks the
executable digest and profile count and validates the merged digest's
format. Application files must be ordered, unique, present in the source
inventory and include the relevant application. Application branch hits
must fit the reported count. For xtask children the verifier recomputes
the separate tooling totals from per-file counts and requires execution
of the main entry. Recomputing the merged profile digest or measuring
application branches from raw profiles still requires native replay.

Both arm64 hosts produced identical JSON for the pinned `cae0b1c7`
receipts. Each host reported 73 launches in five groups. Removing
`mac.children` and `linux.children` reproduced the prior comparison.
Production measurement remains 65/68 per host with exit 1.

Eleven modified inputs with fresh outer pins failed before comparison.
They covered a missing attachment, missing and duplicated groups, a
wrong launch count, swapped binary, impossible branch count, unmapped
source, changed tooling total, mixed scopes, reassigned raw profile
and altered launch paths. The final two also updated the collector pin
in all three replay sections. The five prior tooling controls still failed.

Check the [archive digest](decisions/child-pair-312996d8.sha256) in
`qualification-312996d8` on the NAS. Extract to a fresh directory, set
`extracted` to its absolute path and run from verifier commit `312996d8`.

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/compare" "$extracted" target/release/xtask "$extracted/repeated.json"
cmp "$extracted/repeated.json" "$extracted/mac.json"
cmp "$extracted/repeated.json" "$extracted/linux.json"
bash "$extracted/negative-children"
bash "$extracted/negative"
```

The wrapper checks for the incomplete production result. Fresh extraction
on macOS reproduced both saved reports and the 16 rejection messages.
The native raw profiles remain in the original `cae0b1c7` archive.

## Parent receipt checks at 14c12c9d

Two regression tests initially failed against the comparison at
`8e89e1c0`. An ordinary parent could lack its executable digest or
report a branch remainder inconsistent with the covered and total
counts. Both cases reached the comparison.

At `14c12c9d856309bd3ada69ea165d582ff0b6ff6d`, the
[pair verifier](../xtask/src/r1_plan/qualify/comparison.rs) checks
each parent even when there is no direct child or tooling attachment.
It checks the executable digest format, a positive 32-bit process ID,
unique raw profile basenames, their embedded process IDs and raw digest
formats. The [native verifier](../xtask/src/coverage_verify.rs) uses
the same filename checks and also hashes the files on disk.

For a passing test run the comparison requires a merged profile digest
and a nonempty parent partition. Filtering the raw inventory by process
ID must reproduce both saved lists in order. Covered plus uncovered
branches must equal the total. Zero branches still leave the production
scope unqualified. Empty tests may have raw files but cannot report
partitions, merged profile or totals. Only native replay verifies the
actual files, merge and export.

The arm64 macOS and Docker Linux release binaries reproduced the earlier
`cae0b1c7` comparison byte for byte, including the incomplete verdict
and 65/68 measured parents on each host. The two new tests passed in
both profiles. On macOS, twelve altered inputs failed before comparison.
They change the merged or executable digest, either process ID bound,
either partition, raw profile uniqueness, name flag, embedded process ID,
raw digest, or the value or presence of the uncovered count. Each input
has new collector and replay pins. The prior eleven child and five
tooling controls still failed as intended.

Check the [digest](decisions/parent-pair-14c12c9d.sha256) in
`qualification-14c12c9d` on the NAS and extract into a fresh directory.
From verifier checkout `14c12c9d`, set `extracted` to its absolute path.

```sh
cargo +1.100.0 build --offline --locked --release -p xtask
bash "$extracted/readback"
```

The wrapper expects the incomplete exit with nonempty comparison JSON,
compares all three saved outputs and checks each rejection message.
Fresh NAS extraction reproduced these checks. This is receipt replay
against an earlier collector, with no new compiler measurements.
