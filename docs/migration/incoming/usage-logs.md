# usage-logs — src/app/api/usage/logs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/logs/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 12-LOC route (`route.js`). Sole export `GET` (:4) calls
`getRecentLogs(200)` (`@/lib/usageDb` :2) and returns
`NextResponse.json(logs)`. Pure DB-read passthrough → js_only; zero
portable surface. Scaffold `rust/usage-logs` exists unmodified.
Keep JS. (Near-duplicate of `usage/request-logs` — see
`usage-request-logs.md`.)
