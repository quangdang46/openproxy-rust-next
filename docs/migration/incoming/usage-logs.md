# usage-logs — src/app/api/usage/logs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/logs/` (0 ported; `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 12-LOC route (`route.js`). Sole export `GET` (:4) calls
`getRecentLogs(200)` (`@/lib/usageDb` :2) and returns
`NextResponse.json(logs)`. Pure DB-read passthrough → js_only; zero
portable surface. Scaffold `rust/usage-logs`: port.rs holds a compiling
`Err("js_only: …")` stub; every gate check passes except `behavior`
(0 recorded cases — nothing portable to record; same as
auth-status/v1beta-models). Do NOT enable — nothing to switch on.
Keep JS. (Near-duplicate of `usage/request-logs` — see
`usage-request-logs.md`.)
