# Witnessed value prefixes and cached parent bounds

An object spans multiple regions only when its header plus payload exceeds 4,096 bytes. The header takes 64 bytes, so the payload of every such object exceeds 4,032 bytes. For a byte value, a further 16 bytes encode the tag and byte count. The largest single-region byte body therefore has 4,016 bytes.

Eager value recovery and paged shape recovery get their parent argument from the current DATA object or enclosing VALUE. Both have already registered every region they occupy before walking child references. Cached values and shapes likewise entered the cache only after registration. The offset check requires the child to start strictly before the parent. If its cached end extended past the parent's start, the two registered extents would overlap. Whichever registered second would already have returned Corrupt. This applies only to these VALUE lookup paths.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| C | weekend-db::weekend_db | src/storage/codec.rs:1220:12– | 41441..41519 | short_circuit_and | object | When size exceeds REGION the payload length condition is necessarily true. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1314:13– | 45456..45458 | if | value_inner | An already registered VALUE cannot overlap its already registered parent. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1345:24– | 46758..46760 | if | verify_shape | The cached shape ends at or before the registered parent, including the adjacent case. |
