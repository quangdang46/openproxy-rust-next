# usage-stream — src/app/api/usage/stream/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/stream/` (`GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 1 case then per-case timeout (infinite SSE stream); diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Assigned to agent-11. 70-LOC route
(`src/app/api/usage/stream/route.js:5`): `GET` builds a `ReadableStream`
SSE response wired to `statsEmitter` (`update`/`pending`), calls
`getUsageStats`/`getActiveRequests` (`@/lib/usageDb`, SQLite IO) and a
`setInterval` 25s keepalive. Streams, timers, emitter and module state
cannot cross the JSON wire → `js_only`. `record` captured one `{}` case
then hit the per-case timeout (the stream never ends — expected, the
original does this itself). cases.jsonl emptied on js_only re-record;
crate builds clean, all gate checks pass except `recording`/`behavior`.
`port::get` is an `Err` stub; `enable` must rewire `GET` to the JS
original. The reusable pieces (`getUsageStats`, `statsEmitter`) belong to
the `src/lib/usageDb` unit, not this route.
