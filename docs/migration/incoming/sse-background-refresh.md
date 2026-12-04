# sse-background-refresh — src/sse/services/backgroundTokenRefresh.js (partial)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/sse/services/backgroundTokenRefresh.js` — `selectConnectionsNeedingRefresh` portable; `runBackgroundTokenRefreshTick`, `startBackgroundTokenRefresh`, `stopBackgroundTokenRefresh` js_only | behavioral-spec — app-side request services | local | no (pending enable) | n/a — no crate yet | BLOCKED (port candidate, small) |

Notes: 184 LOC. `sse-services.md` flagged `selectConnectionsNeedingRefresh`
(:48-71, ~24 LOC) as pure-ish; confirmed:

- Filters connection array: `authType` normalized (`toLowerCase` +
  `_`→`` strip) must equal `"oauth"`, requires `refreshToken`,
  `getCredentialExpiryMs(conn)` non-null, and
  `expiresAtMs - nowMs < max(getRefreshLeadMs(conn.provider),
  BACKGROUND_REFRESH_LEAD_MS=30min)` (:9).
- `nowMs = Date.now()` default is injectable → recordable without pinned
  clock if callers pass explicit nowMs; generated cases may still hit the
  default (pin clock to be safe).
- Deps: `getCredentialExpiryMs` lives in
  `open-sse/services/oauthCredentialManager.js` (see
  `oauth-credential-manager.md` — port that first or port together);
  `getRefreshLeadMs` already Rust (`rust/token-refresh`).

js_only: `loadActiveConnections` (dynamic import → SQLite
`connectionsRepo`), `refreshOne` → `checkAndRefreshToken` (network),
`runBackgroundTokenRefreshTick` (:90, fail-open tick),
`start/stopBackgroundTokenRefresh` (:146/:172, `setInterval` + module
state).

Recommendation: small (~24 LOC) — fold into the oauth-credential-manager
crate or a `background-refresh` crate once `getCredentialExpiryMs` is
ported. Below the 100-LOC standalone threshold; not worth its own bridge.
