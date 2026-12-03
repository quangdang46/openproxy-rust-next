# v1-models — src/app/api/v1/models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/models/` (`buildModelsList`, `OPTIONS`, `GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: Largest unit (641 LOC, plan readiness 55/caution). `buildModelsList` (route.js:330, exported) orchestrates DB reads + ~12 live per-provider network resolvers + capability aggregation; `GET` (route.js:677) adds `getKeyAccessContext`/`filterModelsListForKey` + `Response.json`; `OPTIONS` (route.js:663) returns a bare `Response` (not JSON-bridgeable). All js_only. Pure-but-unexported helpers exist (`modelKind` route.js:189, `inferKindFromUnknownModelId` :197, `parseOpenAIStyleModels` :175, `comboMatchesKinds`/`providerMatchesKinds`/`comboSeatLimits`) — candidates for a future lib unit if this endpoint is ever migrated; recording is impossible anyway (`next/server` chain via imports).
