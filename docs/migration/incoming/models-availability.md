# models-availability — src/app/api/models/availability/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/availability/` (`GET`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 103-LOC route (`src/app/api/models/availability/route.js`).
`GET` (route.js:22) reads all provider connections via
`getProviderConnections` (`@/lib/localDb`) and flattens per-model
`modelLock_*` cooldowns plus `testStatus === "unavailable"` into a
`{models, unavailableCount}` payload. `POST` (route.js:66) clears a
cooldown: validates `{action:"clearCooldown", provider, model}`
(route.js:70), then `updateProviderConnection` nulls the lock key and —
when `testStatus` was `"unavailable"` — resets
`testStatus/lastError/lastErrorAt/backoffLevel` (route.js:77-93).

Module-private `getActiveModelLocks` (route.js:9-20) contains the only
pure-ish logic (`modelLock_` prefix filter, `"__all"` fallback,
`new Date(value).getTime() > Date.now()` expiry check) but is not
exported; the exports themselves are DB-bound Next.js handlers —
js_only. If the lock-scan logic is ever needed elsewhere it should be
extracted into a lib unit first.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node; `@/lib/localDb` import chain also unresolvable outside Next.
Scaffold not kept; no coverage faked. Orchestrator: dashboard
cooldown-visibility surface — keep JS unless the route layer moves.
