# Account Selection

How 9Router picks which provider "connection" (account/credential) serves a
request: filtering by locks/exclusions/quota, strategy-based choice
(fill-first / round-robin / pinned), credential assembly, and lock lifecycle.

Reference: 9Router @ `1855aa4`. Paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282`
(`src/core/account_fallback/mod.rs`, `src/db`).

---

### AS-01 — `getProviderCredentials`: entry, mutex, provider-id resolution

- **Description**: Central account picker. Serializes selection through a
  module-level promise mutex (`selectionMutex`) to prevent races, resolves the
  provider alias via `resolveProviderId` (the `src/shared/constants/providers.js`
  layer — distinct from model.js's `resolveProviderAlias`), then either
  synthesizes a virtual `noauth` connection for free no-auth providers or loads
  active connections from the DB.
- **Source**: `src/sse/services/auth.js`, `getProviderCredentials`, lines
  28-80; mutex at 9-10, 36-41; `FREE_PROVIDERS` check 47-72.
- **Trigger**: every account attempt in `handleSingleModelChat`
  (`chat.js:280`) and smart-router credential fetch
  (`src/sse/services/systemoneRouter.js:59`).
- **Inputs**: `provider`, `excludeConnectionIds` (Set|string|null), `model`,
  `options {preferredConnectionId, requestedModel}`.
- **Processing**: normalize exclude set → acquire mutex →
  `resolveProviderId(provider)` → noAuth branch → `getProviderConnections
  {provider: providerId, isActive:true}` → empty → `null`.
- **Outputs**: credentials object (see AS-07) | `null` | `{allRateLimited,
  retryAfter, retryAfterHuman, lastError, lastErrorCode}`.
- **Side effects**: mutex acquire/release; DB reads; for round-robin,
  `updateProviderConnection` writes `lastUsedAt`/`consecutiveUseCount`
  (176-195) INSIDE the mutex.
- **Dependencies**: `@/lib/localDb`, `open-sse/services/accountFallback.js`,
  `src/shared/constants/providers.js`, `src/lib/network/connectionProxy.js`,
  `antigravityQuota.js`.
- **Error cases**: no connections → warn + `null`.
- **Edge cases**: `excludeConnectionIds` may be a single string or Set;
  `requestedModel` may differ from `model` (context-marker display name) and
  is what codex `enabledModels` filtering uses (line 91).
- **Test evidence**: `tests/unit/*account*`, `tests/unit/model-select-*.test.js`.
- **OpenProxy comparison**: `src/core/account_fallback/mod.rs`
  `AccountRegistry::acquire_slot` (line 96) and selection functions; verify a
  single-flight/mutex equivalent exists (Rust `Mutex`/`Semaphore`).
- **Rust migration requirements**: serialize selection per provider (or
  globally — JS uses ONE global mutex); preserve exclude-set semantics.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### AS-02 — Free no-auth provider virtual connection

- **Description**: Providers flagged `FREE_PROVIDERS[id].noAuth` get a
  synthetic connection `{id:"noauth", accessToken:"public",
  connectionName:"Public"}` without any DB row. Proxy pool selection honors
  `settings.providerStrategies[id]` (`rotateStrategy`, `proxyPoolId`) and
  active proxy pools.
- **Source**: `src/sse/services/auth.js` lines 47-72;
  `src/shared/constants/providers.js:47` (`FREE_PROVIDERS = byCategory("free")`);
  `src/lib/network/connectionProxy.js` `pickProxyPoolId`,
  `resolveConnectionProxyConfig`.
- **Trigger**: provider id resolves into `FREE_PROVIDERS` with `noAuth`.
- **Inputs**: provider id; settings `providerStrategies`; proxy pools.
- **Processing**: read strategy override → optional pool rotation pick →
  resolve proxy config → return fixed-shape credentials.
- **Outputs**: credentials object with `providerSpecificData` proxy fields.
- **Side effects**: DB reads (settings, pools); no writes.
- **Dependencies**: `FREE_PROVIDERS` category table, `connectionProxy.js`.
- **Error cases**: none specific; `connectionId "noauth"` later short-circuits
  `markAccountUnavailable`/`clearAccountError` (`auth.js:248,307`).
- **Edge cases**: `strategy === "none"` → `pickedId` stays the override's
  `proxyPoolId` or null.
- **Test evidence**: `tests/unit/model-select-noauth-search.test.js`,
  free-provider tests.
- **OpenProxy comparison**: check `src/core` free-provider handling
  (`mimo_free.rs`, `ollama.rs`, executor `noAuth` flags) — PARTIAL.
- **Rust migration requirements**: same virtual credential shape; honor
  per-provider proxy strategy.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact `FREE_PROVIDERS` membership at pinned commit
  (generated via `byCategory("free")`).

### AS-03 — Connection filtering: exclusions, model locks, enabledModels, Antigravity quota

- **Description**: From active connections, drop: (a) ids in the exclude set
  (accounts already failed this request), (b) connections whose
  `modelLock_<model>` (or `modelLock___all`) expiry is in the future,
  (c) for provider `codex`, connections whose
  `providerSpecificData.enabledModels` non-empty array does not include
  `requestedModel`, (d) for `antigravity`, connections whose live-quota cache
  shows `remainingPercentage <= 0` with `resetAt` in the future.
- **Source**: `src/sse/services/auth.js` lines 86-103;
  `isModelLockActive`/`getModelLockKey` in
  `open-sse/services/accountFallback.js` 131-150;
  `getAntigravityQuotaCache`/`getAntigravityModelQuota` in
  `src/sse/services/antigravityQuota.js` 75,197.
- **Trigger**: every `getProviderCredentials` call with a model.
- **Inputs**: connection rows; exclude set; model; quota cache (RAM only).
- **Processing**: single `filter` pass; model-lock check reads flat fields
  `modelLock_${model}` falling back to `modelLock___all`.
- **Outputs**: `availableConnections` subset.
- **Side effects**: none (read-only; quota cache populated elsewhere).
- **Dependencies**: `accountFallback.js`, `antigravityQuota.js`, DB rows.
- **Error cases**: n/a.
- **Edge cases**: `enabledModels` check ONLY for codex; empty array = all
  models allowed; Antigravity check needs both quota entry AND future resetAt.
- **Test evidence**: `tests/unit/antigravity-quota-routing.test.js`,
  `tests/unit/kiro-model-slots.test.js` (model-slot filtering analog),
  `tests/unit/codex-*` tests.
- **OpenProxy comparison**: `filter_available_accounts`
  (`src/core/account_fallback/mod.rs:663`), `is_model_lock_active` (:573),
  `get_locked_account` (:359) — verify codex `enabledModels` and Antigravity
  quota-cache equivalents exist.
- **Rust migration requirements**: per-model lock keys incl. `__all`
  fallback; codex-only enabledModels gate; RAM quota cache semantics.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether other providers have equivalent
  per-connection model allowlists (only codex observed).

### AS-04 — All-accounts-unavailable response (`allRateLimited`)

- **Description**: When filtering leaves zero candidates, compute the earliest
  future lock/quota expiry across connections (persistent `modelLock_*` fields
  plus Antigravity quota `resetAt`s), and if any exists return
  `{allRateLimited:true, retryAfter, retryAfterHuman, lastError,
  lastErrorCode}`; otherwise return `null`.
- **Source**: `src/sse/services/auth.js` lines 115-141;
  `getEarliestModelLockUntil`/`formatRetryAfter` in
  `open-sse/services/accountFallback.js` 115-128, 156-167.
- **Trigger**: `availableConnections.length === 0`.
- **Inputs**: filtered-out connections, model, quota cache.
- **Processing**: gather `getEarliestModelLockUntil` per locked conn +
  Antigravity quota resetAts → ISO sort → first.
- **Outputs**: sentinel object consumed by `chat.js:283-289` → 503
  `unavailableResponse` with retry hints.
- **Side effects**: none.
- **Dependencies**: `formatRetryAfter` ("reset after 2h 5m 3s" format).
- **Error cases**: n/a.
- **Edge cases**: locks already expired are ignored (`t <= now` skipped).
- **Test evidence**: `tests/unit/github-monthly-usage-lock.test.js`,
  `tests/unit/quota-*` tests.
- **OpenProxy comparison**: `get_earliest_rate_limited_until`
  (`account_fallback/mod.rs:724`), `account_degraded_until` (:629) — verify
  the allRateLimited sentinel shape reaches the HTTP layer identically.
- **Rust migration requirements**: same earliest-expiry computation incl.
  quota-cache sources; same human-readable format.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### AS-05 — Strategy resolution & account choice

- **Description**: `strategy = providerOverride.fallbackStrategy ||
  settings.fallbackStrategy || "fill-first"` (`providerStrategies[providerId]`
  overrides global). Three paths:
  - `preferredConnectionId` option → pin if present in available set.
  - `"round-robin"` → sticky-limit logic on `lastUsedAt` +
    `consecutiveUseCount` (default sticky limit
    `providerOverride.stickyRoundRobinLimit || settings.stickyRoundRobinLimit
    || 3`): if the most-recently-used account has `lastUsedAt` set and count <
    limit, keep it (increment count, update `lastUsedAt`); else pick the
    OLDEST `lastUsedAt` (never-used first, tiebreak `priority||999`) and reset
    count to 1.
  - default (anything else, incl. `"fill-first"`) → `availableConnections[0]`
    (already priority-sorted by `getProviderConnections`).
- **Source**: `src/sse/services/auth.js` lines 143-200;
  `getProviderConnections` sort `src/lib/db/repos/connectionsRepo.js:101`
  (`priority || 999` asc); `reorderInTx` 117-133 normalizes priorities to
  contiguous 1..N on delete/reorder only.
- **Trigger**: `availableConnections.length > 0`.
- **Inputs**: settings, provider override, connection rows
  (`priority`, `lastUsedAt`, `consecutiveUseCount`).
- **Processing**: as listed; round-robin writes happen under the mutex.
- **Outputs**: single `connection` row.
- **Side effects**: `updateProviderConnection` for round-robin (lastUsedAt,
  consecutiveUseCount).
- **Dependencies**: settingsRepo, connectionsRepo.
- **Error cases**: n/a.
- **Edge cases**: `byRecency` sort: both `lastUsedAt` null → priority asc;
  null sorts AFTER set values in recency sort but BEFORE in oldest sort
  (never-used preferred when rotating). `currentCount` uses
  `consecutiveUseCount || 0`; staying requires `current.lastUsedAt` truthy.
- **Test evidence**: `tests/unit/*round-robin*`, account-selection tests;
  OpenProxy `select_with_sticky_limit` parity comments.
- **OpenProxy comparison**: `AccountRegistry::select_account_by_strategy`
  (:194), `select_with_sticky_limit` (:207), `StrategyType` (:428),
  `ProviderStrategySettings` (:467) — OpenProxy adds strategies beyond
  fill-first/round-robin (check enum variants); verify sticky-limit default 3.
- **Rust migration requirements**: exact sort comparators (null handling
  differs between the two sorts!); sticky counter persistence; per-provider
  override precedence.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full `StrategyType` enum in OpenProxy vs JS's
  effective {fill-first, round-robin} + whatever settings accept
  (`fallbackStrategy` values not enumerated in JS — any non-"round-robin"
  string falls to fill-first).

### AS-06 — Credential assembly & proxy resolution

- **Description**: The chosen connection is flattened into a credentials
  object: auth fields (`authType`, `apiKey`, `accessToken`, `refreshToken`,
  `idToken`, `expiresAt`, `expiresIn`, `lastRefreshAt`, `projectId`),
  `copilotToken` from providerSpecificData, merged `providerSpecificData`
  with resolved proxy fields (`connectionProxyEnabled/Url/NoProxy/PoolId`,
  `vercelRelayUrl`, `strictProxy`), `connectionId`, `testStatus`,
  `lastError`, and the raw `_connection` for later lock clearing.
- **Source**: `src/sse/services/auth.js` lines 202-231;
  `resolveConnectionProxyConfig` from `src/lib/network/connectionProxy.js`.
- **Trigger**: after account choice.
- **Inputs**: connection row.
- **Processing**: spread `providerSpecificData` then overlay resolved proxy
  config (proxy fields win).
- **Outputs**: credentials object consumed by `checkAndRefreshToken` and
  `handleChatCore`.
- **Side effects**: none.
- **Dependencies**: `connectionProxy.js`.
- **Error cases**: n/a.
- **Edge cases**: `_connection` is internal — must not leak upstream;
  `strictProxy` prevents silent direct fallback (proxyFetch honors it).
- **Test evidence**: proxy-related tests under `tests/unit`.
- **OpenProxy comparison**: credential struct in `src/types` +
  `src/core/auth/credential_manager.rs`.
- **Rust migration requirements**: identical field set incl. `_connection`
  equivalent for `clearAccountError`; proxy resolution parity.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### AS-07 — `markAccountUnavailable`: persisting model locks

- **Description**: On upstream failure, decides cooldown via precedence:
  (1) GitHub 402 + "you've reached your additional usage limit for your plan"
  → lock `modelLock___all` (account-wide, `githubResetAtMs` = next UTC month
  1st, `backoffLevel` reset 0); (2) provider-supplied `resetsAtMs` in future →
  cooldown = `resetsAtMs - now`, capped at `MAX_RATE_LIMIT_COOLDOWN_MS`
  (30 min) EXCEPT antigravity which uses the exact value; `backoffLevel`=0;
  (3) otherwise `checkFallbackError(status, errorText, backoffLevel,
  providerId)`. If `shouldFallback` false → `{shouldFallback:false}` no
  write. Else writes `modelLock_<model>` (or `__all` for github) expiry ISO,
  `testStatus:"unavailable"`, `lastError` (first 200 chars), `errorCode`,
  `lastErrorAt`, `backoffLevel`.
- **Source**: `src/sse/services/auth.js`, `markAccountUnavailable` 247-295;
  `githubMonthlyResetMs` 14-19; lock builders in
  `open-sse/services/accountFallback.js` 172-186.
- **Trigger**: `handleSingleModelChat` failure path (chat.js:377), and other
  callers (usage route refresh failures, tests).
- **Inputs**: `connectionId`, `status`, `errorText`, `provider`, `model`,
  `resetsAtMs`.
- **Processing**: as listed; `resolveProviderId(provider)` normalizes for
  rule matching; lock key = `modelLock_${model}` or `modelLock___all` when
  model null (github path passes `null` model → `__all`).
- **Outputs**: `{shouldFallback, cooldownMs}`.
- **Side effects**: `updateProviderConnection` write; console.error line
  `❌ provider [status]: reason`.
- **Dependencies**: `checkFallbackError`, `buildModelLockUpdate`,
  `getProviderConnections`, `updateProviderConnection`, `resolveProviderId`.
- **Error cases**: `!connectionId || "noauth"` → immediate
  `{shouldFallback:false, cooldownMs:0}`.
- **Edge cases**: `resetsAtMs` equal/past → falls to rule engine; antigravity
  exact resetAt NOT capped; github path ignores `resetsAtMs` precedence?
  (github check runs FIRST — yes, precedence 1).
- **Test evidence**: `tests/unit/github-monthly-usage-lock.test.js`,
  `tests/unit/account-fallback-4xx.test.js`, codex resets_at tests.
- **OpenProxy comparison**: `apply_error_state` (:759),
  `build_model_lock_update` (:788), `github_monthly_reset_ms` (:530),
  `lock_model` (:313) — verify precedence order and 30-min cap exception.
- **Rust migration requirements**: identical precedence; `__all` vs per-model
  key; `testStatus`/`lastError`/`errorCode`/`backoffLevel` field updates.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### AS-08 — `clearAccountError`: success path

- **Description**: On request success (`onRequestSuccess` callback), clears
  `modelLock_<succeededModel>` and `modelLock___all`, plus any expired
  `modelLock_*` keys; if NO active locks remain, also resets `testStatus:
  "active"`, `lastError`, `errorCode`, `lastErrorAt`, `backoffLevel:0`.
  Early-returns when connection is clean or `"noauth"`.
- **Source**: `src/sse/services/auth.js`, `clearAccountError` 306-345;
  called from `chat.js:353-357` `onRequestSuccess`.
- **Trigger**: `handleChatCore` success (`onRequestSuccess` invoked by
  response handlers on completion — verify exact call site in
  `chatCore/streamingHandler.js`/`nonStreamingHandler.js`).
- **Inputs**: `connectionId`, credentials/`_connection`, succeeded `model`.
- **Processing**: compute `keysToClear` (succeeded model + `__all` + expired);
  `remainingActiveLocks` check gates full error-state reset.
- **Outputs**: `updateProviderConnection` write (or none).
- **Side effects**: DB write.
- **Dependencies**: `updateProviderConnection`.
- **Error cases**: n/a.
- **Edge cases**: succeeded model clears BOTH its own lock and `__all`
  (account-level); other active locks keep `testStatus`/`lastError` intact.
- **Test evidence**: `tests/unit/fetch-success-clears-account.test.js`.
- **OpenProxy comparison**: `reset_account_state` (:747),
  `build_clear_model_locks_update` (:830), `reset_health_state_on_activation`
  (:807).
- **Rust migration requirements**: same key-selection rules; conditional
  full-reset only when no active locks remain.
- **Verification status**: VERIFIED (mechanism); exact `onRequestSuccess`
  invocation timing PARTIAL (inside stream completion handlers — see
  streaming-sse.md Part A).
- **Unresolved questions**: confirm `onRequestSuccess` fires once per
  successful response, not per chunk.

### AS-09 — Account state helpers (read paths)

- **Description**: Supporting pure helpers: `isAccountUnavailable`
  (legacy `rateLimitedUntil` field check), `getUnavailableUntil`,
  `getEarliestRateLimitedUntil`, `filterAvailableAccounts` (exclude +
  rateLimitedUntil), `resetAccountState`, `applyErrorState` (in-memory
  variant of markAccountUnavailable using `checkFallbackError`),
  `isModelLockActive`, `getEarliestModelLockUntil`,
  `buildClearModelLocksUpdate`.
- **Source**: `open-sse/services/accountFallback.js` lines 9-240
  (whole file).
- **Trigger**: various — `filterAvailableAccounts`/`applyErrorState` appear
  to be library/legacy paths; the live path uses `modelLock_*` +
  `markAccountUnavailable` (PARTIAL — which callers still use the
  `rateLimitedUntil` fields was not fully traced).
- **Inputs**: account/connection objects.
- **Processing**: date comparisons vs `Date.now()`.
- **Outputs**: booleans/objects per function.
- **Side effects**: none (pure).
- **Dependencies**: `errorConfig.js` constants.
- **Error cases**: malformed dates → `new Date(...).getTime()` NaN →
  comparisons false (treated as available).
- **Edge cases**: `rateLimitedUntil` and `modelLock_*` are TWO coexisting
  lock mechanisms; DB path uses modelLock.
- **Test evidence**: `tests/unit/account-fallback-4xx.test.js`.
- **OpenProxy comparison**: `is_account_unavailable` (:612),
  `is_account_degraded` (:623), `filter_available_accounts` (:663),
  `calculate_account_health` (:703) — OpenProxy has a "degraded" tier not
  obviously present in JS (verify).
- **Rust migration requirements**: port both lock representations or
  consciously drop the legacy `rateLimitedUntil` path if unused (mark
  INTENTIONAL_CHANGE with evidence).
- **Verification status**: PARTIAL (helpers verified; live usage of legacy
  fields unconfirmed).
- **Unresolved questions**: do any live code paths still read/write
  `rateLimitedUntil`/`backoffLevel` outside `applyErrorState` (which itself
  may be dead code)? `backoffLevel` IS persisted by markAccountUnavailable.
