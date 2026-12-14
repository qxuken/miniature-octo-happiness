# Private release contract

Packages use `MIT OR Apache-2.0` and retain `publish = false`.
Consumers pin source or verified private artifacts. Project name and
0.1 version remain provisional. Disk, wire, C ABI and Rust APIs have
independent compatibility boundaries.

The first deployment has no predecessor release to upgrade. Private
development snapshots and archived fixtures remain regression inputs. A
mixed-version deployment needs its own qualified version pair.

Runtime queries expose package version, baseline format 2, ABI 1, source ID and
feature flags through `weekend_db::version` and the C header. The C function
`wdb_format_version()` takes no database handle. To identify an individual
image, use the verified inspection report's `format_version`. It reports 2
for V2, 3 for packed directories and 4 for extended capacity. Ordinary
builds report unknown source. Artifact tooling embeds the revision and
marks development builds dirty.

```sh
cargo xtask package --output /absolute/new/package-directory --features replication,crdt
```

The tool builds with the lockfile, checks exports against the header,
compiles/runs C and C++ consumers, exercises the delivered ABI, checks
identity and records hashes and commands. Source changes during packaging
reject. The packager reads the enabled features from the Cargo artifact
message for the engine's shared library. The original and relocated library
must report the same mask through `wdb_features`. The manifest records
`cargo_feature_mask` from the build and `runtime_feature_mask` after
successful verification.
The bits are replication `1`, CRDT `2` and fault injection `4`.
[Cargo artifact messages](https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages)

The tool forces the release profile to unwind and queries the
actual compiler's panic configuration before building. A remaining
`panic=abort` from Rust flags or Cargo configuration rejects the package.
The manifest records the selected panic strategy and SHA-256 hashes of
build-related environment overrides and discovered ancestor/Cargo-home
configuration files. Configuration contents and registry credentials
are omitted. Those hashes identify inputs without retaining their
contents, so keep the configuration securely for later reproduction.
The private [xtask crate](xtask.md) owns this orchestration and package lifecycle.
Rust now owns ABI loading, platform/compiler policy, bounded attribution and
delivered-source validation as well. Use `cargo xtask check` and `cargo xtask
package`; the old Python check/release entry points are retired. The
[conversion ledger](xtask-conversion.md) records the retirement of the non-packaging Python tooling.
Compiler wrappers and the compiler remain trusted tools.
The package includes `notices/inventory.json` and copied attribution
files for the actual Cargo compiler-artifact package IDs emitted during
the isolated library build. This includes build dependencies and proc
macros. Each entry records its name/version, declared license expression,
Cargo source, lockfile checksum where available, manifest hash, and
copied license/notice hashes. Project-level notices are explicitly
identified for workspace packages. Notice paths must resolve within
their package or the separately admitted workspace root, with bounded
file and aggregate copy sizes.

The matching toolchain's `COPYRIGHT-library.html` supplies standard
library attribution and is copied with its hash. Missing declarations,
empty or missing named and declared notices, invalid notice paths, malformed
registry checksums, and empty or missing standard-library notices produce
review items and prevent candidate eligibility. The Odin profile also requires
a nonempty license from the compiler root. License expressions and copied texts remain
inputs for legal review. The tooling does not approve their terms.
Metadata and compiled package IDs are joined using Cargo's opaque
package identity. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)

Candidate eligibility means these packaging checks passed from clean source;
the roadmap adds further acceptance gates. Native Windows compiled C11/C++17
consumers passed at checkpoint 83954e8. The new private Windows packager
requires its own candidate run. Optional `--odin` packages generated bindings
and runs a standalone consumer against the exact artifact. macOS Odin/C/C++
and Linux C/C++ relocation checks passed after fixing a temporary install-name
dependency; the package is moved and its build directory removed before checks.
See [Windows packaging](windows-private-package.md) and
[Odin packaging](odin-private-package.md) for scope and evidence.
The [same-source minimum-Rust run](private-delivery.md#combined-and-isolated-matrix-at-651654c)
ties workspace tests, the four feature masks and optimized combined traces
together on macOS arm64, Linux arm64 and x64 and Windows x64.

Incompatible byte formats require a new version, read-only rejection by
unsupported readers, logical migration, archived source and rollback tests.
Preserve a verified backup before migration. Archived fixtures start in
`tests/fixtures/README.md`.

C consumers compare header ABI version with the loaded library. Status
and kind numbers retain their meanings. The header defines opaque handle
ownership, valid pointers, buffers and close quiescence. Incompatible
signatures or ownership require a new ABI version. Test exact artifacts.

Rust consumers pin the matching workspace, macros and typed runtime.
Optional [Rust source packaging](rust-source-package.md) delivers the exact
source inventory and lockfiles and verifies a fresh typed/CRDT consumer. Registry
dependencies remain external; optional Docker proof isolates the copied source.
Expansion and schema/wire markers require compatibility tests.
Replication and CRDT decoders enforce separate versions. Mixed-version
deployment requires an interoperability test before rollout.

Panic containment requires unwind-enabled artifacts. Refcount exhaustion
intentionally aborts. Pointer validity and close quiescence remain C
caller obligations. Platform/device assumptions in DESIGN.md are part
of the durability contract.

## Ownership and qualification workload

The security-report and release-owner contact is `sec@qxuken.dev`, supplied by
the owner on 2026-11-09. [SECURITY.md](../SECURITY.md) describes reporting and
private patch handling. The primary deployment profile is a Linux server and
macOS client. A reproducible 30-day simulated workload passed with stored task/study updates,
retained history, sync/restart failures and restore. See
[workload evidence](monthly-workload.md).
Native architecture/filesystem evidence and measured latency/resource results
accompany that workload. Accelerated calendar simulation does not establish a
month of continuous wall-clock uptime or device power-loss behavior.

## Rechecking a Windows candidate

Use the optional `windows_candidate` input on the
[Engine checks workflow](../.github/workflows/check.yml) to run the
Windows compatibility and operator recovery jobs for a frozen commit.
Select a branch containing the workflow, then supply a full lowercase
commit SHA that GitHub can fetch. For example, from that branch:

```sh
gh workflow run check.yml --ref "$(git branch --show-current)" \
  -f windows_candidate="$(git rev-parse HEAD)"
```

The workflow revision selects the job definitions. Both jobs check out
the requested candidate, compare its HEAD with the requested SHA and use
the candidate's tools. Record both revisions. When rechecking a PR test
merge, save the commit ID before dispatch because the merge ref can move.

* Check the candidate compatibility artifact for all five profiles.
  Verify the historical and candidate lockfiles, binaries and receipts.
* In the operator artifact, use `candidate-operator/{debug,release}` and
  `candidate-operator-build/{debug,release}`. The separate
  `operator-recovery` results exercise the fixed historical control.
* Check the Windows filesystem and architecture in the evidence and
  verify the downloaded ZIPs against GitHub's artifact digests.

### Recheck Windows minimum Rust and Odin

To isolate a slow build or verify a workflow change, push the intended
branch and dispatch its head with `windows_candidate` empty.

```sh
gh workflow run check.yml --ref "$(git branch --show-current)" \
  -f windows_msrv_only=true
```

Confirm the run's head SHA before using the results. The job keeps the
same compiler, debug and release tests, isolated packages, Odin publication
faults and NTFS exhaustion checks as the full workflow. Inspect both
`weekend-db-windows-msrv-X64` and `weekend-db-windows-odin-faults-X64`.
Partial uploads from a cancelled job cannot establish success. A manual
run has its own workflow identity and cannot replace a PR check.

If both inputs are supplied on a branch, `windows_candidate` takes
precedence and selects only compatibility and operator recovery.
For full qualification, leave the SHA empty and the MSRV option off.
Release tags always select the full matrix. A focused run cannot qualify
a release by itself.
