# api-pricing — src/app/api/pricing/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pricing/` (`GET`, `PATCH`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 133-LOC route (`src/app/api/pricing/route.js`). `GET`
(route.js:9) returns merged user+default pricing via `getPricing`
(`@/lib/localDb.js`). `PATCH` (route.js:27) validates the body is a
`provider → model → {input,output,cached,reasoning,cache_creation}`
nested object with non-negative numeric fields (`validFields` list,
route.js:57-71) then `updatePricing`. `DELETE` (route.js:91) resets
pricing scoped by `?provider`/`?model` query params via
`resetPricing`/`resetAllPricing`, then re-reads `getPricing`.

Also exports `GET_DEFAULTS` (route.js:123) calling
`getDefaultPricing` (`open-sse/providers/pricing.js`) — NOT a Next.js
HTTP verb, so it is never routed; dead export as far as the route
contract goes (worth noting for the port map: only GET/PATCH/DELETE
are reachable). All routed exports are DB-bound Next.js handlers —
js_only. The PATCH validation loop is pure-ish but embedded in the
handler, not exported.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: pricing
CRUD is dashboard+DB surface — keep JS.
