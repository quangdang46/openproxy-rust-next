# usage-stats — src/app/api/usage/stats/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/stats/` (0 ported; `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 23-LOC route (`route.js`). Sole export `GET` (:8, plus
`dynamic = "force-dynamic"` :6) parses `?period=` (default `"7d"`,
validated against module-private `VALID_PERIODS` :4 — same set as
`usage/chart`), calls `getUsageStats(period)` (`@/lib/usageDb` :2) and
returns `NextResponse.json`. Param validation is inline, not exported →
nothing portable. Scaffold `rust/usage-stats` exists (bridged later); port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
