# provider-nodes-validate — src/app/api/provider-nodes/validate/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/provider-nodes/validate/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 212-LOC route
(`src/app/api/provider-nodes/validate/route.js`). Sole export `POST`
(route.js:55) validates a `{baseUrl, apiKey, type, modelId}` payload:
URL-format check (module-private `isValidUrl`, route.js:16-23), SSRF
guard `assertPublicUrl` skipped for local requests
(`@/shared/utils/ssrfGuard.js` + `isLocalRequest` from
`@/dashboardGuard`, route.js:70-76), then per-type probes with
`fetchWithTimeout` (10s `Promise.race`, route.js:6-13):
`custom-embedding` → POST `/embeddings` `{model,input:"ping"}` +
embedding-dims extraction (79-106); `anthropic-compatible` → GET
`/models` with `x-api-key`+`anthropic-version` headers, `/messages`
suffix strip, chat/completions fallback when `modelId` given
(109-159); default OpenAI-compatible → GET `/models`, chat fallback
(161-198). Module-private error mappers `getErrorMessage`/
`getModelsErrorMessage`/`getChatErrorMessage` (route.js:26-52) map
errno codes and HTTP statuses to user strings.

All exports js_only: `request.json()`, live `fetch` probes, SSRF/local
request classification, `NextResponse`. The error-message tables are
the only pure-ish logic and are module-private — extract first if ever
needed.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: live-network
validation surface — keep JS (same recommendation as
providers/validate).
