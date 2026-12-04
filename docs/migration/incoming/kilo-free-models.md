# kilo-free-models — src/app/api/providers/kilo/free-models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/kilo/free-models/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 55-LOC route
(`src/app/api/providers/kilo/free-models/route.js`). Sole export `GET`
(route.js:10) fetches `https://api.kilo.ai/api/gateway/models`
(`KILO_MODELS_URL`, route.js:3) with `AbortSignal.timeout(10000)`,
filters `m.isFree === true`, maps to
`{id,name,isFree:true,context_length}` (route.js:31-38), and serves
from module-level mutable cache `cachedModels`/`cacheTimestamp` with
1h TTL (route.js:6-8,14-16,40-41) — stale cache is still returned on
fetch failure with a `warning` field (route.js:46-48).

Live network + mutable module state + `Date.now()`/`AbortSignal` —
js_only by the brief's rules (timers, module state, IO all disqualify).
The filter/map projection is trivial and inline, not exported.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
