# Copying and restoring qualification evidence

Use `xtask proof-set` on macOS or Linux to copy a reviewed set of opaque
archives. Keep the trusted checksum list in the reviewed checkout. A
stored list by itself cannot establish which files the reviewer approved.

## Stage a copy

Check that the intended volume is mounted and its access controls are
appropriate for private release artifacts. Use an existing parent directory
and a new destination name. Reserve enough space for all listed files.
Keep the input pool stable and give the writer exclusive use of its output.

```sh
cargo +1.100.0 build --release --locked -p xtask
manifest=docs/decisions/qualification-afc92dc.sha256
pool=target/archived-proof
dest=/Volumes/Media/wdb/qualification-afc92dc
target/release/xtask proof-set --manifest "$manifest" --source "$pool" stage "$dest"
```

The manifest is at most 1 MiB. Each line contains a lowercase SHA-256,
two spaces and one filename. Use ASCII letters, digits, dots, underscores
and hyphens, starting with a letter or digit. Duplicate names, paths,
symlinks and the two reserved manifest names are rejected. The pool can
contain unrelated material. Only listed files are copied.

The writer requests a private directory and owner-only files, syncs each
archive and hashes the closed files on readback. After all hashes match
it writes and syncs `SHA256SUMS.partial`, syncs the directory, renames the
list to `SHA256SUMS` and syncs the directory and parent. The final list
marks a complete set. A failed final sync can leave a visible list.
Require a successful command and verify again after reconnecting to the
storage. A network filesystem's durability depends on the server and
mount settings.

## Verify and restore

Repeat verification using the independent checksum list. Restore to
another fresh directory with an existing parent.

```sh
target/release/xtask proof-set --manifest "$manifest" --source "$dest" verify
target/release/xtask proof-set --manifest "$manifest" --source "$dest" restore target/restored-proof
target/release/xtask proof-set --manifest "$manifest" --source target/restored-proof verify
```

Verification requires an exact directory inventory, a byte-identical
stored manifest and matching hashes for all files. Restore verifies the
source first and checks the new copy on readback. The commands preserve
the originals. If interrupted, keep the failed directory separate and
retry with a fresh name. A directory without its final list cannot pass
verification even if all archive bytes arrived.

Record the source revisions, manifest digest, total bytes, storage
location, owner, retention period and last successful restore. Preserve
the local copy until the independent restore succeeds. File hashes
establish byte equality. Run the qualification checks inside each
restored archive separately before accepting the results.

## PR #114 checkpoint

The [seven-file list](decisions/qualification-afc92dc.sha256) covers
head `00f9f46` and merge `afc92dc`, which share tree
`ed6609fd08c4085ec53bf5d184d45a1d7f1f8c76`. The later
[32-cycle measurement](decisions/r3-long-3a703bf.sha256) has its own
source and manifest. Keep it separate.

After verifying the seven archives, extract each into a separate empty
directory on macOS arm64. Run the following from those directories with
the recorded toolchain caches and Docker Linux arm64 available. Set
`archives` to the absolute path of the verified archive directory. The
commands below belong to these frozen proofs and include their original
replay scripts.

| Archive stem | Replay |
| --- | --- |
| `hosted-00f9f46` | `sh restore.sh` |
| `matrix-afc92dc` | `sh matrix-restore.sh` |
| `attribution-afc92dc` | `sh restore.sh "$archives"` |
| `operations-afc92dc` | `sh restore.sh` |
| `r3-afc92dc` | `sh restore.sh` |
| `compatibility-afc92dc` | `python3 replay.py .` |
| `windows-afc92dc` | `bash restore.sh` |

## Local restore drill at a68c235d

The [drill receipt](decisions/custody-a68c235d.sha256) covers all 95
checksum lists added between `70e3c832` and `a68c235d`. Of these,
89 pin individual archives and six pin 50 evidence files inside them.
The release build of xtask on arm64 macOS staged, verified, restored
and verified each archive individually. The original pool stayed in
place. Each restored copy matched the trusted SHA-256 and the original
bytes. All 88 compressed tar listings and the ZIP integrity test passed.
The separate nested check streamed each specified evidence file from
the original archives and compared its SHA-256 to the corresponding
Git pin.

The first attempt ran out of space after 37 archives while restoring
`r1-expansion-linux-5560c6d.tar.zst`. The 150,317,936-byte staged copy
still verified. The partial 17,260,544-byte restore lacked a completion
marker and failed verification. After reclaiming temporary space, the
drill restarted in a fresh directory and passed all 89 archives totaling
4,841,103,137 bytes. The retry checks for space for two copies plus
512 MiB before each transfer. Other writers can still exhaust capacity.

For replay on macOS, use the reviewed tree at `a68c235d`, its Git
history, the original archive pool and the release build described
above. Verify the receipt checksum and extract it separately. From
the repository root with `extracted` set to the absolute extraction
path, run the following commands.

```sh
set -eo pipefail
bash "$extracted/audit"
bash "$extracted/nested" | diff -u "$extracted/inner.log" -
bash "$extracted/drill" | diff -u "$extracted/results" -
```

The audit checks the recorded manifest bindings and outcomes. The
last two commands reread the evidence and repeat the copy cycle.
The NAS was unavailable. Independent custody, restore after reconnect
and semantic replay of the final release remain open.
