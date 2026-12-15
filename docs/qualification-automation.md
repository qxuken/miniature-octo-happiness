# Qualification automation

The private Unix Rust command `verify-coverage` now replays
[separate executable reports](coverage-executables.md). The run at
`6f81e7b` completed 68 harnesses and returned 1. Its 53 measured reports,
nine empty scopes and six empty test runs explain why a single exit code
cannot describe the evidence. An exit code alone must never waive a gate.

## Freeze and verify a plan

The private Unix commands `qualify plan` and `qualify verify-plan` cover
the R1 matrix, the separate Windows logical publication selection and
two full-workspace coverage runs. They neither launch jobs nor certify
the candidate. Hosted CI still uses `r1-plan` and shares its selection
and rendering code with these commands.

Run from the repository root, with an existing parent directory and a
fresh output path. Save the printed SHA-256 independently of the plan.
Use the same planner build or rebuild its source from the same revision.

```sh
sha=$(git rev-parse HEAD)
plan=target/qualification-plan
pin=$(cargo +1.100.0 xtask qualify plan --revision "$sha" --output "$plan")
cargo +1.100.0 xtask qualify verify-plan --revision "$sha" \
  --plan "$plan" --plan-sha256 "$pin"
```

For a pull request pass the same `--base "$base"` to both commands,
using a full commit ID with a common ancestor in local history. Omitting
the base requests the complete matrix and both coverage runs. With a
base, changes to shared tooling still select every R1 case. The ledger
flag `native_macos_on_diff` routes portable cases to Linux and keeps
the native macOS selection on Darwin even for these shared edits.
An older ledger without this flag retains the original duplication on
shared changes. The plan's `r1.full` field describes case selection.
Read the matrix for host assignments. Weekly, manual and release tag
plans omit the base and retain full cross-platform execution.
The separate Windows publication job follows its workflow path filter.
An empty PR comparison schedules zero jobs.

The planner reads the candidate and merge-base blobs from Git, ignoring
local edits and replacement objects. It records the exact commit and
tree, base and merge base, all tracked Cargo lockfile hashes, registry
and ledger hashes, planner source hashes, toolchain settings, matrix
and ordered case-list hashes. The files are directly usable by the
existing workers. Verification recomputes the plan from the supplied
commit and comparison, checks the independently retained pin and
requires the exact file set and contents. It rejects changed ordering,
missing files, symlinks and extra entries. Discard incomplete outputs
and choose a fresh directory for a retry.

Plan identity and execution evidence are separate. A runner must still
verify its own source, toolchain, platform, filesystem, features, actual
execution and cleanup before its results can satisfy a planned job.
The full release also needs the other [roadmap gates](remaining-roadmap.md#follow-up-implementation-and-qualification).

## Check hosted R1 dispatch

Use `qualify verify-dispatch` on Unix to compare a frozen plan with the
downloaded R1 schedule and the jobs GitHub created. It accepts the project's
Engine checks and standalone R1 qualification workflows. Capture **one
complete attempt** after the planner succeeds and all shards appear. A
partial retry cannot stand in for that attempt.

Verify the ZIP of `r1-plan-<attempt>` against its recorded GitHub digest
before extracting it into a new directory named by `hosted`. Keep the
original plan and pin generated with the candidate's planner. Record the
SHA-256 of the jobs snapshot separately at capture. For a PR, use the
actual head and base commits from that run.

```bash
repo=qxuken/miniature-octo-happiness
gh api --paginate --slurp \
  "repos/$repo/actions/runs/$run/attempts/$attempt/jobs?per_page=100" >jobs.json
jobs_pin=$(shasum -a 256 jobs.json | cut -d' ' -f1)
cargo +1.100.0 xtask qualify verify-dispatch \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --hosted-plan "$hosted" --run-id "$run" --attempt "$attempt" \
  --jobs jobs.json --jobs-sha256 "$jobs_pin" >dispatch.json
```

Omit `--base` for full plans. Replay checks the Git source, every plan
file, page counts, run and attempt identity, unique job IDs, planner
success, expected job names and runner labels. It returns a map of
scheduled names to job IDs. A job may still be queued or have failed.
Use the job conclusions and raw receipt checks below to verify execution.

## Replay partial job retries

Start with the last attempt that ran the planner and its complete jobs
pages. Keep that attempt number in `--attempt` and its ZIP in
`--hosted-plan`. For each later partial rerun, save all jobs pages
from the same run, including attempts that retried unrelated jobs.
Each prior attempt must have reached a terminal state before capture.
Use a fresh directory and set `last` to the last attempt under review.

```bash
set -eo pipefail
parts=()
for ((n=attempt+1; n<=last; ++n)); do
  gh api --paginate --slurp \
    "repos/$repo/actions/runs/$run/attempts/$n/jobs?per_page=100" >"attempt-$n.json"
  parts+=("attempt-$n.json")
done
test "${#parts[@]}" -gt 0
jq -s . "${parts[@]}" >retries.json
retry_pin=$(shasum -a 256 retries.json | cut -d' ' -f1)
retry_args=(--retries retries.json --retries-sha256 "$retry_pin")
```

Append `"${retry_args[@]}"` to each of `verify-dispatch`,
`plan-hosted-unix` and `verify-hosted-unix` before output redirection.
Keep the pin with the original job and plan pins. The report binds the
supplied history. Independently check the last attempt number against
the run because a saved history cannot detect a later omitted rerun.

Each newly executed job replaces its previous ID, outcome and artifact
suffix. Queued, failed and cancelled replacements invalidate earlier
successes. Keep superseded receipts outside the replay input. A planner
rerun requires starting over with its own plan and full dispatch.

GitHub can omit unchanged jobs or copy their execution records into
the next attempt with fresh check IDs. Save every page as returned.
When an execution finished strictly before the new check was created,
the verifier checks its UTC timestamps, runner, steps, outcome and
branch against the selected execution. A matching copy keeps the
original job ID and artifact suffix. A mismatch stops verification.
Equal finish and creation times do not establish a copy. Keep the
original evidence and reason for each retry.

## Plan hosted Unix downloads

Capture all artifact pages after the jobs snapshot. Keep both inputs and
their pins. This offline planner uses the same schedule and dispatch checks
as `verify-dispatch`. Omit `--base` for full plans.

```bash
set -eo pipefail
gh api --paginate --slurp "repos/$repo/actions/runs/$run/artifacts?per_page=100" |
  jq '[.[].artifacts[]]' >artifacts.json
artifacts_pin=$(shasum -a 256 artifacts.json | cut -d' ' -f1)
cargo +1.100.0 xtask qualify plan-hosted-unix \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --hosted-plan "$hosted" --run-id "$run" --attempt "$attempt" \
  --jobs jobs.json --jobs-sha256 "$jobs_pin" \
  --artifacts artifacts.json --artifacts-sha256 "$artifacts_pin" >downloads.json
downloads_pin=$(shasum -a 256 downloads.json | cut -d' ' -f1)
jq '[.jobs[]] | group_by(.state) | map([.[0].state,length])' downloads.json
jq -r '.jobs | to_entries[] | select(.value.state=="download") |
  [.key,.value.zip.id,.value.zip.bytes,.value.zip.sha256] | @tsv' downloads.json >selected.tsv
mkdir zips
while read -r name id bytes hash; do
  gh api "repos/$repo/actions/artifacts/$id/zip" >"zips/$name.zip"
  test "$(wc -c <"zips/$name.zip")" -eq "$bytes"
  echo "$hash  zips/$name.zip" | shasum -a 256 -c -
done <selected.tsv
```

Only completed, successful Unix jobs with an unexpired matching artifact
get download instructions. Each other row reports `pending`, `unsuccessful`,
`missing` or `expired`. A missing artifact can reflect an incomplete API
capture. Repeat the capture in a fresh directory if needed. The command
rejects ambiguous matches, wrong revisions and wrong runs. A successful
plan can have zero downloads and makes no claim of worker acceptance.

### Include Windows in the same download plan

Use `qualify plan-hosted` in place of `qualify plan-hosted-unix` in
the capture command. The inputs, pin requirements, retry options and
download loop are identical. This command also lists the scheduled
Windows coordinator profiles and, when selected, the separate logical
publication job. The planner, review report and unrelated CI jobs stay
outside the download set. Run the following to see the assigned Windows
artifact names, latest job IDs and collection states.

```bash
jq -r '.jobs | to_entries[] | select(.key | startswith("r1-windows")) |
  [.key,.value.job_id,.value.state] | @tsv' downloads.json
```

### Pin extracted hosted receipts

Save the digest of `downloads.json` when the planner emits it. After
checking every selected ZIP against its recorded size and SHA-256,
extract each into a fresh `$input/<artifact-name>` directory. Run this
once in the capture environment for either hosted planner.

```bash
matrix_pin=$(cargo +1.100.0 xtask qualify pin-hosted \
  --downloads downloads.json --downloads-sha256 "$downloads_pin" \
  --input "$input")
```

Keep the printed digest and the download plan pin independently of the
receipt directory. This command requires exactly the directories marked
`download`, rejects an empty selection and creates `$input/pins.json`
without overwriting an existing file. Use a local filesystem that supports
hard links. The command writes a complete file in a temporary directory
under the input root before linking it to the final name. A failed write
leaves the final name free for retry. If the process is interrupted,
retain any existing pins and use a fresh extraction for another capture.

Replay accepts a regular `pins.json` file up to 1 MiB. It reads at most
one extra byte to detect growth after the metadata check. A read error
after a valid JSON prefix fails replay, as does an error while enumerating
the artifact directories. Keep the input directory unchanged throughout
replay.
The index is reproducible from the verified ZIPs and carries no power-loss
durability guarantee.

Each entry hashes the sorted list of
relative paths and file digests described below. Capture can succeed while
other jobs are pending. Only replay checks worker results against the
frozen schedule. Use the saved digest for replay, even after copying files.

### Replay the complete hosted schedule

Use `qualify verify-hosted` for one report across all three hosts. Use
the artifact names from `plan-hosted` as directory names under a single
fresh input root. Verify the ZIP digests before extraction. Capture
[sorted inventory pins](#pin-extracted-hosted-receipts) for every
extracted directory, including Windows, and store the resulting
`pins.json` digest independently as `matrix_pin`. Keep the raw ZIPs
and download plan outside that root. Windows publication has
`evidence.json` at its root. Each coordinator profile has
`selected.txt` and `mutations/evidence.json`.

```bash
cargo +1.100.0 xtask qualify verify-hosted \\
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \\
  --hosted-plan "$hosted" --run-id "$run" --attempt "$attempt" \\
  --jobs jobs.json --jobs-sha256 "$jobs_pin" \\
  --input "$input" --pins-sha256 "$matrix_pin" --output "$output"
```

Use the same retry arguments for planning and replay. Each worker
keeps its latest scheduled attempt. Missing jobs and rejected receipts
appear separately and prevent success. The coordinator profiles must
agree on compiler and Cargo versions. Publication covers both profiles
in one receipt. The result covers scheduled R1 jobs only. Other CI
checks and compiler coverage require separate evidence.

For independent Windows replay, use the
[coordinator verifier](#replay-windows-coordinator-jobs-on-unix) and
pass publication separately with `--publication-sha256`.

## Replay hosted Unix mutation jobs

Use the same frozen inputs as [dispatch verification](#check-hosted-r1-dispatch).
Capture the jobs pages after the selected workers finish. Download the
matching artifacts, keeping their GitHub names and digests. Verify each
ZIP against the independently recorded digest before extracting it into
`$input/<artifact-name>`. Each directory has `selected.txt` and
`mutations/`. Keep ZIPs and extracted Windows jobs outside this directory.

Use [pin-hosted](#pin-extracted-hosted-receipts) with the Unix plan and
save its printed digest as `unix_pin`. To cross-check the per-artifact
digest independently on the expected filenames, run

```bash
(
  cd "$input/$artifact"
  find . -type f | cut -c3- | LC_ALL=C sort | xargs shasum -a 256
) | shasum -a 256
```

The generated `$input/pins.json` maps each artifact name, such as
`r1-ubuntu-latest-debug-0-1`, to its lowercase digest. Recomputing pins from the files
under review would lose the independent integrity check.

```bash
cargo +1.100.0 xtask qualify verify-hosted-unix \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --hosted-plan "$hosted" --run-id "$run" --attempt "$attempt" \
  --jobs jobs.json --jobs-sha256 "$jobs_pin" \
  --input "$input" --pins-sha256 "$unix_pin" --output "$fresh_output"
```

Omit `--base` for full plans. The verifier checks successful job IDs,
the exact case order and profile, source hashes from Git, compiler host,
command arguments, process cleanup, both streams and libtest verdicts.
An incomplete run returns nonzero and lists verified, missing and
rejected jobs separately. A complete result requires every scheduled
Unix shard and at least one verified job. Windows and coverage have
separate checks. Hosted ZIPs omit runner binaries, so only their reported
digests are available. The local worker audit below additionally checks
the saved executables and attempt history.

## Run and audit local R1 jobs

On macOS or Linux, build the private xtask in a clean checkout at the
planned revision. Use the same compiled binary for every step. The worker
checks its embedded mutation registry against the checkout. Keep generated
output in an ignored directory such as `target`. Fetch locked dependencies
for the selected packages and standalone manifests before running offline.
The SQLite cases also require the SQLite development library.

For a full plan, the following Bash example selects one explicit local
shard. Supply the independently saved plan digest and the same revision
and comparison arguments used for planning. To use an affected plan,
include `--base "$base"` in the common arguments and pick a job that is
present in that plan's `matrix.json`.

```bash
cargo +1.100.0 build --locked --offline -p xtask
runner=target/debug/xtask
common=(--revision "$sha" --plan "$plan" --plan-sha256 "$pin" \
        --runs target/local-r1)
case "$(uname -s)" in
  Darwin) job=macos-latest-0-debug ;;
  Linux) job=ubuntu-latest-0-debug ;;
esac
"$runner" qualify run "${common[@]}" --job "$job" >target/first.json
"$runner" qualify run "${common[@]}" --job "$job" --resume >target/reused.json
"$runner" qualify audit "${common[@]}" --job "$job" >target/audited.json
cmp target/first.json target/reused.json
cmp target/first.json target/audited.json
```

Omit `--job` to run or audit **all R1 matrix jobs on this host**, which
can take hours. Use `--resume` when the runs directory exists. An empty
selection or a requested job for another host fails. A fresh run requires
a new directory. Only one local worker or auditor can hold its lock.

Each job gets numbered attempts. A successful attempt retains the exact
case list, worker evidence, process reports, both log streams and a
completion record with file digests. The worker removes its regenerable
build and source copies after verification. A resume always checks the
latest attempt. Missing jobs start automatically. A failed or interrupted
attempt requires `--resume --retry-reason "reason for retry"` and remains
on disk. Investigate any rejected result before retrying. Older successes
cannot hide a newer incomplete attempt. Execution stops at the first
error. Audit reports all selected missing or invalid jobs without
executing tests.

The worker rechecks the plan and local source, runner digest, Rust
version, OS, output device, profile and ordered case list. It reconstructs
baseline, cleanup and mutation commands, rechecks process completion and
log lengths, and applies the original test verdict rules. Keep a trusted
copy of the successful JSON report separately and compare to a new audit
to detect replacement of an entire receipt and its local checksums.
Rebuilding xtask, changing source, switching devices or changing plans
can invalidate local reuse.

The JSON field `complete` applies only to the selection reported by that
invocation. These commands do not execute Windows workers, Windows logical
publication, coverage or the other release gates. A complete result for a
filtered job says nothing about the other planned jobs.

## Replay two archived Unix workers

Use `qualify verify-hosts` for a plan with jobs on **both** Linux and macOS.
Build the original planner from the candidate commit. Keep that commit
and its comparison history available in Git. On each host run the
unfiltered audit after all its jobs finish. Record the SHA-256 of each
successful stdout report and the original plan digest independently.

Copy the full attempt directories to `$bundle/mac/receipts` and
`$bundle/linux/receipts`. Save the corresponding unmodified reports as
`mac/audited.json` and `linux/audited.json` and the exact xtask executables
as `mac-runner` and `linux-runner` at the bundle root. Use a fresh output
path. Omit `--base` for a full plan.

```bash
cargo +1.100.0 xtask qualify verify-hosts \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --input "$bundle" --mac-sha256 "$mac_pin" --linux-sha256 "$linux_pin" \
  --output target/host-replay >target/host-report.json
```

The current verifier reconstructs the schedule with the candidate's
planner and selection source digests. Any difference from the pinned
plan fails replay. It extracts the Git tree, hashes both saved runners
without executing them and checks the latest attempt of every Unix job
against the candidate registry, source inventory and process logs.
Earlier attempts must form a contiguous sequence. Their contents are
outside the successful receipt and need separate archive checksums.
Each host must use a consistent compiler, runner and recorded device.
The replay machine can use a different device.

A successful report lists the verified attempts and identifies other
scheduled jobs, Windows publication and coverage under `outside_scope`.
The pins protect against changes after capture. They cannot establish
the trustworthiness of the original worker or its host.

## Replay Windows coordinator jobs on Unix

Use `qualify verify-windows` for the single planned Windows coordinator
shard in debug and release. Extract the two hosted artifacts separately
under `$bundle/debug` and `$bundle/release`. Each contains `selected.txt`
and `mutations/`. Check each ZIP against its independently recorded
GitHub digest before extraction. Save the SHA-256 of each original
`mutations/evidence.json` independently of the working copies.

Use the original frozen plan and its digest. Include the original
`--base "$base"` for a comparison plan. The default verifier checks
the candidate's own planner and selection hashes.

```bash
cargo +1.100.0 xtask qualify verify-windows \
  --revision "$sha" --plan "$plan" --plan-sha256 "$pin" \
  --input "$bundle" --debug-sha256 "$debug_pin" --release-sha256 "$release_pin" \
  --output target/windows-coordinator-replay
```

For a historical commit that predates frozen plans, run `qualify plan`
with the current verifier and add `--reconstructed-plan` to the replay.
The report marks that distinction. Keep the same verifier build for
both steps. A reconstructed plan cannot prove what a scheduler originally
dispatched.

The replay extracts the Git source, checks every copied file hash,
recreates the reviewed edits and compares the exact case lists and
profiles. It checks commands, process retirement, both log streams,
the expected assertion and the Cargo test executable path and digest.
It reads archived artifacts as data. Runner hashes are reported as
recorded by the two jobs. These artifacts omit the worker executables,
so replay cannot independently verify those runner hashes. The current
contract requires x86-64 MSVC, Rust 1.100.0, exact source bytes and the
reviewed coordinator oracle. Unix jobs, Windows logical publication and
coverage have separate evidence.

## Replay Windows logical publication on Unix

The publication job runs both profiles in one artifact. Verify the ZIP
against its recorded GitHub digest, then extract it into its own empty
directory. Pass that directory as `--input`. Use the saved SHA-256 of
its original `evidence.json`. This mode accepts one publication pin and
rejects coordinator pins. Use the same plan and revision rules as above.

```bash
cargo +1.100.0 xtask qualify verify-windows \
  --revision "$sha" --plan "$plan" --plan-sha256 "$pin" \
  --input "$publication" --publication-sha256 "$publication_pin" \
  --output target/windows-publication-replay
```

Replay requires a plan that schedules publication. It checks both
reviewed path errors in the pinned fixture, the original and changed
source, and a baseline and mutant in each profile. Every Cargo artifact
must be in the build directory for its exact case, profile and variant.
The verifier checks the archived executable hash and the expected error
assertion in the captured libtest output. A missing or extra command,
file or result fails replay. The report excludes coordinator, Unix and
coverage jobs. A release decision still requires all required receipts
to refer to the same candidate and plan.

## Verify one scheduled bundle

```sh
cargo +1.100.0 xtask qualify verify-bundle --revision "$sha" \
  --plan "$plan" --plan-sha256 "$pin" --input "$bundle" \
  --pins-sha256 "$bundle_pin" --output target/bundle-replay
```

Add `--base "$base"` for an affected plan. Supply the frozen plan directory
and independently recorded SHA-256 digests of `plan.json` and
`$bundle/pins.json`. Regenerating the pins from whatever arrived loses the
independent check. The verifier regenerates the schedule from Git and
compares every plan file. It accepts only the frozen plan format.

In `pins.json`, set `revision` to the full commit ID, `plan_sha256` to
`$pin` and `receipts` to an object mapping each scheduled key to the
SHA-256 of its file. Keep the original worker directories intact under
the bundle root.

| Key | Pinned file | Required alongside |
|---|---|---|
| `mac`, `linux` | `unix/<host>/audited.json` | Worker receipts and `unix/<host>-runner` |
| `hosted_mac`, `hosted_linux` | `unix/<host>/hosted.json` | Original plans, GitHub jobs and extracted worker receipts for that host |
| `windows_debug`, `windows_release` | `coordinator/<profile>/mutations/evidence.json` | Selection and raw worker outputs |
| `publication` | `publication/evidence.json` | Both publication profiles |
| `coverage_mac`, `coverage_linux` | `coverage/<host>/replay.json` | Corresponding `collector.json` |

Include only scheduled keys. A missing half of a pair prevents replay of
that pair. The index records missing pins, rejected evidence and valid
reports with outstanding gaps separately. Coverage uses the trusted native
replays and checks both source inventories against the Git snapshot.
It does not run LLVM again.

Require exit zero and `replay.complete` in the output `evidence.json`.
This qualifies only the scheduled mutations and parent coverage for that
plan. An affected run can pass with just four Unix jobs. An empty
schedule cannot pass.

### Include GitHub workers in a bundle

After [pinning the extracted downloads](#pin-extracted-hosted-receipts),
use `stage-hosted` to prepare the directory. It takes the same dispatch
and input arguments as `verify-hosted`. For example, for a push with a
base commit and no retries, use the following commands.

```sh
set -eo pipefail
bundle_pin=$(cargo +1.100.0 xtask qualify stage-hosted \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --hosted-plan "$hosted" --run-id "$run" --attempt "$attempt" \
  --jobs jobs.json --jobs-sha256 "$jobs_pin" \
  --input "$input" --pins-sha256 "$matrix_pin" --output "$bundle")
cargo +1.100.0 xtask qualify verify-bundle \
  --revision "$sha" --base "$base" --plan "$plan" --plan-sha256 "$pin" \
  --input "$bundle" --pins-sha256 "$bundle_pin" --output "$replay"
```

Pass the original retry file and its digest to `stage-hosted` if the
capture spans attempts. Supply a fresh destination under an existing
parent outside the downloads. The command checks the job identities,
compares the copied inventories with their pins and writes `pins.json`
last. A failed copy can leave an incomplete directory. Use a fresh path
for retry. Keep the returned digest independently.

For a full candidate, add `--full` to staging while retaining the
dispatch's original base. The command first checks every supplied
platform against the full Git schedule, including the exact case lists.
Use the full plan and omit `--base` for subsequent bundle verification.
Staging accepts partial captures so operators can see missing jobs
during replay. It never supplies coverage or private delivery receipts.
When adding those entries, preserve the staged pins and independently
record the digest of the resulting index.

Choose one source per host. For example, use `hosted_linux` with
local `mac`. Supplying both keys for a single host fails the check.
Use `unix/linux` or `unix/mac` as the host directory. Place these files there.

* `plan/` holds the frozen dispatch plan including `plan.json`.
  `hosted-plan/` holds the verified GitHub plan artifact.
* `jobs.json` holds all pages for the original attempt. Include
  `retries.json` for subsequent partial attempts when applicable.
* `receipts/` holds the extracted worker directories and `pins.json`.
  Keep only entries for this host from the verified download inventory.
  Preserve artifact names, including the original attempt suffix.
* `hosted.json` holds numeric `run_id` and `attempt`, the original
  `base` commit (null for a full plan), and `plan_sha256`, `jobs_sha256`
  and `pins_sha256` for the dispatch manifest, jobs and receipt pins.
  Include `retries_sha256` when using a retry history.

Pin the descriptor in the outer bundle. Replay reconstructs both plans
at the bundle revision. The host's ordered matrix rows and case list
digests must match across plans. A push that ran every Linux shard can
therefore supply Linux evidence even if macOS ran a smaller selection.
The verifier checks each selected job and raw worker inventory. A missing
or rejected shard leaves the host incomplete. Hosted reports identify
the recorded runner digest. The executable remains unavailable for
independent hashing.

## Check a full candidate against one source tree

On Linux or macOS add `--candidate-evidence` to `verify-bundle` and
omit `--base`. Use a full plan. The same `pins.json` must include
all the scheduled keys above and eight more entries in `receipts`.
Each extra key names a directory under the bundle root. Its value is
the SHA-256 of that directory's `evidence.json`. Preserve the full
extracted evidence alongside each controller.

| Additional keys | What replay checks |
|---|---|
| `macos-arm64`, `linux-arm64`, `linux-x64`, `windows-x64` | Minimum-Rust workspace and consumer results, combined package and three isolated packages per lane |
| `fuzz` | Complete bounded ASan campaign, archived inputs, target counts, process results and retained logs |
| `benchmark` | [Release workloads](private-delivery.md#benchmark-workload-replay-at-bc73677b), process receipts, final history sizes, source pins and recomputed summary |
| `soak` | Bounded lifecycle rounds, executable, process cleanup, log hashes and timing summary |
| `resource` | Resource envelope controller, source archive, worker receipt, reconstructed observations and images |

The controller extracts the candidate from Git once. Both workload
source inventories, including any driver overlays, must equal that
tree. Build the collecting xtask inside the clean candidate checkout.
Its repository root comes from the directory where Cargo built it.
Changing the working directory of an existing binary leaves its
repository root unchanged.

Require exit zero, `replay.candidate_evidence == true` and
`replay.complete == true`. Inspect `missing`, `rejected` and `degraded`
separately. Successful rows survive a failed sibling check. This
mode checks consistency and the presence of the named campaigns.
Deployment budgets, campaign durations, compiler MC/DC, other native
fault and sanitizer gates and owner acceptance still need separate review.

## Reuse existing commands

Keep `coverage-executables` for collection, `r1-plan` for mutation case
selection, `mutations --cases-file` for exact execution and `proof-set`
for copying and validating archives. Candidate replay calls the same
verifiers as the individual campaign commands. See the
[verified replay commands](coverage-executables.md#rust-replay-at-736fd9c)
for the coverage digest and exact selection requirements.

## Verify before scheduling more work

1. Freeze the exact source tree and commit. Bind Cargo lockfiles, feature
   sets, compiler and LLVM binaries, target, filesystem, runner version,
   case lists and exclusion rules. Keep dirty developer files out of the
   candidate. Refuse to combine different candidate identities.
2. Reconstruct the expected set from Cargo metadata, manifests and raw
   build messages. Check exclusions and custom harnesses independently
   of the collector. Verify all artifact hashes. Require exactly one
   terminal record per selected object and none for an unselected one.
3. Recheck process supervision, stdout and stderr lengths, clean exit,
   complete final stdout verdict, PID and raw profile inventory. Rebuild
   each parent profile separately using pinned LLVM tools. Re-export
   against its exact executable, compare complete exports, source hashes
   and integer totals, and retain the raw files and any diagnostics.
   Never execute binaries or scripts supplied by a receipt during replay.
4. Emit deterministic JSON and CSV with one row per object. Keep process
   success, replay integrity and qualification separate. A replay can
   succeed for a faithfully recorded degraded run. The release gate must
   still report unqualified rows. Report unexpected zero denominators,
   missing expected targets, rejected results and changes to declared
   scope. Keep compiler MC/DC separate from branch counts.
5. Test the verifier against a known-good fixture and one independently
   altered input at a time. Include a missing object, a swapped executable,
   wrong source tree, ambiguous aliases, a child substituted for a parent,
   stderr-only success, failed cleanup, a changed export, a truncated
   receipt and an unexpected empty scope. Corruptions must be detected
   even when a new checksum list is generated for the modified files.

## Control cost and preserve evidence

| Trigger | Work |
|---|---|
| Local edit | Run affected unit and regression tests. Show missing evidence and estimated local disk requirements before a full run. |
| Pull request | Keep the existing affected R1 plan. Run replay fixture tests on Linux. Avoid a new macOS lane. |
| Weekly or manual | Run the full R1 matrix and a separate full coverage campaign on the pinned toolchain. Publish per-object changes and failures in the job summary. |
| Release candidate | Require exact-source receipts across all promised platforms and profiles, including distributed features. Restore from independent storage and verify again. |

Reuse a completed task only after replay verifies every input binding.
Retry a failed shard in a new attempt directory. Preserve earlier failures,
record the reason for retry and distinguish runner interruptions from test
failures. Verify the complete planned set before producing a final report.
When changing platform routing, compare the union of cases in both
profiles and verify that every omitted macOS repeat still runs on Linux.
Keep explicit macOS cases, Darwin file and replacement paths, native
tests and the selected FFI path checks in the macOS jobs.

Store identical binaries once by digest. Exclude regenerable build caches
and rendered HTML from long-term proofs. Keep raw profiles, logs, source,
original machine-readable exports and the trusted checksum list outside
the archive. After a fresh local replay, stage the archive with `proof-set`
when the NAS is mounted. Restore to a new directory and replay again before
discarding the last local proof. If storage is unavailable, mark custody
pending. Do not silently create a local directory at the mount point.
Deployment budgets, legal approval, support ownership and actual operator
acceptance remain explicit human gates.

## Replay operator recovery after download

Use `verify-incident` on a single extracted 85-command drill. Keep
the original SHA-256 of its `evidence.json` separately. Obtain the
controller revision, CLI build revision, profile and rustc host triple
from the build record. Verify the enclosing archive against its saved
digest before unpacking. Do not derive the expected pin from the copy
being checked.

```bash
cargo +1.100.0 xtask verify-incident \
  --input "$extracted/operator-recovery-release" \
  --evidence-sha256 "$original_pin" \
  --revision "$controller" --artifact-source "$cli_source" \
  --profile release --host x86_64-pc-windows-msvc
```

The historical pair uses `operator-recovery` for debug and
`operator-recovery-release` for release. Its CLI revision is
`2bc8e795934af30d108dae7bc6c7b0cbd5c4715b`. Candidate runs use
`candidate-operator/debug` and `candidate-operator/release` with both
SHA arguments set to the checked-out candidate. The independent
observer builds in debug for both profiles.

The [step list](../xtask/tests/incident-steps.tsv) fixes the command
order, exit or intentional stop, and program role. Replay checks the
complete file inventory, retained binaries, process results and selected
output assertions. These cover the logical fixture, current and retained
values, journal identities and slots, backup hashes, stale and mixed
rejections, continued receipts and offline local acknowledgments.
The verifier reads the saved files without starting any archived program.
The CLI source revision remains an operator declaration. Keep build logs
and binary hashes for provenance. Replay does not establish deployment
authority, external fencing, or a follower durability acknowledgment.

The operator job checks the download against its upload digest and
replays the extracted receipts with pins from the original output.
This runs within the existing job. Explicit historical Windows checkouts
predating the step list skip that replay. Record this as a qualification
gap when using such a checkout.

### Reopen the downloaded operator images

After verifying an incident receipt, use an observer built from the
reviewed checkout to open the actual databases in the same directory.
For example, with the release control above, run

```bash
cargo +1.100.0 run --offline --locked \
  --manifest-path tools/incident-recovery/Cargo.toml \
  --target-dir target/incident-recovery -- \
  reopen "$extracted/operator-recovery-release"
```

The [observer](../tools/incident-recovery/src/main.rs) obtains a
read-only lease and runs a full graph check on each valid database.
It expects 23 valid images and a header-damaged negative control
that must fail to open with `UnsupportedFormat`. The fixed case list
includes original, backup, restored and intentionally stale images.
Each server family must preserve the storage identity recorded by the
operator. Each journal must refer to that server and contain the
expected slot, revision, pending state and exact receipt bytes.
Local journal acknowledgments have no bearing on follower durability.

The operator job runs both checks on the downloaded package. The
observer runs from the local Cargo target directory. Keep the downloaded
executables as evidence only. Read-only open still requires an exclusive
lease, so close any other handles to the extracted images first.

## Run one hosted workspace ThreadSanitizer check

Use a pushed branch that contains the focused dispatch option. Record
the run URL and compare the run's head SHA with the intended commit.

```sh
branch=$(git branch --show-current)
git rev-parse HEAD
gh workflow run check.yml --ref "$branch" -f tsan_only=true
```

The macOS job builds the pinned runtime, checks the calibration cases and
runs all workspace tests with all features and instrumented std. Inspect
`workspace-sanitizer-thread` even on failure. Check the recorded source,
command, timeout and cleanup report in `sanitizer-thread-evidence`.

The clean `errno-reuse` control must exit zero without a race report.
For `race` and `errno-race` alone, the runner sets
`TSAN_OPTIONS=abort_on_error=0:exitcode=66`. Darwin can otherwise
terminate with SIGABRT after printing the warning. Each deliberate race
must exit 66 and report a data race with a `write_volatile` frame.
All three controls must load the pinned runtime and retire cleanly.
The workspace runs without the override. A signal, timeout, cleanup
failure or race in the workspace fails the check.

A Windows candidate SHA takes precedence over both switches. Windows MSRV
takes precedence over TSan. Leave all three inputs unset for a full
manual run. Tags always select the full matrix. A branch diagnostic
cannot replace PR merge checks or qualify a release on another tree.

## Replay the coordinator before and after package download

Use `verify-coordinator` on the two extracted coordinator artifacts
from one host and attempt. Keep the original package alongside its
first recovery directory. The second artifact contains the recovery
directory contents at its root. Verify each ZIP against the digest
from the GitHub artifact service before extraction. Pin the two
`evidence.json` files independently. In the hosted job these hashes
come from the local producer outputs before reading the downloads.

```bash
cargo +1.100.0 xtask verify-coordinator \
  --revision "$checkout" --host "$triple" \
  --original "$first" --original-sha256 "$first_pin" \
  --roundtrip "$second" --roundtrip-sha256 "$second_pin"
```

Use the full Git checkout ID recorded by the package job. On a pull
request this can be the test merge. The host is the producer's rustc
triple. The verifier compares the delivered files, package identity,
both fixture sources, ten command records per run, retained binaries,
discovery transcripts and ordered recovery results in both profiles.
It checks the original and delivered package locations separately so
repeating the first receipt cannot satisfy the second stage. The two
builds may produce different executable hashes. Each must match its
own retained bytes.

This command reads the archives after extraction without running
downloaded binaries. The [live recovery test](coordinator-artifact-recovery.md)
still exercises the pending journals, repeated lost replies, retained
roots and original files. Independent source-tree attribution, server
durability and operator acceptance remain separate checks.
