# usage-history — src/app/api/usage/history/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/history/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 12-LOC route (`route.js`). Sole export `GET` (:4) calls
`getUsageStats()` (`@/lib/usageDb` :2) and returns
`NextResponse.json(stats)`. Pure DB-read passthrough → js_only; zero
portable surface. Scaffold `rust/usage-history` exists unmodified.
Keep JS.
