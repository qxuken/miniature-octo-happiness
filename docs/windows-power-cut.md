# Windows power-cut harness calibration

Qualification is complete when the native Windows CI calibration passes. Run the
`windows-power-cut` profile in the Storage capacity qualification workflow to
repeat it on a hosted runner. It covers ledger verification, retained-only
corruption and process interruption. Physical power loss is untested.
[Passing Windows calibration](https://github.com/qxuken/miniature-octo-happiness/actions/runs/47400783345/job/145278333019)

At `3d3fbde`, the native Windows x86_64 MSVC release run passed all eight barrier and ledger unit tests and all five integration tests. It checked the exact set of recoverable revisions, retained-only payload damage, incorrect bookmarks and process interruption at every flush boundary. This run predates the post-verification lookup fault test at `8e882a1`. [Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48882059284/job/150325951781) · [Restored log checksum](decisions/windows-power-cut-3d3fbde.sha256)

At 512419f, a closed reporting pipe made the worker or controller exit with an error. If the controller loses its output while announcing CUT_READY, its external ledger can already contain both the receipt and the CUT line. Preserve the ledger, verify the recovered database and record whether the operator actually saw the marker. The Windows test recovered the acknowledged bookmark and verified its contents. [Native Windows output](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48896703411/job/150376980219)

## Optional hardware setup

Use a dedicated Windows test machine with a disposable local NTFS volume. The
controller and its ledger must stay powered when the host and its drive lose
power. The controller runs a worker over an existing SSH connection and prints
a marker for an operator or external outlet controller. No outlet commands
are built into the binary.

Build the same source on both machines with
`cargo +1.100.0 build --release --locked --features fault-injection --bin power-cut`.
Install the binary on each machine's PATH. The Windows worker uses the native write-through file adapter.

## Run an optional hardware trial

These commands run on the independently powered controller. Substitute the
SSH host and volume. Use a fresh trial seed, new database path, and a new ledger
for each trial. The example overwrites a BLOB whose previous contents are
reachable only through bookmark 1.

```sh
ssh -T winlab power-cut init D:/wdb/trial-451.db 451
power-cut drive trial-451.ledger 451 3 ack ssh -T winlab power-cut worker D:/wdb/trial-451.db
```

On `CUT_READY step=3 phase=ack`, cut the Windows machine's power externally.
The controller has flushed the receipt to its own disk and keeps the writer
connection open. Record the actual outlet event and timing separately. SSH
disconnect alone cannot confirm a power cut. Cold-boot Windows, keep the
database closed, copy the recovered image, and verify on the controller:

```sh
scp winlab:D:/wdb/trial-451.db trial-451.recovered.db
power-cut verify trial-451.ledger trial-451.recovered.db
```

Use `complete` in place of `ack` to exercise the whole protocol with an orderly
exit. For a directed interruption, choose `before-1`, `after-1`, `before-2`,
`after-2`, `before-3`, or `after-3`. These park the last request around the
append, root-slot and witness flush respectively. Each preceding operation
must complete and acknowledge exactly three successful flushes. For cuts
during active I/O, independently trigger power loss during a longer
`complete` run. A disconnected drive command may report failure; retain the
ledger and verify the recovered file. Preserve the binary hashes, Windows
build, storage hardware, firmware, cache settings, phase and ledger per trial.

## Oracle

The workload repeats edit, retain, overwrite, release. Each edit inserts a
permanent sequence key and replaces a deterministic 32 KiB BLOB. The controller
syncs an intent before sending each operation, and validates and syncs the
returned revision and bookmark ID before issuing another. Only one operation
can be in flight. Verification opens the image read-only under a 64 MiB engine
budget, checks the complete graph, then checks the exact current and retained
revision, keys, payload bytes and bookmark set against the ledger.

An unacknowledged operation can ordinarily be absent or wholly present. A
recorded cut around flush 1 requires the old root; a recorded cut after flush
3 requires the new root. An acknowledged final operation must always survive.
The CI calibration substitutes a valid older image and separately damages one
byte in a retained-only BLOB. Both must fail. The boundary tests kill a process
at all six flush markers and after acknowledgment.
