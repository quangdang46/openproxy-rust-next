# api-pxpipe-stats — src/app/api/pxpipe/stats/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/stats/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 12-LOC route
(`src/app/api/pxpipe/stats/route.js`). Single export `GET`
(route.js:6): parses `?limit=` from `request.url`, clamps with
`Math.min(Number(...) || 100, 500)`, calls `getPxpipeStats` from
`@/lib/pxpipe/events.js`, returns `NextResponse.json` — request/DB
IO, js_only; nothing pure is exported. (`export const dynamic =
"force-dynamic"` at route.js:4 is Next metadata, not an export.)

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: trivial stats
endpoint; keep JS.
