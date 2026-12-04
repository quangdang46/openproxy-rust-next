# usage-stats — src/app/api/usage/stats/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/stats/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 23-LOC route (`route.js`). Sole export `GET` (:8, plus
`dynamic = "force-dynamic"` :6) parses `?period=` (default `"7d"`,
validated against module-private `VALID_PERIODS` :4 — same set as
`usage/chart`), calls `getUsageStats(period)` (`@/lib/usageDb` :2) and
returns `NextResponse.json`. Param validation is inline, not exported →
nothing portable. No scaffold crate exists for this unit — nothing to
port. Keep JS.
