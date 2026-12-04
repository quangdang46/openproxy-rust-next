# api-shutdown — src/app/api/shutdown/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/shutdown/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 24-LOC route (`src/app/api/shutdown/route.js`). Sole export
`POST` (route.js:4): refuses in production
(`process.env.NODE_ENV === "production"` → 403, route.js:5-7), requires
`Authorization: Bearer ${process.env.SHUTDOWN_SECRET}` via
`headers()` from `next/headers` (route.js:9-14 — missing secret also
401s), returns a JSON response then schedules `process.exit(0)` after
500ms via `setTimeout` (route.js:16-20). Process/env/headers/timer —
js_only; nothing portable.

Distinct unit from `src/app/api/version/shutdown/` (already assessed
as `version-shutdown.md`, PARTIAL with a js_only crate). This top-level
`/api/shutdown` route is dev-only and unauthed-by-design beyond the
shared secret.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS —
dev-only shutdown hook.
