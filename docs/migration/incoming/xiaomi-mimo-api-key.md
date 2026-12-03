# xiaomi-mimo-api-key — src/app/api/oauth/xiaomi-mimo/api-key/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/xiaomi-mimo/api-key/` (`POST` — js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO export) | PARTIAL |

Notes: Sole export `POST` (route.js:11) does `request.json()`, a `fetch` key-validation probe, and provider-connection DB dedup/create/update via `@/models` — IO throughout, correctly js_only. The pure-looking fragments (key trim/`sk-` prefix check, region normalization, dedup predicate, `providerSpecificData` assembly, `expiresAt` horizon) are inline in the handler with no exported pure function to port; a future real-API pass could extract `buildMimoConnectionPayload`-style helpers. Module unimportable under Node ESM (`next/server`). All other gate items pass.
