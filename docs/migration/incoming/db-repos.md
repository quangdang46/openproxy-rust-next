# db-repos — src/lib/db/repos/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/repos/` (11 files, 66 exports) | behavioral-spec — db area | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. Every repo file is async CRUD over the SQLite
adapter (`@/lib/db`) — prepared statements, row mapping, transactions.
All IO-bound; readiness 1 in the plan reflects this.

| File | Contents | Verdict |
|---|---|---|
| `aliasRepo.js` (68) | model-alias + custom-model CRUD | js_only |
| `apiKeysRepo.js` (89) | API-key CRUD incl. key hashing | js_only |
| `combosRepo.js` (73) | combo CRUD | js_only |
| `connectionsRepo.js` (333) | provider-connection CRUD (largest repo) | js_only |
| `disabledModelsRepo.js` (56) | disabled-model sets | js_only |
| `nodesRepo.js` (96) | provider-node CRUD | js_only |
| `pricingRepo.js` (108) | pricing get/update/reset | js_only |
| `proxyPoolsRepo.js` (103) | proxy-pool CRUD | js_only |
| `requestDetailsRepo.js` (224) | request-detail persistence; `sanitizeHeaders` is pure (exported via `__test__`, line 71) | js_only (DB); `sanitizeHeaders` portable candidate only |
| `settingsRepo.js` (145) | settings get/update; `mergeWithDefaults` is pure (line 79) | js_only (DB); `mergeWithDefaults` portable candidate only |
| `usageRepo.js` (815) | usage history/stats + `statsEmitter` global + `trackPendingRequest` in-memory counters | js_only (DB + mutable module state) |

Two pure helpers (`mergeWithDefaults`, `sanitizeHeaders`) could be
extracted into a tiny per-file crate if the orchestrator wants them;
they are small and already exercised indirectly. Otherwise the whole
`src/lib/db/` tree (`lib-db`, `db-helpers`, `db-migrations` crates exist
for the other sub-units) stays JS until a wholesale DB-layer decision.
