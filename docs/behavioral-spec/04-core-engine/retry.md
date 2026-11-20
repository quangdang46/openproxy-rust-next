# Retry Logic

Three distinct retry layers: (1) executor-level HTTP/network retries inside
`BaseExecutor.execute`; (2) token-refresh retry on 401/403 inside
`handleChatCore`; (3) combo-level transient-error waits and candidate
advancement (see fallback.md). Stream-level stall/first-chunk timeouts live
in the streaming spec (Part A) but constants are inventoried here.

Reference: 9Router @ `1855aa4`. Paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282`.

---

### RE-01 — Executor retry config (`DEFAULT_RETRY_CONFIG`, `RETRY_CONFIG`)

- **Description**: Per-status retry policy for upstream calls. Defaults:
  `429: {attempts:0}` (never retried at executor level — account fallback
  handles it), `502: {attempts:3, delayMs:3000}`, `503: {attempts:3,
  delayMs:2000}`, `504: {attempts:2, delayMs:3000}`. Providers override via
  `this.config.retry` merged over defaults. `resolveRetryEntry` accepts a
  bare number (attempts, default delay) or `{attempts, delayMs}`.
- **Source**: `open-sse/config/runtimeConfig.js` lines 120-143;
  `open-sse/executors/base.js` line 108 (`{...DEFAULT_RETRY_CONFIG,
  ...this.config.retry}`).
- **Trigger**: executor `execute` per URL attempt.
- **Inputs**: provider executor config `retry`.
- **Processing**: shallow merge — provider `retry` keys REPLACE whole status
  entries (not deep-merged per status).
- **Outputs**: effective retry table.
- **Side effects**: none.
- **Dependencies**: provider registry `config.retry` per executor.
- **Error cases**: unknown status → `attempts:0` → no retry.
- **Edge cases**: `delayMs` omitted → `RETRY_CONFIG.delayMs` = 2000.
- **Test evidence**: `tests/unit/base-executor-retry.test.js`.
- **OpenProxy comparison**: `src/core/config/runtime_config.rs` +
  `src/core/config/error_config.rs`; verify identical table and merge
  semantics.
- **Rust migration requirements**: same status→{attempts,delayMs} table;
  per-provider override merge.
- **Verification status**: VERIFIED.
- **Unresolved questions**: which providers declare `config.retry` overrides
  (registry configs not exhaustively inventoried).

### RE-02 — `BaseExecutor.execute`: URL fallback + per-status retry loop

- **Description**: For each `urlIndex` in `getBaseUrls()` (fallback URLs):
  build URL/headers/body → connect-timeout AbortController
  (`config.timeoutMs || FETCH_CONNECT_TIMEOUT_MS` = 60 s) merged with caller
  signal → `proxyAwareFetch` → on response, `tryRetry` by status (with
  optional `computeRetryDelay` hook that may return dynamic delay or veto
  with `false`) → else `shouldRetry` (429 → next URL) → return.
  Per-URL `retryAttemptsByUrl` counters; retries do `urlIndex--` + `continue`
  (same URL retried); 502 sets `forceFreshSocketByUrl` for next attempt;
  network exceptions map to status 502 retry config; connect-timeout
  AbortError converted to retryable network error; client abort rethrown.
- **Source**: `open-sse/executors/base.js`, `execute` 100-203; `shouldRetry`
  83-85; `buildUrl`/`buildHeaders` 30-76.
- **Trigger**: every executor dispatch (chatCore RT-05).
- **Inputs**: `{model, body, stream, credentials, signal, log,
  proxyOptions, providerOverrides, directFetch}`.
- **Processing**: as listed; `transformRequest`/`buildHeaders` overridable
  per provider; `providerOverrides.headers` merged last.
- **Outputs**: `{response, url, headers, transformedBody}` or throw.
- **Side effects**: network; `forceFreshSocket` flag into proxyOptions.
- **Dependencies**: `proxyAwareFetch`, `runtimeConfig` timeouts,
  `shouldRefreshCredentials` (imported, used by `needsRefresh`).
- **Error cases**: all URLs fail → throw `lastError || Error("All N URLs
  failed with status X")`; non-timeout AbortError propagates.
- **Edge cases**: `retryAttemptsByUrl` counts PER URL — moving to next URL
  resets attempt budget; `urlIndex--` after increment means retry loop is
  `for` with manual rewind; subclass `computeRetryDelay(response, attempt,
  delayMs)` can veto (return false) or override delay (return ms).
- **Test evidence**: `tests/unit/base-executor-retry.test.js`,
  `tests/unit/antigravity-retry-hook.test.js`,
  `tests/unit/opencode-overload-retry.test.js`.
- **OpenProxy comparison**: `src/core/executor/default.rs` + trait in
  `src/core/executor/mod.rs` — verify per-URL attempt counters, fresh-socket
  flag, `computeRetryDelay` hook equivalent.
- **Rust migration requirements**: replicate retry-then-URL-fallback order
  (status retry BEFORE url fallback via shouldRetry); AbortSignal merging;
  connect vs read timeout distinction.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RE-03 — Connect timeout & keep-alive/fresh-socket machinery

- **Description**: `FETCH_CONNECT_TIMEOUT_MS` (env
  `FETCH_CONNECT_TIMEOUT_MS`, default 60 000) bounds time-to-response-headers
  via AbortController. Keep-alive sockets capped at
  `FETCH_KEEPALIVE_TIMEOUT_MS` (default 4 s, env-configurable) so upstream
  idle windows don't hold dead sockets. `isFreshSocketReplayEnabled`
  (`FETCH_FRESH_RETRY`, default on) enables transport-level replay of
  STALE_SOCKET errors (`UND_ERR_SOCKET`, `ECONNRESET`, `EPIPE`,
  `UND_ERR_HEADERS_TIMEOUT`, "other side closed", "socket hang up") —
  excluding DNS/connect/TLS errors and bare "fetch failed" (request may
  already be billed upstream).
- **Source**: `open-sse/config/runtimeConfig.js` lines 63-71, 74-76,
  78-109; used in `base.js` 137-141 and `utils/proxyFetch.js` (patches
  global fetch — internals not fully read).
- **Trigger**: every executor fetch; proxyFetch intercepts all fetches.
- **Inputs**: env vars; error codes/messages.
- **Processing**: keepAliveTimeout/MaxTimeout clamped; stale-socket
  classifier; fresh-socket replay decision.
- **Outputs**: fetch options/timeouts; replay or propagate.
- **Side effects**: global fetch patch (process-wide).
- **Dependencies**: `proxyFetch.js`, undici.
- **Error cases**: connect timeout → `AbortError` "fetch connect timeout" →
  mapped to 502 retry (base.js:181-192).
- **Edge cases**: `FRESH_RETRY_KEEPALIVE_TIMEOUT_MS = 1` used for retried
  requests; exclusion list prevents double-billing replay.
- **Test evidence**: stale-socket tests likely under `tests/unit`
  (search `fresh`/`socket`/`keepalive`).
- **OpenProxy comparison**: `src/core/executor/client_pool.rs`,
  reqwest client config — verify timeout defaults and whether fresh-socket
  replay exists.
- **Rust migration requirements**: connect-timeout separate from total;
  keep-alive ~4 s; stale-socket classifier + single replay; env overrides.
- **Verification status**: VERIFIED (config + base.js usage);
  proxyFetch internals PARTIAL.
- **Unresolved questions**: exact replay count/conditions inside
  `proxyFetch.js` (not read).

### RE-04 — Token-refresh retry on 401/403 (chatCore)

- **Description**: Upstream 401/403 (non-noAuth executor) →
  `refreshWithRetry(refreshFn, 3)` where refreshFn calls
  `executor.refreshCredentials` and copies a rotated `refreshToken` back
  onto `credentials` between attempts; linear backoff `attempt*1000` ms
  (attempts 2,3 wait 1 s/2 s); on success `Object.assign(credentials,
  newCredentials)` + `onCredentialsRefreshed` persist + ONE re-execute with
  identical translated body. Any failure keeps the original error response.
- **Source**: `open-sse/handlers/chatCore.js` 443-489;
  `open-sse/services/tokenRefresh.js` `refreshWithRetry` 266-284.
- **Trigger**: `providerResponse.status ∈ {401,403}` &&
  `!executor.noAuth`.
- **Inputs**: credentials, executor, log, callbacks.
- **Processing**: see description; `newCredentials?.accessToken ||
  copilotToken` required to proceed.
- **Outputs**: possibly new `providerResponse`/`providerUrl`/
  `providerResponseFormat`.
- **Side effects**: credential persistence via callback; log lines.
- **Dependencies**: executor `refreshCredentials`,
  `oauthCredentialManager.js`.
- **Error cases**: refresh null/throw → warn + fallthrough; retry execute
  throw → warn + keep original response.
- **Edge cases**: only ONE re-execute; 429 never triggers refresh; refresh
  token rotation mutation is REQUIRED for correctness (comment cites xAI
  invalid_grant bug).
- **Test evidence**: `tests/unit/background-token-refresh.test.js`,
  `tests/unit/xai-oauth-service.test.js` (known timeout), codex RT tests.
- **OpenProxy comparison**: `src/core/auth/credential_manager.rs`,
  executor refresh paths — verify attempt count/backoff and RT rotation.
- **Rust migration requirements**: 3 attempts, delays 0/1 s/2 s, RT copy
  semantics, single re-execute, persistence callback.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RE-05 — Combo-level transient wait (cross-reference)

- **Description**: Inside `handleComboChat`, fallbackable 502/503/504 with
  cooldown `0 < c <= 5000` ms sleeps `c` before next candidate (gives
  overloaded provider recovery chance). See fallback.md FB-09.
- **Source**: `open-sse/services/combo.js` 602-609.
- **Trigger**: transient upstream error in combo loop.
- **Inputs**: cooldownMs, status.
- **Processing**: `setTimeout` sleep.
- **Outputs**: delayed candidate advance.
- **Side effects**: added latency.
- **Dependencies**: `checkFallbackError` cooldown output.
- **Error cases**: n/a.
- **Edge cases**: boundary `<= 5000` inclusive.
- **Test evidence**: combo 503 failover tests.
- **OpenProxy comparison**: `execute_combo_strategy` — verify equivalent.
- **Rust migration requirements**: same gate.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RE-06 — Stream stall & first-chunk timeouts

- **Description**: `STREAM_FIRST_CHUNK_TIMEOUT_MS` (env, default 200 000)
  bounds time-to-first-token; `STREAM_STALL_TIMEOUT_MS` (env, default
  360 000) bounds inter-chunk stalls once streaming. Enforced inside
  `createStreamController`/stream handlers (Part A scope); constants live in
  `runtimeConfig.js`.
- **Source**: `open-sse/config/runtimeConfig.js` 51-56;
  `open-sse/utils/streamHandler.js`, `streamHelpers.js` (watchdog —
  referenced, not fully read).
- **Trigger**: streaming responses.
- **Inputs**: env vars.
- **Processing**: timer-based abort → error path.
- **Outputs**: aborted stream/error event.
- **Side effects**: request cancellation.
- **Dependencies**: stream controller.
- **Error cases**: timeout → stream error (exact client-visible shape in
  streaming-sse.md).
- **Edge cases**: env override validation `n > 0` else default.
- **Test evidence**: stream stall tests under `tests/unit` (search
  `stall`/`first-chunk`).
- **OpenProxy comparison**: streaming module — verify same defaults.
- **Rust migration requirements**: same env names/defaults; enforcement
  point in stream pipeline.
- **Verification status**: PARTIAL (constants verified; enforcement code in
  Part A files not re-read here).
- **Unresolved questions**: exact error emitted on stall/first-chunk timeout.

### RE-07 — `checkAndRefreshToken` proactive refresh (account loop)

- **Description**: Before dispatch, `checkAndRefreshToken(provider,
  credentials)` proactively refreshes near-expiry tokens (buffer
  `TOKEN_EXPIRY_BUFFER_MS`/`BUFFER_MS`), fetches `projectId` for
  antigravity/gemini-cli post-refresh (non-blocking), and is wrapped by the
  app-side `src/sse/services/tokenRefresh.js` logger shim.
- **Source**: `src/sse/services/tokenRefresh.js` line 229 export + wrapper
  ~229; `open-sse/services/tokenRefresh.js` (refresh dispatch,
  `shouldRefreshCredentials` in `oauthCredentialManager.js:45`);
  `isTokenExpiringSoon` `chatCore.js:541-544` (5-min buffer).
- **Trigger**: every account attempt before `handleChatCore`.
- **Inputs**: provider, credentials.
- **Processing**: needsRefresh check → provider refresh → returns updated
  credentials (or original).
- **Outputs**: credentials (possibly refreshed).
- **Side effects**: token endpoint calls; possible DB update inside
  (verify — `updateProviderCredentials` called by caller via
  `onCredentialsRefreshed` only on chatCore path; proactive path persistence
  not fully traced).
- **Dependencies**: `open-sse/services/tokenRefresh.js`,
  `oauthCredentialManager.js`, `projectId.js`.
- **Error cases**: refresh failure → returns credentials as-is? (PARTIAL).
- **Edge cases**: `needsProjectId` providers antigravity/gemini-cli.
- **Test evidence**: `tests/unit/background-token-refresh.test.js`.
- **OpenProxy comparison**: `src/core/auth/credential_manager.rs`.
- **Rust migration requirements**: same expiry buffer and refresh dispatch.
- **Verification status**: PARTIAL (signature + call site verified; internal
  refresh matrix not fully read).
- **Unresolved questions**: exact per-provider refresh table and failure
  semantics; whether proactive refresh persists to DB.

### RE-08 — What is NOT retried (negative space)

- **Description**: Explicit non-retry cases observed: executor-level 429
  (`attempts:0`), 401/403 handled by refresh path not status-retry,
  request-scoped 4xx in combos (no cooldown, but DO advance to next
  candidate), client AbortError propagates (499), `computeRetryDelay`
  returning `false` vetoes a scheduled retry, stale-socket replay excludes
  "fetch failed"/DNS/TLS to avoid double-billing.
- **Source**: citations across RE-01..RE-05 + `accountFallback.js:69-71`.
- **Trigger**: n/a (inventory).
- **Inputs/Processing/Outputs/Side effects**: n/a.
- **Dependencies**: n/a.
- **Error cases**: n/a.
- **Edge cases**: n/a.
- **Test evidence**: `tests/unit/account-fallback-4xx.test.js`,
  `combo-request-scoped-fallback.test.js`.
- **OpenProxy comparison**: verify Rust does not retry 429 at transport
  level either.
- **Rust migration requirements**: encode these exclusions explicitly.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether `shouldRetry`'s 429→next-URL rule ever
  fires given `tryRetry` runs first with attempts:0 — effectively dead for
  default config but reachable if a provider sets `retry["429"].attempts>0`
  or relies on URL fallback? NOTE: `shouldRetry` returns true for 429 when
  `urlIndex+1 < fallbackCount` → 429 DOES advance to next base URL even
  with attempts:0 (tryRetry fails, then shouldRetry checked). Correction:
  RE-02 ordering means 429 skips same-URL retries but still tries next URL.
- **Unresolved questions**: confirm provider configs that set multiple
  baseUrls rely on this.
