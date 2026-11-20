# 03 — Provider Behavior

Behavioral specification of the 9Router **provider system**: registry,
provider execution, authentication (API keys / cookies), OAuth
authorization flows, token refresh, credential persistence, and account
selection.

Reference clone: `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`
All `file:line` citations below are relative to that repo unless noted.
OpenProxy comparison cites `reference/openproxy` @
`0cc228248090350a37ebafbd33d25b46e9590bd9`.

## Files

| File | Scope |
|------|-------|
| `provider-registry.md` | Registry entry schema, build pipeline (`PROVIDERS` / `PROVIDER_MODELS` / `PROVIDER_OAUTH` / `PROVIDER_MEDIA`), model resolution, compatible provider nodes, aliases |
| `provider-inventory.md` | Inventory of all ~148 registered providers: category, auth type, OAuth presence, special executors |
| `authentication.md` | Credential model (`providerConnections`), API-key/cookie/access-token connection creation, inbound `/v1` API-key auth, dual-auth providers |
| `oauth-lifecycle.md` | `/api/oauth/[provider]/[action]` routes, PKCE/device-code/auth-code flows, per-provider OAuth modules, import/auto-import flows, local callback proxies |
| `token-refresh.md` | Proactive + reactive token refresh: dispatch table, per-provider refresh functions, merge/persist, dedup, background scheduler |
| `credential-persistence.md` | SQLite schema, repo CRUD, connection dedup rules, health/cooldown fields, model locks |
| `account-selection.md` | `getProviderCredentials` strategies (fill-first, round-robin sticky, pinning), cooldowns, fallback loop in `handleSingleModelChat`, error classification |

## Cross-cutting notes

- Credential storage in 9Router is **plaintext** inside the `providerConnections.data` JSON column (SQLite). OpenProxy encrypts credential fields (`src/db/crypto.rs`, `opxenc2:` AES-256-GCM) — an intentional divergence to preserve at the behavior level (same logical fields), not the storage format.
- Provider execution (`open-sse/executors/`) is covered here only where it intersects credentials/auth; request translation is `04-core-engine`.
- Combo routing and request-scoped fallback is `04-core-engine`; account-level selection/cooldown is this chapter.
- The OpenProxy Rust backend already implements much of this surface (`src/oauth/*`, `src/server/api/oauth.rs`, `src/oauth/token_refresh.rs`, `src/core/auth/credential_manager.rs`, `src/core/account_fallback/`). Comparisons are per-entry.

## Verification status summary

| Area | Status |
|------|--------|
| Registry build pipeline | VERIFIED |
| Provider inventory table | PARTIAL (authType extracted by grep; spot-verified) |
| Credential CRUD + dedup | VERIFIED |
| OAuth dispatch + per-provider flows | VERIFIED (28 OAuth provider modules read or grepped) |
| Token refresh dispatch + scheduler | VERIFIED |
| Account selection + cooldown | VERIFIED |
| Connection test (`testUtils.js`, 1047 lines) | PARTIAL (structure read, per-provider probes not exhaustively traced) |
| Usage/quota fetchers (`open-sse/services/usage/`) | UNKNOWN (out of scope this pass) |
| Cloud sync of connections | UNKNOWN (referenced in ARCHITECTURE.md, not traced) |
| MiniMax Code lease mode details | PARTIAL (`minimaxCodeLease.js` referenced, not fully read) |
| Kiro external IdP refresh | PARTIAL (`kiroExternalIdp.js` referenced, not fully read) |
| xAI OAuth service (`src/lib/oauth/services/xai.js`) | PARTIAL (endpoint discovery inlined copy read; service file not read) |
| `webIdentity.js` provider probes | PARTIAL |
| `providerNodes` compatible-provider runtime | PARTIAL |

## Unresolved questions (global)

1. Exact set of `authType` values written to `providerConnections` beyond
   `oauth`, `apikey`, `access_token`, `api_key`, `cookie`, `mcode-lease`
   (e.g. `access_token` vs `api_key` boundaries per provider).
2. Whether `PROVIDER_OAUTH` entries exist for providers whose registry file
   lacks a top-level `oauth:` block (e.g. `xai` has `transport.tokenUrl` but
   no `oauth` block — `PROVIDER_OAUTH["xai"]` appears absent; refresh relies
   on `src/lib/oauth/services/xai.js` instead).
3. Full semantics of `providerSpecificData` keys per provider (only a subset
   documented here).
4. Cloud-sync conflict resolution for rotating OAuth tokens
   (`updateProviderCredentials` "newer local tokens" path) — not traced.
5. `open-sse/services/usage/*` per-provider quota fetchers and their
   interaction with `rateLimitedUntil`/model locks.
6. Behavior of `/api/providers/validate` (694 lines) and `test-batch`.
7. Concurrency guarantees of `updateProviderConnection` under the SQLite
   adapter fallback chain (sql.js is single-connection; better-sqlite3
   synchronous) — transactions are used but adapter-level locking semantics
   unverified.
8. Headed-browser web-login requires `playwright-core` + system Chrome;
   OpenProxy (Rust) has no equivalent — feasibility of parity is an open
   product question.

## Spec template used

Each behavior entry records: Behavior ID, description, source location
(repo + file + symbol + lines), trigger, inputs, processing, outputs,
side effects, dependencies, error cases, edge cases, test evidence,
OpenProxy comparison, Rust migration requirements, verification status,
unresolved questions.
</content>
</invoke>
