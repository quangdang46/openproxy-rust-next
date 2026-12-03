# api-proxy-pools — src/app/api/proxy-pools/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/` (`GET`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 73-LOC route
(`src/app/api/proxy-pools/route.js`). `GET` (route.js:45) parses
`request.url` searchParams (`isActive` via `toBoolean`,
`includeUsage`), calls `getProxyPools`/`getProviderConnections` and
optionally enriches pools with `boundConnectionCount`;
`POST` (route.js:68) validates via `normalizeProxyPoolInput` then
`createProxyPool`. All DB IO + NextResponse — js_only; nothing pure
is exported.

Module-private helpers `toBoolean` (route.js:5),
`normalizeProxyPoolInput` (route.js:12 — name/proxyUrl required,
defaults isActive=true/strictProxy=false/type="http") and
`buildUsageMap` (route.js:31) are not exported; the pure validation
shape could be extracted to a lib unit if the dashboard is ever
ported.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: keep JS.
