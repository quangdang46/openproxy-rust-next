# usage-chart — src/app/api/usage/chart/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/chart/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 21-LOC route (`route.js`). Sole export `GET` (:6) parses
`?period=` (default `"7d"`, validated against module-private
`VALID_PERIODS` set :4 — `today|24h|7d|30d|60d|all`), calls
`getChartData(period)` (`@/lib/usageDb` — SQLite/JSON IO :2) and wraps
in `NextResponse.json`. URL-param validation is inline in the handler,
not an export → nothing portable. Scaffold `rust/usage-chart` exists
unmodified. Keep JS; chart aggregation belongs to the `usageDb` lib
unit.
