# Fallback — Model Combos, Account Fallback, Ordering & Conditions

Two cooperating fallback layers: (1) **model-level** — combos expand one model
name into an ordered candidate list tried sequentially (incl. smart router,
round-robin, capability auto-switch, empty-content failover, fusion);
(2) **account-level** — each candidate loops over provider connections with
per-model cooldown locks. This file covers model-level + the interplay;
account internals are in account-selection.md / rate-limits.md.

Reference: 9Router @ `1855aa4`. Paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282`
(`src/core/combo/*`, `src/core/account_fallback/mod.rs`).

---

### FB-01 — `handleComboChat`: sequential candidate loop

- **Description**: Core combo executor. Orders candidates per strategy +
  auto-switch, then tries each via `handleSingleModel` until one returns a
  usable response. Success requires `result.ok` AND (for SSE) peeked real
  content; failures classified by `checkFallbackError` decide continue vs
  return; request-scoped 4xx advances without cooldown; transient
  502/503/504 with cooldown ≤5 s waits before advancing; exceptions also
  advance. All-failed → synthesized error (503 default, or first
  request-scoped response).
- **Source**: `open-sse/services/combo.js`, `handleComboChat`, lines 354-655.
- **Trigger**: combo model requests (chat.js:142-165, 237-260) and
  capacity-adapter-expanded single models (chat.js:174-184).
- **Inputs**: `{body, models, handleSingleModel, log, comboName,
  comboStrategy, comboStickyLimit=1, autoSwitch=true, sessionId,
  smartPolicy="smart", sessionSticky=true, confidenceThreshold=0.8,
  resolveSmartChoice}`.
- **Processing**: strategy ordering (FB-02..FB-04) → `autoSwitch`
  capability reorder (FB-05) → per-candidate loop (FB-06..FB-09) →
  terminal response (FB-10).
- **Outputs**: `Response`.
- **Side effects**: rotation state Map, sticky session Map, quarantine via
  smart-router clears, discarded-stream cancellation.
- **Dependencies**: `checkFallbackError`, `parseModel`,
  `emptyFailover.js`, `systemoneRouter.js`, `capabilities.js`,
  `error.js unavailableResponse`.
- **Error cases**: see FB-06..FB-10.
- **Edge cases**: `models.length <= 1` → loop trivially; exceptions inside
  `handleSingleModel` are caught and treated as candidate failure (615-623).
- **Test evidence**: `tests/unit/combo-routing.test.js`,
  `combo-credit-fallback.test.js`, `combo-request-scoped-fallback.test.js`,
  `combo-empty-failover.test.js`, `account-fallback-4xx.test.js`.
- **OpenProxy comparison**: `execute_combo_strategy`
  (`src/core/combo/mod.rs:975`) + per-strategy modules.
- **Rust migration requirements**: identical ordering pipeline and terminal
  error synthesis; async stream peeking must not deadlock.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-02 — Ordering: fallback vs round-robin (`getRotatedModels`)

- **Description**: `"fallback"` (or any non-`"round-robin"`/`"smart"`
  strategy reaching this branch) keeps declared order. `"round-robin"`
  rotates the array left by `state.index % len`, tracked per
  `comboName || "__default__"` in `comboRotationState`; each call increments
  `consecutiveUseCount` and advances `index` only after `stickyLimit`
  (normalized: `parseInt`, must be >0 else 1) consecutive uses.
- **Source**: `open-sse/services/combo.js`, `getRotatedModels` 231-260,
  `rotateModelsFromIndex` 214-221, `normalizeStickyLimit` 209-212,
  `comboRotationState` 111, `resetComboRotation` 266-274.
- **Trigger**: `comboStrategy !== "smart"` branch (line 449-452).
- **Inputs**: models array, comboName, strategy, stickyLimit.
- **Processing**: in-memory Map mutation per request.
- **Outputs**: rotated `string[]` (new array; original untouched).
- **Side effects**: `comboRotationState` writes.
- **Dependencies**: none external.
- **Error cases**: `models.length <= 1` or strategy ≠ round-robin → returns
  input unchanged.
- **Edge cases**: legacy numeric state migrated to `{index,
  consecutiveUseCount:0}` (239-241); `stickyLimit` from
  `settings.comboStickyRoundRobinLimit`.
- **Test evidence**: `tests/unit/combo-routing.test.js` (rotation cases),
  `tests/unit/tui-combo-model-id.test.js`.
- **OpenProxy comparison**: `get_rotated_models` (`combo/mod.rs:762`),
  `COMBO_ROTATION_STATE`/`COMBO_ROTATION_STICKY_COUNT` (:99-105),
  `DEFAULT_ROTATION_KEY` (:109, cites combo.js:213 — note: JS uses
  `"__default__"` at line 236; verify parity).
- **Rust migration requirements**: per-combo + `__default__` keys; sticky
  counting semantics; `resetComboRotation` triggers (settings/combo change —
  find callers if needed).
- **Verification status**: VERIFIED.
- **Unresolved questions**: who calls `resetComboRotation` (settings update
  paths — not traced).

### FB-03 — Ordering: smart strategy (`resolveSmartChoice` + sticky sessions)

- **Description**: `comboStrategy === "smart"` delegates ordering to a
  "System One" router model. Policies: `"strict"` reuses the session sticky
  model without calling the router; `"per-turn"`/`sessionSticky:false`
  evaluates every request; otherwise sticky model retained unless the router
  picks a different in-combo model with `confidence >= threshold`
  (default 0.8; `smart-switch-70/90` presets; `"custom"` uses
  `confidenceThreshold`). Threshold 0 disables the confidence gate for the
  initial pick path? — actually `switchThreshold > 0 && conf < threshold`
  only guards initial selection; retention path requires `conf >=
  switchThreshold` to switch. All router errors fail OPEN to sticky model or
  declared order.
- **Source**: `open-sse/services/combo.js` lines 372-448;
  `open-sse/services/systemoneRouter.js` (pure helpers: `extractPromptState`
  27-61, `buildChoiceCriteria` 86-95, `parseSystemOneRouteAnswer` 103-132,
  `orderModelsByChoice` 144-160, sticky store 170-228);
  `src/sse/services/systemoneRouter.js` `resolveSmartChoice` 29-115.
- **Trigger**: combo strategy `"smart"`.
- **Inputs**: body, models, sessionId (from `resolveSessionIdentity`),
  per-combo `smartPolicy`/`sessionSticky`/`confidenceThreshold`/`routerModel`.
- **Processing**: sticky lookup `getStickyComboModel(comboName, sessionId,
  models)` (2 h TTL, `MAX_STICKY_SESSIONS` 5000, model must still be in
  combo) → strict/retained/switch logic → `resolveSmartChoice` performs an
  in-process `handleSystemoneCore` call to router model
  (default `oc/jev-1.13-free`) with `Promise.race` timeout
  `DEFAULT_SYSTEMONE_TIMEOUT_MS` = 8000 ms; prompt state = last user turn
  text truncated to `MAX_STATE_CHARS` = 2000.
- **Outputs**: reordered models; sticky store updates; `activeStickyModel`
  cleared on that model's failure/empty (combo.js:509-511, 542-544,
  553-555, 617-619).
- **Side effects**: `comboSessionModelStore` Map; router upstream call
  (consumes quota of router provider); `pruneStickyComboSessions`.
- **Dependencies**: `systemoneCore.js` handler, `getModelInfo`,
  `getProviderCredentials`, `checkAndRefreshToken`.
- **Error cases**: router model unresolvable/no credentials/timeout/failure
  → `null` → declared order or sticky retention (fail-open everywhere).
- **Edge cases**: `models.length <= 1` → `resolveSmartChoice` returns null
  early; `sessionId` null → no stickiness (per-turn behavior); confidence
  `null` treated as "no confidence" — initial pick requires `conf !== null &&
  conf < threshold` to REJECT (i.e., null confidence still selects? — line
  432: `switchThreshold > 0 && conf !== null && conf < switchThreshold` →
  null conf bypasses rejection and selects; retention requires `conf !==
  null && conf >= switchThreshold` to switch).
- **Test evidence**: `tests/unit/combo-smart-router.test.js`.
- **OpenProxy comparison**: `src/core/combo/smart.rs`,
  `src/core/combo/ordering.rs`; sticky store equivalent?
- **Rust migration requirements**: exact policy matrix; 8 s router timeout;
  2 h/5000-entry sticky store with pruning; fail-open semantics.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-04 — Ordering: fusion strategy (`handleFusionChat`)

- **Description**: `"fusion"` runs ALL panel models in parallel
  (non-streaming, tools stripped via `flattenToolHistory` — tool turns become
  `[Called tools: ...]`/`[Tool result: ...]` prose), collects answers with
  quorum-grace (`minPanel` default 2, `stragglerGraceMs` 8000,
  `panelHardTimeoutMs` 90000 — `FUSION_DEFAULTS`), then a judge model
  (default panel[0], per-combo `judgeModel`) synthesizes one answer from
  anonymized `[Source N]` blocks via `buildJudgePrompt`; judge keeps the
  client's stream flag + tools. Single-model panel → direct call; 0 answers →
  503; exactly 1 → returned directly.
- **Source**: `open-sse/services/combo.js`, `handleFusionChat` 820-905+,
  `FUSION_DEFAULTS` 745-749, `withTimeout` 752-759, `collectPanel` 768-795,
  `extractPanelText` 663-695, `appendUserTurn` 701-713, `buildJudgePrompt`
  724-742, `flattenToolHistory` 44-82.
- **Trigger**: `comboStrategy === "fusion"` (chat.js:119-137, 212-230).
- **Inputs**: `{body, models, handleSingleModel, log, comboName,
  judgeModel, tuning}`; tuning from `comboStrategies[name].fusionTuning`.
- **Processing**: panel body = body minus `tools`/`tool_choice`/
  `stream_options`, `stream:false`; `handleSingleModel(panelBody, m, true)`
  with isPanel flag stripping tools from `clientRawRequest.body` too;
  per-call `withTimeout` at panelHardTimeout; `collectPanel` resolves early
  at quorum+grace or all-settled or hard timeout; text extracted across
  OpenAI/Claude/Gemini/Responses shapes; judge call via `handleSingleModel`
  with appended user turn containing the judge prompt.
- **Outputs**: judge `Response` (or degraded single/503).
- **Side effects**: N+1 upstream calls per request; panel streams cancelled?
  (non-streaming JSON cloned via `res.clone().json()`).
- **Dependencies**: `extractTextContent` (gemini format), combo.js internals.
- **Error cases**: empty panel → 400 `Fusion combo has no models`; all
  failed → 503 `All fusion panel models failed`; judge failure → presumably
  error propagates (tail of function beyond line 887 not fully read —
  PARTIAL).
- **Edge cases**: `minPanel` clamped `[2, panel.length]`; stragglers dropped
  with warn; `stream_options` stripped to avoid DeepSeek 400 (#3024).
- **Test evidence**: `tests/unit/combo-fusion.test.js`.
- **OpenProxy comparison**: `src/core/combo/fusion.rs`,
  `FusionConfig::from_extra` (`combo/mod.rs:65-88`) — same tuning keys
  (`minPanel`, `stragglerGraceMs`, `panelHardTimeoutMs`, `judgeModel`).
- **Rust migration requirements**: parallel fan-out with per-call timeout,
  quorum-grace collection, tool-history flattening, judge prompt format.
- **Verification status**: VERIFIED (core); judge-call tail PARTIAL.
- **Unresolved questions**: exact judge failure/empty-judge-answer handling
  (lines 887-905 unread).

### FB-05 — Auto-switch: capability detection & reorder

- **Description**: `detectRequiredCapabilities(body)` scans ONLY the
  trailing user turn (across `messages`, `input`, `contents` shapes) for
  media blocks → Set of `vision|pdf|audioInput|videoInput`; `search`
  detection is commented out (disabled). `reorderByCapabilities` stably
  tiers models: tier0 = all hard+soft caps, tier1 = all hard only, tier2 =
  rest — using `getCapabilitiesForModel(provider, model)`; never drops
  models. `autoSwitch` defaults true.
- **Source**: `open-sse/services/combo.js`, `detectRequiredCapabilities`
  128-207, `trailingUserItems` 117-123, `reorderByCapabilities` 86-105,
  `HARD_CAPS` 35; invoked at 455-464.
- **Trigger**: every combo/adapter dispatch when `autoSwitch`.
- **Inputs**: request body; capabilities from
  `open-sse/providers/capabilities.js`.
- **Processing**: block-type scan (`image_url`/`image`/`input_image`→vision;
  `input_audio`/`audio_url`/`audio`→audioInput; `input_video`/`video_url`/
  `video`→videoInput; `file`/`document`/`input_file`→mime inference else
  pdf; `inlineData`/`fileData` mimeType; Ollama `images[]`; Vercel
  `attachments`/`experimental_attachments`; message-level `image_url`/
  `audio_url`; string content `data:` URIs).
- **Outputs**: reordered models (stable).
- **Side effects**: none.
- **Dependencies**: `capabilities.js`, `extractTextContent`.
- **Error cases**: malformed blocks skipped (`typeof` guards).
- **Edge cases**: only TRAILING user turn counts (history media doesn't pin
  the combo); assistant/`model` roles delimit the turn.
- **Test evidence**: `tests/unit/combo-autoswitch.test.js`,
  `combo-capabilities.test.js`, `combo-caps-resolver.test.js`,
  `file-block-routing.test.js`.
- **OpenProxy comparison**: `detect_required_capabilities`
  (`combo/mod.rs:417`), `reorder_by_capabilities` (:677),
  `src/core/combo/capabilities.rs`.
- **Rust migration requirements**: identical block-type table and
  trailing-turn scoping; stable tier sort.
- **Verification status**: VERIFIED.
- **Unresolved questions**: `search` capability intentionally disabled —
  confirm OpenProxy matches (no search auto-switch).

### FB-06 — Per-candidate success criteria: HTTP ok + content peek

- **Description**: A candidate "succeeds" only if `result.ok` AND its SSE
  stream yields real client-visible content. `peekComboResponse` wraps
  `peekStreamForContent` (reads until first content frame, stream end, or
  `EMPTY_PEEK_DEADLINE_MS` = 45 s; deadline → fail-open "content").
  Non-SSE 2xx responses skip the peek but still get `isZeroContentResponse`
  JSON check when not last. Content = delta.content/tool_calls/output_text
  (OpenAI), text/input_json deltas + tool_use blocks (Claude),
  output_text/function_call deltas + items (Responses); reasoning/thinking
  and `role`-only frames do NOT count.
- **Source**: `open-sse/services/combo.js` `peekComboResponse` 21-31 and
  loop 482-529; `open-sse/services/emptyFailover.js` `peekStreamForContent`
  152-197, `scanSSEBuffer` 128-137, `inspectSSELine` 111-123,
  `deltaHasClientContent` 36-45, `reconstructStream` 202-220;
  `EMPTY_PEEK_DEADLINE_MS` `open-sse/config/runtimeConfig.js:61`.
- **Trigger**: every `result.ok` candidate.
- **Inputs**: upstream `Response` (client-format SSE).
- **Processing**: `getReader()` + TextDecoder incremental SSE scan;
  `state.pending` carries partial line; on "content"/deadline the buffered
  head + live reader (+ pending read) rebuild an identical stream via
  `reconstructStream` — zero content loss.
- **Outputs**: `{outcome:"content"|"empty", finishReason, timedOut,
  response}` or null (non-SSE).
- **Side effects**: locks `result.body` to a reader temporarily; discarded
  empty streams cancelled in background (combo.js:546) so usage logging
  still runs.
- **Dependencies**: `parseSSELine` (`utils/streamHelpers.js`),
  `NO_RETRY_EMPTY_FINISH`/`toOpenAIFinish` schema modules,
  `FORMATS`.
- **Error cases**: peek/Response-construction throw → return empty
  `data: [DONE]` 200 SSE (combo.js:491-495) — deliberate degradation.
- **Edge cases**: deadline mid-read hands `pendingRead` to reconstruction;
  upstream error mid-peek → outcome empty/content per `sawContent`, error
  re-surfaces on replay.
- **Test evidence**: `tests/unit/combo-empty-failover.test.js`.
- **OpenProxy comparison**: `src/core/combo/empty_failover.rs` — verify
  45 s default, pending-read replay, and no-retry finish set parity.
- **Rust migration requirements**: byte-faithful stream replay (head +
  in-flight read); fail-open deadline; format-aware content detection for
  all three client formats.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-07 — Empty-generation failover & no-retry finishes

- **Description**: Peek outcome `"empty"` → fall through to next candidate
  UNLESS `isNoRetryFinish(finishReason)` (safety/recitation/content-filter
  classes — would recur on every candidate) or last candidate → return the
  empty response as-is. `isZeroContentResponse` covers non-stream JSON:
  empty choices/content with abnormal finish (`in_progress`/`incomplete`)
  counts as zero-content; normal finishes with tool_calls/reasoning count as
  content.
- **Source**: `open-sse/services/combo.js` lines 498-549 (peek branch),
  301-334 (`isZeroContentResponse`); `emptyFailover.js`
  `isNoRetryFinish` 142-145; `NO_RETRY_EMPTY_FINISH` in
  `open-sse/translator/schema/finishReasons.js`.
- **Trigger**: empty peek / zero-content JSON on non-final candidates.
- **Inputs**: peek result, finishReason, candidate index.
- **Processing**: log warn → clear smart sticky if this was sticky model →
  cancel body → `lastError = "empty generation (<reason>)"`,
  `lastStatus` defaults 502 → continue.
- **Outputs**: continue or terminal empty response.
- **Side effects**: sticky session cleared; stream cancelled.
- **Dependencies**: finish-reason schema constants.
- **Error cases**: n/a.
- **Edge cases**: `finishReason` null → retryable (not in no-retry set);
  last candidate ALWAYS returns its (possibly empty) response — never
  manufactures a 5xx.
- **Test evidence**: `tests/unit/combo-empty-failover.test.js`.
- **OpenProxy comparison**: `src/core/combo/empty_failover.rs` +
  finish-reason constants — verify set membership parity.
- **Rust migration requirements**: identical no-retry classification and
  last-candidate passthrough.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact members of `NO_RETRY_EMPTY_FINISH` (schema
  file not read — enumerate during implementation).

### FB-08 — Failure classification inside combo loop (`checkFallbackError` use)

- **Description**: For `!result.ok`, extract `errorText` (clone().json() →
  `error.message || error || message || statusText`) and `retryAfter`
  (`errorBody.retryAfter`); track earliest `retryAfter` across candidates;
  `checkFallbackError(status, errorText, 0, provider)` →
  `{shouldFallback, cooldownMs, requestScoped}`. `!shouldFallback &&
  !requestScoped` → return the failure response immediately (no more
  candidates). `requestScoped` → record first such response, continue WITHOUT
  cooldown/wait. Otherwise transient wait rule (FB-09) then continue.
- **Source**: `open-sse/services/combo.js` lines 557-614;
  `checkFallbackError` `open-sse/services/accountFallback.js` 29-75 (see
  rate-limits.md FB rules).
- **Trigger**: non-ok candidate response.
- **Inputs**: status, parsed error body, provider (from `parseModel`).
- **Processing**: backoffLevel passed as 0 (combo-level classification is
  stateless per candidate); provider-scoped ERROR_RULES apply.
- **Outputs**: continue / return result / record requestScopedResult.
- **Side effects**: `earliestRetryAfter` tracking; `lastError`/`lastStatus`.
- **Dependencies**: `accountFallback.js`, `errorConfig.js`.
- **Error cases**: JSON parse failure → `errorText` stays statusText.
- **Edge cases**: `errorText` non-string → JSON.stringify'd (574-576).
- **Test evidence**: `tests/unit/combo-request-scoped-fallback.test.js`,
  `tests/unit/account-fallback-4xx.test.js`, `combo-credit-fallback.test.js`.
- **OpenProxy comparison**: `check_fallback_error` (`combo/mod.rs:714`) —
  verify requestScoped flag parity.
- **Rust migration requirements**: same three-way classification and
  earliest-retryAfter tracking.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-09 — Transient-error wait before advancing

- **Description**: When the classified cooldown is `> 0 && <= 5000` ms AND
  status is 503/502/504, the combo loop SLEEPS that long before trying the
  next candidate — gives a briefly-overloaded provider a chance to recover
  rather than skipping instantly.
- **Source**: `open-sse/services/combo.js` lines 602-609.
- **Trigger**: fallbackable transient upstream error with short cooldown.
- **Inputs**: `cooldownMs` from checkFallbackError, status.
- **Processing**: `setTimeout` promise; only for the three transient statuses
  and only short cooldowns (backoff-driven cooldowns are ≥2 s base — level1
  = 2 s qualifies; fixed cooldowns like 2 min/30 s do NOT wait).
- **Outputs**: delayed continue.
- **Side effects**: request latency += cooldown.
- **Dependencies**: none.
- **Error cases**: n/a.
- **Edge cases**: cooldown exactly 5000 → waits; 5001 → doesn't.
- **Test evidence**: combo tests covering 503 failover.
- **OpenProxy comparison**: check `execute_combo_strategy` for equivalent
  wait — PARTIAL (verify).
- **Rust migration requirements**: same status set + `0 < cooldown <= 5000`
  gate; use async sleep.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-10 — Terminal responses: request-scoped vs all-failed

- **Description**: After the loop: (a) if any candidate produced a
  `requestScoped` response, return the FIRST such response verbatim (real
  status+body — avoids the synthesized 200-with-error-envelope problem);
  (b) else synthesize `{error:{message}}` with status = 503 when lastError
  contains "no credentials" (allDisabled) else `lastStatus || 503`; if an
  `earliestRetryAfter` was seen, return `unavailableResponse(status, msg,
  retryAfter, retryHuman)` instead (adds retry metadata/headers).
- **Source**: `open-sse/services/combo.js` lines 626-654;
  `unavailableResponse` `open-sse/utils/error.js`; `formatRetryAfter`
  `accountFallback.js:115-128`.
- **Trigger**: all candidates exhausted.
- **Inputs**: `requestScopedResult`, `lastError`, `lastStatus`,
  `earliestRetryAfter`.
- **Processing**: as listed; comment explains 503-over-406 rationale.
- **Outputs**: `Response`.
- **Side effects**: none.
- **Dependencies**: `error.js`.
- **Error cases**: `lastError` null → message "All combo models unavailable".
- **Edge cases**: `allDisabled` substring match is case-insensitive on
  `lastError.toLowerCase().includes("no credentials")`.
- **Test evidence**: `tests/unit/combo-request-scoped-fallback.test.js`,
  `combo-credit-fallback.test.js`.
- **OpenProxy comparison**: terminal branch of `execute_combo_strategy` —
  verify identical precedence (requestScoped first, then retryAfter
  envelope).
- **Rust migration requirements**: exact status/message/retryAfter semantics.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact shape/headers of `unavailableResponse`
  (error.js not fully read — check during impl).

### FB-11 — Capacity adapter augmentation

- **Description**: Global fallback pools per hard capability
  (`vision|pdf|audioInput|videoInput`) from `settings.capacityAdapter[cap]`
  (normalized: array→enabled/fallback; object→`{enabled, roundRobin, models}`;
  enabled+empty models → default `oc/mimo-v2.6-flash-free`, legacy
  `oc/mimo-v2.5-free` upgraded). `augmentModelsWithCapacityAdapter` PREPENDS
  capable pool models only when NONE of the original candidates satisfy all
  required hard caps; `withCapacityAdapterStripping` wraps
  `handleSingleModel` to `stripHistoryForContext` (drop middle history,
  keep system + head 6 + trailing user turn, budget = 80% of adapter model's
  `contextWindow` × 4 chars/token) for adapter models only.
- **Source**: `open-sse/services/capacityAdapter.js` — constants 13-16,
  `normalizeCapEntry` 20-32, `getCapacityAdapterConfig` 36-42,
  `getCapacityAdapterModels` 45-59, `getCapacityAdapterStrategy` 62-65,
  `getActiveAdapterStrategy` 69-77, `augmentModelsWithCapacityAdapter`
  93-101, `stripHistoryForContext` 118-157, `withCapacityAdapterStripping`
  161-174; call sites chat.js:116,170.
- **Trigger**: combo expansion and single-model requests with hard-cap
  requirements.
- **Inputs**: models, requiredCapabilities, settings.
- **Processing**: prepend pool (dedup, only models satisfying hard caps);
  strategy for solo-augmented path = `getActiveAdapterStrategy` (first
  enabled hard cap's strategy: `"round-robin"` if its entry has roundRobin
  else `"fallback"`).
- **Outputs**: augmented model list; wrapped handler.
- **Side effects**: history truncation per adapter call (body copy —
  `{...body, [key]: ...}` non-mutating for the array key).
- **Dependencies**: `capabilities.js`, settings.
- **Error cases**: n/a.
- **Edge cases**: adapter models already in list excluded from pool prepend;
  `contextWindow` undefined → default 200000.
- **Test evidence**: capacity-adapter tests in `tests/unit`
  (search `capacity`), `combo-capabilities.test.js`.
- **OpenProxy comparison**: `src/core/combo/capacity_adapter.rs`.
- **Rust migration requirements**: identical prepend-only-when-uncovered
  rule, default model constant, history-strip algorithm.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-12 — Account-level fallback loop (cross-reference)

- **Description**: Inside each combo candidate (and for single models),
  `handleSingleModelChat` retries across CONNECTIONS: exclude-set grows per
  failure; `markAccountUnavailable` persists per-model locks; loop ends on
  success, non-fallback error, or exhaustion → 404/503/last-error. See
  account-selection.md AS-03/AS-04/AS-07 and rate-limits.md.
- **Source**: `src/sse/handlers/chat.js` lines 274-389.
- **Trigger**: every candidate attempt.
- **Inputs**: provider+model, excludeConnectionIds.
- **Processing/Outputs/Side effects**: see account-selection.md.
- **Dependencies**: auth.js, antigravityQuota.js, chatCore.
- **Error cases**: `allRateLimited` → 503 with retryAfter; no credentials →
  404; exhausted → last status/error.
- **Edge cases**: Antigravity quota path bypasses persisted locks (RAM
  strikes via `clearAntigravityStrikes` on success).
- **Test evidence**: `tests/unit/fetch-success-clears-account.test.js`,
  `antigravity-*` tests.
- **OpenProxy comparison**: account loop in server/chat layer +
  `account_fallback/mod.rs`.
- **Rust migration requirements**: per-candidate account exhaustion must
  surface as candidate failure to the combo loop (error response), which
  then classifies via checkFallbackError.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### FB-13 — Combo member quarantine (OpenProxy-side; JS analog = modelLock)

- **Description**: OpenProxy `src/core/combo/mod.rs` has an in-memory
  `(combo_name, model)` quarantine map (`mark_combo_member_quarantined`,
  TTL-based) with no obvious 9router counterpart — 9router relies on
  per-connection `modelLock_*` fields instead. Recorded as a comparison
  note; whether 9router has any equivalent combo-member quarantine was not
  found in `combo.js`.
- **Source**: OpenProxy `src/core/combo/mod.rs` 111-117, 833-861.
- **Trigger**: n/a (comparison entry).
- **Inputs/Processing/Outputs**: n/a.
- **Side effects**: OpenProxy-only RAM state.
- **Dependencies**: n/a.
- **Error cases**: n/a.
- **Edge cases**: n/a.
- **Test evidence**: OpenProxy tests.
- **OpenProxy comparison**: this IS the OpenProxy side.
- **Rust migration requirements**: decide whether quarantine is an
  INTENTIONAL_CHANGE improvement or must be removed for parity; document
  decision in migration PR.
- **Verification status**: PARTIAL (JS absence verified by reading combo.js;
  other files not exhaustively searched for quarantine analogs).
- **Unresolved questions**: does any 9router path quarantine combo members
  independent of connection locks (e.g., `disabledModels`, combo edit)?<|end_message|><|message_model|>write<|content_invoke_tool_json|>{