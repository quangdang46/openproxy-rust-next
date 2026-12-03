# api-web-fetch — src/app/api/v1/web/fetch/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/web/fetch/` (`OPTIONS`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 13 cases (OPTIONS 1, POST 12, 0 threw) but all js_only; gate not runnable — diff fails on stub | BLOCKED |

Notes: Assigned to agent-12. 19-LOC route
(`src/app/api/v1/web/fetch/route.js`). `OPTIONS` (route.js:6)
returns fixed-header `Response` (platform object). `POST`
(route.js:19) is a one-line delegate to `handleFetch` from
`@/sse/handlers/fetch.js` — URL fetch/extract pipeline: all IO,
js_only; nothing pure is exported.

Module IS importable under plain Node (no `next/server`, no
`node-machine-id` in its chain), so `record` produced 13 cases —
but returns are `Response` objects serialized to `{}` and the real
POST does fetch IO; exports stay js_only, no honest port exists.
Scaffold crate removed; no coverage faked.
Orchestrator: portable logic is `handleFetch` in
`src/sse/handlers/fetch.js` — check which plan unit owns it; keep
this route in JS.
