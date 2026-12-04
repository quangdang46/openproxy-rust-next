# oauth-credential-manager — open-sse/services/oauthCredentialManager.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/oauthCredentialManager.js` (9 of 11 exports portable; `withCredentialRefreshLock`, `refreshProviderCredentials` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | n/a — no crate yet | BLOCKED (port candidate) |

Notes: Assessment only (2025 pass over open-sse/services frontier). 156 LOC.
Strongest uncovered portable unit in `open-sse/services/` — flagged as a
"portable candidate" in `open-sse-services.md` but no crate exists.

Portable exports (~120 LOC, all JSON-in/JSON-out, `nowMs` injectable):

- `parseTimeMs` (:13, private) — number/ISO-string → epoch ms; `<1e12` ⇒ seconds.
- `toExpiresAt` (:23, private) — expiresIn seconds → ISO string.
- `getCredentialExpiryMs` (:28) — `expiresAt ?? tokenExpiresAt` → ms.
- `getCredentialLastRefreshMs` (:32) — lastRefreshAt/lastRefresh/psd.lastRefreshAt.
- `isCodexRefreshStale` (:40) — `!lastRefresh || nowMs-lastRefresh >= maxAge`.
- `shouldRefreshCredentials` (:45) — expiry-lead via `getRefreshLeadMs(provider)`
  (already ported: `rust/token-refresh`, tokenRefresh.js:72-73) +
  `PROVIDER_OAUTH[provider]?.maxRefreshAgeMs` stale check.
- `mergeProviderSpecificData` (:62) — shallow merge, non-object passthrough.
- `mergeRefreshedCredentials` (:70) — big pure merge (~50 LOC): field
  precedence (refreshed > current for idToken/refreshToken), `expiresIn`→
  `expiresAt` conversion, psd merge, `lastRefreshAt` stamping gated on
  `PROVIDER_OAUTH[provider]?.trackRefreshAt` or any credential field.
  Depends on `isUnrecoverableRefreshError` (already ported, tokenRefresh.js:68).
- `getRefreshLockKey` (:123, private) — provider:stableId key builder.

js_only: `withCredentialRefreshLock` (:134) — module-level `Map` promise
locks; `refreshProviderCredentials` (:149) — calls `refreshTokenByProvider`
(network) + lock.

External deps to resolve at bridge time: `PROVIDER_OAUTH` from
`../providers/index.js` (registry data — check whether a ported crate exposes
it; `oauth-providers.md`/`provider-registry*.md` fragments exist) and
`getRefreshLeadMs`/`isUnrecoverableRefreshError` (already Rust via
`rust/token-refresh`). `CODEX_MAX_REFRESH_AGE_MS` (:9) reads
`PROVIDER_OAUTH["codex"]?.maxRefreshAgeMs` at module load — becomes a
recorded constant or injected param.

Recommendation: prime extraction candidate — record the 7 pure exports,
js_only the 2 async ones. ~120 LOC portable.
