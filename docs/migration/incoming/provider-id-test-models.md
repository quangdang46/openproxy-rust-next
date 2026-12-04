# provider-id-test-models — src/app/api/providers/[id]/test-models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/[id]/test-models/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 66-LOC route
(`src/app/api/providers/[id]/test-models/route.js`). Sole export
`POST` (route.js:13) resolves the connection by id via
`getProviderConnectionById` (`@/lib/localDb`, route.js:16), maps the
provider through `PROVIDER_ID_TO_ALIAS` and `getProviderModels`
(`open-sse/config/providerModels.js`, route.js:23-25), detects
OpenAI/Anthropic-compatible kinds
(`@/shared/constants/providers`, route.js:22), and for compatible
providers with an empty static list fetches
`http://127.0.0.1:${process.env.PORT || UPDATER_CONFIG.appPort}/api/providers/${id}/models`
(route.js:27-38) — a self-call into the same Next server. It then
sequentially warm-ups the first model via `pingModelByKind`
(`@/app/api/models/test/ping`, route.js:48) and `Promise.all`s the
rest (route.js:52-58), returning per-model ping results.

DB + env (`process.env.PORT`) + self-HTTP + Next params — js_only.
Nothing pure exported; the warm-up-then-parallel ordering
(route.js:44-49 comment documents the token-refresh race it avoids)
is behavioral but embedded.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: depends on
the sibling `/api/providers/[id]/models` route and the test-ping
helper — keep JS with the dashboard.
