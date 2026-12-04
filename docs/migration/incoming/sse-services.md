# sse-services — src/sse/services/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/sse/services/` (46 exports; pure candidates noted, rest js_only) | behavioral-spec — app-side request services | local | no (pending enable) | n/a — no crate (mixed IO unit) | BLOCKED |

Notes: 7 files / ~1461 LOC, app-side service layer behind `src/sse/handlers/`.
Almost everything touches SQLite (`@/lib/localDb`, `src/lib/db/repos/*`),
upstream fetch, timers, or mutable module state → js_only:

- `auth.js` (372 LOC): `getProviderCredentials`, `markAccountUnavailable`,
  `clearAccountError`, `isValidApiKey` — DB reads/writes + credential
  refresh. Only `extractApiKey` (auth.js:350) is pure (header parse).
- `tokenRefresh.js` (354 LOC): thin re-export wrappers over
  `open-sse/services/tokenRefresh/*` (already ported — see
  `fix-token-refresh.md`, `token-refresh-providers.md`) plus
  `checkAndRefreshUpdateCredentials` DB writes and per-provider refresh
  network calls. Delegation, not portable logic.
- `systemoneRouter.js` (115 LOC): `resolveSmartChoice` — resolves provider
  credentials + calls `handleSystemoneCore` upstream; never throws by
  design. The pure decision helpers it uses
  (`extractPromptState`, `buildChoiceCriteria`, `parseSystemOneRouteAnswer`)
  live in `open-sse/services/systemoneRouter.js` (see `fix-systemone-router.md`).
- `antigravityQuota.js` (317 LOC): in-memory quota cache + upstream usage
  fetch. `getAntigravityModelFamily` (:55) and
  `getAntigravityModelQuota` (:75) look pure (model→family/quota lookup)
  but depend on module-private cache shape — candidate for a future
  pure-helper extraction, not bridge-recordable as-is.
- `model.js` (107 LOC): `parseModel` wraps `open-sse/services/model.js`
  `parseModelCore` (already ported) + local alias map; `resolveModelAlias`,
  `getModelInfo`, `getComboModels` all await `localDb`. Re-export glue.
- `keyAccess.js` (199 LOC): per-API-key allow-list enforcement — DB lookups
  (`getApiKeyByKey`, `getCombos`) + `getModelInfo`/`getComboModels`.
  `extractClientApiKey` (:48) is pure header parsing; the matching logic
  is embedded in async DB-bound functions.
- `backgroundTokenRefresh.js` (184 LOC): scheduler tick + `setInterval`.
  `selectConnectionsNeedingRefresh` (:48) is pure-ish (array filter +
  date math, `Date.now` injectable) — candidate for pure-helper port;
  tick/interval functions are timers+DB.

No existing `rust/` crate covers `src/sse/` (crate `rust/sse` is
`open-sse/utils/sse.js` — different unit). Nothing here is a clean
bridge-able unit: every file mixes IO with at most small pure helpers
that are not exported standalone. Recommend js_only marking; if the
orchestrator wants the pure helpers (`extractApiKey`,
`extractClientApiKey`, `selectConnectionsNeedingRefresh`,
`getAntigravityModelFamily/Quota`), extract them into a dedicated
pure-helper unit first.
