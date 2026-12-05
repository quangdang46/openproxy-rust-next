# usage-stream — src/app/api/usage/stream/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/stream/` (`GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (exports empty — GET is js_only), diff n/a, gate fail (behavior — no recorded cases, expected) | PARTIAL |

Notes: Assigned to agent-11. 70-LOC route
(`src/app/api/usage/stream/route.js:5`): `GET` builds a `ReadableStream`
SSE response wired to `statsEmitter` (`update`/`pending`), calls
`getUsageStats`/`getActiveRequests` (`@/lib/usageDb`, SQLite IO) and a
`setInterval` 25s keepalive. Streams, timers, emitter and module state
cannot cross the JSON wire → `js_only`, `exports: []`. `record` now
completes with 0 cases (earlier per-case timeout on the infinite SSE
stream no longer applies since nothing is recorded); crate builds
clean, fmt+clippy pass, all gate checks pass except `behavior`.
`port::get` is an `Err` stub; `enable` must rewire `GET` to the JS
original. The reusable pieces (`getUsageStats`, `statsEmitter`) belong to
the `src/lib/usageDb` unit, not this route.
