# Routing — Request Orchestration & Dispatch

How a chat request flows from `handleChat` through model/combo resolution,
account selection, `handleChatCore` translation, executor dispatch, and the
401/403 refresh-retry — plus the modality cores that share the same engine.

Reference: 9Router @ `1855aa4`. Paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282` (`src/core/chat`,
`src/core/executor`, `src/server`).

---

### RT-01 — `handleChat` entry: parse, auth gate, model gate, key access, bypass

- **Description**: Top-level chat handler. Parses JSON body, builds
  `clientRawRequest`, strips the `[1m]`-style context marker, resolves session
  identity, enforces `settings.requireApiKey`, rejects missing model, enforces
  per-key access (`enforceKeyAccess`), and runs `handleBypassRequest` for
  warmup/naming/skip patterns before any resolution work.
- **Source**: `src/sse/handlers/chat.js`, `handleChat`, lines 37-105;
  bypass at 103-105; `stripModelContextMarker` import line 28;
  `resolveSessionIdentity` line 24/61; `keyAccess` lines 29, 98-100.
- **Trigger**: `POST /v1/chat/completions`, `/v1/messages`, `/v1/responses`
  (route layer maps to this handler).
- **Inputs**: `Request`, optional `clientRawRequest`.
- **Processing**: ordered guards — JSON parse → context marker strip →
  session resolve → API-key log/enforcement (`requireApiKey` →
  `extractApiKey`/`isValidApiKey`) → missing-model 400 → `getKeyAccessContext`
  + `enforceKeyAccess` → `handleBypassRequest`.
- **Outputs**: `Response` (error or bypass) or continues to combo/single
  dispatch.
- **Side effects**: DB reads (`getSettings`, key access), session map
  (`sessionManager`), logging.
- **Dependencies**: `src/sse/services/auth.js` (`extractApiKey`,
  `isValidApiKey`), `src/sse/services/keyAccess.js`,
  `open-sse/utils/bypassHandler.js`, `open-sse/utils/sessionManager.js`,
  `open-sse/utils/modelMarkers.js`.
- **Error cases**: invalid JSON → 400 `Invalid JSON body`; missing/invalid API
  key when `requireApiKey` → 401; missing model → 400; key-access denial →
  its own response.
- **Edge cases**: `clientRawRequest` synthesized from URL+headers when absent;
  `ccFilterNaming` setting passed to bypass.
- **Test evidence**: `tests/unit/api-key-visibility-guidance.test.js`,
  `tests/unit/auth-status.test.js`, bypass tests under `tests/unit`.
- **OpenProxy comparison**: `src/server` request pipeline +
  `src/core/auth` (HMAC API keys); verify guard ordering matches.
- **Rust migration requirements**: preserve guard order and exact error
  statuses/messages; session-identity resolution must feed combo stickiness.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full `keyAccess` semantics (see index Q3).

### RT-02 — Combo vs single-model dispatch decision

- **Description**: After bypass, `detectRequiredCapabilities(body)` computes
  needed input modalities; `getComboModels(modelStr)` checks the combos table.
  Combo → strategy selection (`comboStrategies[name].fallbackStrategy` →
  `settings.comboStrategy` → `"fallback"`), capacity-adapter augmentation,
  key-access filtering of adapter models, then `handleComboChat` (or
  `handleFusionChat` when strategy is `fusion`). Non-combo → capacity-adapter
  augmentation may still expand `[modelStr]` into a candidate list handled by
  `handleComboChat`; otherwise `handleSingleModelChat`.
- **Source**: `src/sse/handlers/chat.js` lines 107-188.
- **Trigger**: every non-bypassed chat request.
- **Inputs**: `body`, `modelStr`, `settings`, `keyAccess`,
  `requiredCapabilities`.
- **Processing**: `comboModels` truthy → build `augmentedModels` via
  `augmentModelsWithCapacityAdapter` + `filterAdapterModels`; strategy
  `"fusion"` → `handleFusionChat` (judge model + tuning from
  `comboStrategies[name]`); else `handleComboChat` with `comboStickyLimit =
  settings.comboStickyRoundRobinLimit`, `smartPolicy`, `sessionSticky`,
  `confidenceThreshold`, `resolveSmartChoice` (only for `"smart"`).
  Single-model path mirrors this at lines 170-185 when augmentation adds
  models.
- **Outputs**: `Response` from combo/fusion/single handler.
- **Side effects**: DB reads; in-memory rotation/sticky maps updated inside
  combo handlers.
- **Dependencies**: `open-sse/services/combo.js`, `capacityAdapter.js`,
  `systemoneRouter.js` (app-side `resolveSmartChoice`), `keyAccess.js`,
  `src/sse/services/model.js`.
- **Error cases**: nested combo inside `handleSingleModelChat` repeats the
  same decision (lines 197-261) — recursion depth bounded by combo nesting.
- **Edge cases**: `comboModels` empty array → falsy → single-model path;
  `filterAdapterModels` can remove adapter-added models the key may not call.
- **Test evidence**: `tests/unit/combo-routing.test.js`,
  `tests/unit/combo-presets.test.js`, `tests/unit/combo-fusion.test.js`,
  `tests/unit/combo-smart-router.test.js`, `tests/unit/combo-autoswitch.test.js`.
- **OpenProxy comparison**: `src/core/combo/mod.rs` `strategy_for_combo`
  (line 179), `ComboPlan`, `execute_combo_strategy` (line 975);
  `src/core/combo/{smart,fusion,capacity_adapter}.rs`.
- **Rust migration requirements**: identical strategy precedence
  (per-combo > global > "fallback"); pass through all smart/fusion knobs;
  recursion for nested combos.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy implements `keyAccess`
  filtering of adapter models.

### RT-03 — `handleSingleModelChat`: account fallback loop

- **Description**: For one resolved `{provider, model}`, loops forever:
  `getProviderCredentials(provider, excludeConnectionIds, model,
  {requestedModel})` → all-locked/unavailable handling →
  `checkAndRefreshToken` → Antigravity projectId backfill → `handleChatCore`
  → on failure `markAccountUnavailable` (+ Antigravity quota refresh for
  409/429) → `shouldFallback` ? add connectionId to exclude set and retry :
  return error response.
- **Source**: `src/sse/handlers/chat.js`, `handleSingleModelChat`, lines
  193-389; loop at 279-389.
- **Trigger**: single (non-combo) model requests and each combo member via
  `handleSingleModel` callback.
- **Inputs**: `body`, `modelStr`, `clientRawRequest`, `request`, `apiKey`,
  `requestedModel` (context-marker display name), `contextMarker`.
- **Processing**: per iteration — credential selection (excludes previously
  failed `connectionId`s), proactive token refresh check, projectId fetch for
  `antigravity`/`gemini-cli` when missing (persisted via
  `updateProviderCredentials` in background), `getSettings` re-read each loop
  (providerThinking, savers, pxpipe, providerOverrides), `handleChatCore` with
  `body.model` rewritten to `${provider}/${model}` and
  `onCredentialsRefreshed`/`onRequestSuccess` callbacks.
- **Outputs**: `Response` on success or non-fallback error; loops on
  fallbackable errors.
- **Side effects**: DB writes (projectId, credential refresh, account error
  state via callbacks), in-memory locks, logging.
- **Dependencies**: `src/sse/services/auth.js`, `tokenRefresh.js`,
  `antigravityQuota.js`, `open-sse/handlers/chatCore.js`,
  `open-sse/services/projectId.js`, `@/lib/localDb`.
- **Error cases**: `credentials.allRateLimited` → 503 `unavailableResponse`
  with `retryAfter`/`retryAfterHuman` (lines 283-289); no credentials &
  empty exclude set → 404 `No active credentials for provider: X` (290-293);
  exhausted accounts → last status/error (294-296); `markAccountUnavailable`
  returning `shouldFallback:false` → return `result.response` (388).
- **Edge cases**: `connectionId === "noauth"` connections are never locked
  (`auth.js:248`); Antigravity 409/429 consults live quota API for exact
  `resetAt` and bypasses persisted model lock (chat.js:362-377).
- **Test evidence**: `tests/unit/fetch-success-clears-account.test.js`,
  `tests/unit/account-fallback-4xx.test.js`,
  `tests/unit/antigravity-quota-routing.test.js`,
  `tests/unit/antigravity-retry-hook.test.js`.
- **OpenProxy comparison**: account loop likely in `src/core/chat` or
  `src/core/account_fallback` + server handler — verify loop structure and
  callback wiring.
- **Rust migration requirements**: preserve exclude-set semantics, per-iteration
  settings re-read, callback persistence, and the three terminal error shapes.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RT-04 — `handleChatCore`: format/transport/streaming decisions

- **Description**: Shared core for SSE and worker paths. Detects source format
  (or uses `sourceFormatOverride`), resolves target format via transport
  matching with per-model `supportedFormats` guards, decides streaming
  (provider `forceStream`, client `stream` flag, image-gen forcing
  non-stream, deepseek-tui, Accept-header preference), applies provider-level
  thinking overrides, computes `upstreamModel`, runs pre-translate RTK for
  cursor only, translates request (or native passthrough), dedupes tools,
  applies token savers (RTK/headroom/caveman/ponytail/custom prompt/pxpipe),
  then dispatches to executor and picks the response handler.
- **Source**: `open-sse/handlers/chatCore.js`, `handleChatCore`, lines 64-539.
  Key segments: format detect 77; bypass re-check 80-81; alias/transport
  83-113; thinking override 117-127; upstreamModel 129; stream decision
  144-168; passthrough 177-178, 199-215; translate 217-228; tool dedup
  232-238; TTS tool strip 266-269; claude tool-type default 277-279; savers
  282-331; executor 337, 396-407; 401/403 refresh 444-489; error result
  492-514; handler selection 524-538.
- **Trigger**: once per account attempt (inside the RT-03 loop) and once per
  combo member (inside `handleComboChat`).
- **Inputs**: `body`, `modelInfo {provider, model}`, `credentials`,
  `clientRawRequest`, `connectionId`, `userAgent`, `apiKey`, saver/rtk flags,
  `providerThinking`, `providerOverrides`, `sourceFormatOverride`, callbacks.
- **Processing**: see source segments; translation detail is Part A scope —
  this spec covers only routing-relevant decisions.
- **Outputs**: `Response` (streaming or JSON) or `createErrorResult`.
- **Side effects**: `credentials.runtimeTransport` mutation (line 112),
  `credentials.rawHeaders` (181), request logging (`reqLogger`,
  `trackPendingRequest`, `appendRequestLog`, `saveRequestDetail`), body
  mutation by translators/savers.
- **Dependencies**: `open-sse/services/provider.js` (`detectFormat`,
  `resolveTransport`, `getTargetFormat`), `translator/index.js`,
  `executors/index.js`, `config/providerModels.js`, `rtk/*`,
  `utils/clientDetector.js`, `utils/toolDeduper.js`, `utils/opencodeFingerprint.js`.
- **Error cases**: translate failure → 400 `Failed to translate request`;
  executor throw → AbortError→499 else 502 `formatProviderError`; upstream
  non-ok → `parseUpstreamError` → `createErrorResult(statusCode, errMsg,
  resetsAtMs, headers)` (492-514).
- **Edge cases**: `passthrough` skips translation entirely; `useTransport`
  falls back to `modelTargetTransport` when client format isn't in the model's
  `supportedFormats` (102-105); image-gen models on antigravity/gemini-cli
  forced non-stream (151-153); `Accept: application/json` without SSE flips
  stream off (163-168).
- **Test evidence**: translator/streaming tests under `tests/unit`
  (`openai-responses-*`, `stream-*`); `tests/unit/opencode-go-transport-routing.test.js`.
- **OpenProxy comparison**: `src/core/chat/mod.rs` (request plan),
  `src/core/executor/mod.rs` trait, `src/core/translator/registry.rs`
  `detect_source_format*`.
- **Rust migration requirements**: preserve decision order; transport guard
  semantics; `credentials.runtimeTransport` hand-off to executors.
- **Verification status**: VERIFIED (routing decisions); translation internals
  PARTIAL (Part A scope).
- **Unresolved questions**: none for routing.

### RT-05 — Executor selection & dispatch

- **Description**: `getExecutor(provider)` returns a per-provider executor
  (default `DefaultExecutor` for OpenAI-compatible providers); `executor.execute`
  performs the upstream call with URL fallback + retries (see retry.md).
  `executor.noAuth` skips the 401/403 refresh path.
- **Source**: `open-sse/executors/index.js` (`getExecutor`),
  `open-sse/handlers/chatCore.js` 337-441;
  `open-sse/executors/base.js` `execute` 100-203.
- **Trigger**: every `handleChatCore` invocation.
- **Inputs**: `{model, body: translatedBody, stream, credentials,
  providerSessionId, clientTool, signal, log, proxyOptions, providerOverrides}`.
- **Processing**: `executor.execute` → `{response, url, headers,
  transformedBody, responseFormat}`; `providerResponseFormat` defaults to
  `targetFormat` except executors that decode to OpenAI (e.g. Cursor
  AgentService).
- **Outputs**: upstream `Response` + metadata.
- **Side effects**: network I/O; `takeRenamedToolNames(translatedBody)` merges
  into `toolNameMap` (413-416).
- **Dependencies**: `open-sse/executors/*` (~45 provider files),
  `proxyFetch`/`proxyAwareFetch`, provider registry config.
- **Error cases**: executor throw → 502 (or 499 on abort); connect-timeout
  converted to retryable network error inside base executor.
- **Edge cases**: `directFetch` param allows TLS-fingerprint transports
  (opencode) while proxies still take priority (base.js:155-157).
- **Test evidence**: `tests/unit/base-executor-retry.test.js`,
  executor-specific tests throughout `tests/unit`.
- **OpenProxy comparison**: `src/core/executor/mod.rs` `ProviderExecutor`
  trait + ~30 executor modules.
- **Rust migration requirements**: executor trait must return
  `responseFormat` override; preserve `providerSessionId`, `clientTool`,
  `proxyOptions`, `providerOverrides`, `directFetch` channels.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RT-06 — 401/403 token-refresh-and-retry inside chatCore

- **Description**: When the upstream response is 401 or 403 (and executor is
  not `noAuth`), chatCore calls `refreshWithRetry` (≤3 attempts, linear
  backoff) around `executor.refreshCredentials`, mutating `credentials` when
  the provider rotates refresh tokens, persists via `onCredentialsRefreshed`,
  then re-executes once with the same translated body. Failure to refresh or a
  failed retry falls through to the normal error path.
- **Source**: `open-sse/handlers/chatCore.js` lines 443-489;
  `open-sse/services/tokenRefresh.js` `refreshWithRetry` 266-284.
- **Trigger**: `providerResponse.status ∈ {401, 403}`.
- **Inputs**: `credentials`, `executor`, `log`, callbacks.
- **Processing**: retry loop with `attempt*1000` ms delay; on each attempt the
  wrapper copies a rotated `refreshToken` back onto `credentials` before the
  next try (rotating-RT providers like xAI/grok-cli); success →
  `Object.assign(credentials, newCredentials)` + persist + single re-execute.
- **Outputs**: possibly replaced `providerResponse`/`providerUrl`/
  `providerResponseFormat`; otherwise unchanged error response.
- **Side effects**: credential DB update via `onCredentialsRefreshed`
  (`updateProviderCredentials` + `testStatus:"active"`, chat.js:346-352).
- **Dependencies**: `executor.refreshCredentials`,
  `services/oauthCredentialManager.js`, `tokenRefresh.js`.
- **Error cases**: refresh returns null → warn, fall through; retry execute
  throws → warn, keep original 401/403 response; `isUnrecoverableRefreshError`
  handled by callers (usage route), not here.
- **Edge cases**: only ONE re-execute after refresh (no loop); only 401/403
  trigger it — 429 does NOT refresh.
- **Test evidence**: `tests/unit/background-token-refresh.test.js`,
  token-refresh-related tests; codex rotating-RT comment references real bug.
- **OpenProxy comparison**: `src/core/auth/credential_manager.rs`, executor
  `refresh` hooks — verify single-retry semantics and RT rotation handling.
- **Rust migration requirements**: preserve 3-attempt linear backoff, RT
  mutation between attempts, single re-execute, persistence callback.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### RT-07 — Other modality cores share the same engine

- **Description**: `embeddingsCore.js`, `imageGenerationCore.js`,
  `ttsCore.js`, `sttCore.js`, `videoCore.js`, `search/`, `responsesHandler.js`,
  `systemoneCore.js` exist as sibling cores; `chat.js` analogues live under
  `src/sse/handlers/{embeddings,imageGeneration,search,stt,tts,
  videoGeneration,systemone}.js`. They reuse provider resolution/credentials
  but have their own fallback/usage details not fully traced here.
- **Source**: `open-sse/handlers/*Core.js`, `src/sse/handlers/*.js` (file
  listing verified).
- **Trigger**: non-chat `/v1/*` endpoints.
- **Inputs/Processing/Outputs**: modality-specific; OUT OF SCOPE for deep
  tracing in this pass.
- **Side effects**: same persistence layer.
- **Dependencies**: same provider/executor/translator stack.
- **Error cases**: UNKNOWN per-modality.
- **Edge cases**: UNKNOWN.
- **Test evidence**: `tests/unit/embedding-usage-persistence.test.js`,
  `tests/unit/embeddings.cloud.test.js` (fails — cloud dir absent).
- **OpenProxy comparison**: `src/core` has media/tts modules; parity TBD.
- **Rust migration requirements**: inventory each core's routing/fallback
  specifics in a follow-up pass before migrating those endpoints.
- **Verification status**: PARTIAL (existence + reuse verified; internals not
  traced).
- **Unresolved questions**: per-modality fallback matrices, quota usage paths.
