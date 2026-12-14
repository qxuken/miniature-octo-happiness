# Administrative driver decisions

The final 20 driver records at `db34e0fb` all belong to
`weekend-db::weekend-admin`. The [manifest](current-scope.json)
binds 14 records to named controls. The six rows below record
execution or scoped native evidence. No engine or CLI source changed.

## Shared limits parser

Run the two tests in `db_limits::tests` in the admin binary. The
[service review](app-support-current.md) describes the shared cases.
The admin mutations run the same edits against this target separately.

| Input | Outcome |
| --- | --- |
| No prefix, including an empty slice | Leave the command intact and return no profile |
| Prefix without a profile, missing separator, unknown key, nonnumeric value or depth 65 | Invalid |
| Nine distinct keys | Consume two arguments, preserve the tail and set all nine fields |
| Repeat each key after the full profile | Invalid at the duplicate bit |
| Two keys | Apply both and preserve the other defaults |

The prefix and duplicate guards each have both outcomes. The field
match has one mutation per arm including the unknown key. The four
error sites check the returned error. Truncating iteration after the
first key loses the remaining fields. Iteration retains execution-only
status.

## Dispatch and profile selection

`admin_profiles_gate_each_logical_command_before_reporting_success`
uses the same 304-byte golden logical fixture for both command pairs.
The CLI receives a valid command after every profile. A parse failure
must therefore surface even when dispatch would otherwise succeed.

| Profile | Import and import-stream | Export | Export-stream |
| --- | --- | --- | --- |
| Invalid depth 65 | Invalid, no database | Invalid, no output | Invalid, no output |
| Valid entry limit 0 | Limit, no database | Limit, no output | Limit, empty output |
| Absent on retry | Database created | Exact fixture | Exact fixture |

Every refusal has empty stdout. Streaming export creates the output
before checking the source, so the test checks its length and removes
it before retry. The three profile sites each have a mutation that
skips a supplied profile and another that forces a restrictive profile
when absent. Each guard and its pattern describe the same pair of
inputs. Counting their syntax records separately adds no independent
condition. Remapping the initial parse error to Io fails separately.

The [dispatch table](admin-dispatch-current.md#current-dispatch-across-native-platforms)
covers the command arms. Compared with `7262b10`, dispatch now receives
the unconsumed argument slice. The command patterns and the Windows
compact guard are unchanged. The Windows witness in
`tests/admin_decisions.rs` is byte-identical to that revision. For
the same valid file, unknown returns Invalid and compact returns
UnsupportedPlatform. Both preserve the bytes. The manual
`windows-admin` job checks both constant-guard substitutions.

## Native error paths

The manual `linux-exchange` job in the
[capacity workflow](../../.github/workflows/storage-capacity.yml)
runs the otherwise ignored stream I/O test and the 32-bit length test
in both profiles. The Linux arm64 run used Docker and the i686 musl
executable ran under QEMU. The following controls were replayed
separately from the 24 portable `r1-admin-driver-` cases.

| Fault | Required observation | Mutation detected |
| --- | --- | --- |
| Input metadata returns EIO | Io and no database, retry succeeds | Return Invalid |
| Final output sync returns EIO | Io with no success message, golden bytes visible, retry succeeds | Return Invalid |
| Sparse 4,294,967,296-byte input on i686 | Limit before publication, then UnsupportedFormat for an 80-byte invalid header | Return Invalid or substitute zero for the overflowing length |

The native error rows record the observed outcomes on these platforms.
They do not measure independence inside the OS or standard library.

| Source | SHA-256 |
| --- | --- |
| `tools/admin.rs` | `e8877f80ea74efad3e385a97b37859e06f5a9098ad6ea27675a76cf0d638cde4` |
| `apps/support/db_limits.rs` | `67d552df555109a4fcafa85c389dab42f8719ba25de5170526c21bdff6b1cf25` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend-admin | apps/support/db_limits.rs:12:5–12:8 | 473..476 | for_iteration | parse | All nine fields, duplicate interruption and r1-admin-driver-iteration. |
| E | weekend-db::weekend-admin | tools/admin.rs:77:5–77:10 | 2749..2754 | match | run | Command table, invalid fallback and both logical command pairs after parsing the prefix. |
| C | weekend-db::weekend-admin | tools/admin.rs:145:25–145:45 | 5537..5557 | match_guard | run | Windows compact versus unknown at the same arity, same file and unchanged guard. |
| E | weekend-db::weekend-admin | tools/admin.rs:183:67–183:68 | 7335..7336 | try_propagation | run | Final sync EIO after writing the golden bytes and successful retry. |
| E | weekend-db::weekend-admin | tools/admin.rs:188:87–188:88 | 7588..7589 | try_propagation | run | Input metadata EIO before publication and successful retry. |
| E | weekend-db::weekend-admin | tools/admin.rs:189:63–189:64 | 7659..7660 | try_propagation | run | i686 length overflow versus representable invalid header. |
