# OpenAI-Compatible Endpoints

Covers `/v1/chat/completions`, `/v1/embeddings`, `/v1/images/generations`,
`/v1/audio/speech`, `/v1/audio/transcriptions`, `/v1/audio/voices`,
`/v1/models*`, and `/v1/api/chat`. Shared request pipeline details are in
`request-validation.md`, `error-handling.md`, `sse-behavior.md`.

## API-OC-01 — `POST /v1/chat/completions` dispatch

- **Description:** Entry point for all chat-format traffic. Parses JSON,
  enforces optional API-key auth, strips the `[1m]` context marker,
  resolves session identity, expands combos / capacity adapters, then runs
  the per-account fallback loop into `handleChatCore`.
- **Source:** `reference/9router/src/app/api/v1/chat/completions/route.js`
  (POST at lines 33–35 → `handleChat`); `src/sse/handlers/chat.js`
  `handleChat` lines 37–188, `handleSingleModelChat` lines 193–390;
  `open-sse/handlers/chatCore.js` `handleChatCore` lines 64–539.
- **Trigger:** `POST /v1/chat/completions` (also reached via the `/v1`
  catch-all rewrite).
- **Inputs:** JSON body; headers `Authorization: Bearer`, `x-api-key`,
  `x-goog-api-key`, `?key=`, `user-agent`, `accept`, `x-9router-token-saver`.
- **Processing:**
  1. `request.json()`; on parse failure → 400 `"Invalid JSON body"`
     (chat.js:40–44).
  2. `stripModelContextMarker(body.model)` removes a trailing `[1m]`-style
     marker; the capability stays in `anthropic-beta` header (chat.js:55–59;
     `open-sse/utils/modelMarkers.js`).
  3. `resolveSessionIdentity` derives session id from headers/body
     (chat.js:61; `open-sse/utils/sessionManager.js`).
  4. If `settings.requireApiKey` (default **true**,
     `src/lib/db/repos/settingsRepo.js:27`): missing key → 401
     `"Missing API key"`; invalid → 401 `"Invalid API key"`
     (chat.js:77–88). `extractApiKey` reads `Authorization: Bearer` then
     `x-api-key` (`src/sse/services/auth.js:350–364`); `isValidApiKey` →
     `validateApiKey` = DB lookup `apiKeys.key` + `isActive`
     (`src/lib/db/repos/apiKeysRepo.js:84–89`).
  5. Missing `body.model` → 400 `"Missing model"` (chat.js:90–93).
  6. Per-key access control via `getKeyAccessContext` +
     `enforceKeyAccess` — 403 on deny, before any credential lookup
     (chat.js:98–100; see API-VAL-04).
  7. `handleBypassRequest` short-circuits claude-cli warmup/naming/count
     requests (chat.js:103–105; see API-VAL-05).
  8. `detectRequiredCapabilities(body)` + combo lookup
     (`getComboModels`): combo names route through `handleComboChat`
     (strategy `fallback`|`fusion`|`smart`, sticky round-robin) or
     `handleFusionChat` (`open-sse/services/combo.js`); capacity-adapter
     augmentation may append fallback models
     (`open-sse/services/capacityAdapter.js`).
  9. Single-model path: `getModelInfo(modelStr)` parses `provider/model`
     or alias (`src/sse/services/model.js:38–79`); provider nodes with
     user-defined prefixes are matched when the prefix is not a reserved
     built-in (model.js:41–62). Unresolvable → 400 `"Invalid model format"`
     (chat.js:262–263).
  10. Account loop: `getProviderCredentials(provider, excludeIds, model)`
      with mutex-serialized selection, strategy `fill-first` (default) /
      `round-robin` / pinned `preferredConnectionId`
      (`src/sse/services/auth.js:28–235`); `checkAndRefreshToken` before
      dispatch; `handleChatCore` executes.
  11. On failure: antigravity 409/429 quota refresh, then
      `markAccountUnavailable` decides `shouldFallback`; excluded
      connection ids accumulate; loop until success or exhaustion
      (chat.js:279–389).
- **Outputs:**
  - Streaming (default when `body.stream !== false`): SSE
    `text/event-stream` in the **client's** source format (OpenAI /
    Claude / Gemini / Responses), headers `SSE_HEADERS_CORS`
    (`open-sse/utils/sseConstants.js`: `Content-Type: text/event-stream`,
    `Cache-Control: no-cache`, `Connection: keep-alive`,
    `Access-Control-Allow-Origin: *`) merged with forwarded upstream
    headers (`streamingHandler.js:114–117`).
  - Non-streaming: `application/json` body in client format
    (`nonStreamingHandler.js:358–363`).
- **Side effects:** usage/request logging (`trackPendingRequest`,
  `appendRequestLog`, `saveRequestDetail`, `saveRequestUsage`),
  credential persistence on refresh (`updateProviderCredentials`),
  account lock state (`markAccountUnavailable`/`clearAccountError`),
  RTK/headroom/caveman/ponytail/pxpipe request transforms gated by
  settings (`chatCore.js:240–331`).
- **Dependencies:** `open-sse` translator registry (`initTranslators`
  called once per process in each route file), localDb settings/combos/
  connections, `open-sse/services/combo.js`, `open-sse/handlers/chatCore.js`.
- **Error cases:** see `error-handling.md` (API-ERR-*). Highlights:
  invalid JSON 400; missing/invalid key 401; missing model 400; denied
  key 403; invalid model 400; no credentials 404 `"No active credentials
  for provider: X"` (chat.js:292 — NOTE: chat uses 404, other handlers
  use 400 `"No credentials for provider: X"` — inconsistency, see
  API-ERR-06); all accounts rate-limited → 503 + `retry-after`
  (`unavailableResponse`); upstream error → upstream status with
  `[status]: message` prefix (`formatProviderError`, error.js:142–150).
- **Edge cases:**
  - `body.stream === false` + provider `forceStream` → SSE upstream is
    buffered and converted to JSON (`handleForcedSSEToJson`,
    chatCore.js:524–527).
  - `Accept: application/json` (without `text/event-stream`) forces
    non-streaming even when `stream` unset (chatCore.js:163–168).
  - Gemini/Antigravity/Gemini-CLI source formats always treated as
    streaming at upstream (chatCore.js:144).
  - Image-gen models on antigravity/gemini-cli force `stream=false`
    (chatCore.js:149–153).
  - `deepseek-tui` client without explicit `stream:true` → non-streaming
    (chatCore.js:158–159).
  - `x-9router-token-saver: off` disables RTK/headroom/caveman/ponytail
    (chatCore.js:132, `TOKEN_SAVER_HEADER` runtimeConfig.js:118).
- **Test evidence:** `tests/unit/key-access.test.js`,
  `key-access-handlers.test.js`, `claude-forced-sse-json.test.js`,
  `nonstream-sse-error.test.js`, `combo-empty-failover.test.js`,
  `responses-*.test.js` (translator layer). No dedicated route-level
  integration test found for `/v1/chat/completions` auth matrix →
  PARTIAL coverage.
- **OpenProxy comparison:** `reference/openproxy/src/server/api/chat.rs`
  `chat_completions`/`chat_completions_impl` (lines ~307–420+) mirrors the
  pipeline: strip forwarding headers, `require_api_key` gate,
  invalid-JSON 400, `[1m]` marker strip (chat.rs:344–358), missing-model
  400, key-access 403, combo/direct dispatch. Error helper
  `json_error_response`/`attempt_error_response` (chat.rs:7278–7355)
  reproduce `buildErrorBody` + forwarded headers + `retry-after`.
  OpenProxy additionally applies `apply_system_prompt`/`apply_request_rules`
  (OmniRoute-style payload rules) which 9router does not have at this
  layer — flag as candidate INTENTIONAL_CHANGE. Status: PARTIAL (core
  flow verified; combo internals not fully diffed here — see
  `04-core-engine/`).
- **Rust migration requirements:** preserve exact error strings
  ("Invalid JSON body", "Missing model", "Invalid model format",
  "Missing API key", "Invalid API key"), status codes, CORS headers,
  per-key access ordering (before credential lookup), bypass patterns,
  and the account-fallback loop semantics including `retry-after`.
- **Verification status:** VERIFIED for dispatch/validation/auth ordering;
  PARTIAL for combo internals and capacity-adapter details.
- **Unresolved questions:** exact `getModelInfo` alias resolution order
  vs provider-node prefixes is documented but the full alias table lives
  in `open-sse/services/model.js` + DB `modelAliases` (defer to
  03-provider-behavior); whether `settings.requireApiKey` can be toggled
  per-endpoint (it cannot — single global setting).

## API-OC-02 — `POST /v1/embeddings`

- **Description:** OpenAI-compatible embeddings endpoint with the same
  auth + account-fallback pattern as chat.
- **Source:** `src/app/api/v1/embeddings/route.js` (POST →
  `handleEmbeddings`); `src/sse/handlers/embeddings.js` lines 33–170;
  core `open-sse/handlers/embeddingsCore.js`.
- **Trigger:** `POST /v1/embeddings`.
- **Inputs:** JSON `{ model, input, ... }`.
- **Processing:** JSON parse → masked-key log → `requireApiKey` check →
  `model` required (400 "Missing model") → `input` required (400
  "Missing required field: input") → `getModelInfo` →
  `enforceKeyAccessResolved` → credential loop → `handleEmbeddingsCore`.
- **Outputs:** JSON embedding response on success; `usage` recorded only
  when `exactEmbeddingUsage` validates
  (`prompt_tokens>0`, `completion_tokens===0`, `total===prompt`,
  `estimated!==true`) — embeddings.js:18–25, 142–155.
- **Side effects:** `saveRequestUsage` on exact-usage success;
  `markAccountUnavailable`/`clearAccountError` per attempt.
- **Error cases:** invalid JSON 400; missing/invalid key 401; missing
  model/input 400; invalid model 400; unknown provider → 400
  `"Invalid model format"`; no credentials → **400**
  `"No credentials for provider: X"` (embeddings.js:113–116 — differs
  from chat's 404, see API-ERR-06); all rate-limited → 503 +
  `retry-after`.
- **Edge cases:** `model` may be alias; key-access uses resolved
  provider/model (`enforceKeyAccessResolved`).
- **Test evidence:** `tests/unit/embeddings.cloud.test.js` exists but
  imports a `cloud/` dir absent from repo → always fails (per CLAUDE.md);
  treat as no usable evidence → PARTIAL.
- **OpenProxy comparison:** embeddings handled inside
  `src/server/api/media.rs` (media module) — exact status parity not
  verified line-by-line here → PARTIAL/UNKNOWN pending media.rs audit.
- **Rust migration requirements:** mirror validation order and the
  exact-usage recording predicate.
- **Verification status:** VERIFIED (handler read fully).
- **Unresolved questions:** whether `handleEmbeddingsCore` normalizes
  `input` types (string vs array) — core file not fully read.

## API-OC-03 — `POST /v1/images/generations`

- **Description:** OpenAI-compatible image generation; supports combos,
  `?response_format=binary`, SSE when `Accept: text/event-stream`, and
  `x-connection-id` pinning.
- **Source:** `src/app/api/v1/images/generations/route.js`;
  `src/sse/handlers/imageGeneration.js` lines 47–195;
  `open-sse/handlers/imageGenerationCore.js`.
- **Inputs:** JSON `{ model, prompt, ... }`; headers `x-connection-id`,
  `accept`; query `response_format=binary`.
- **Processing:** JSON parse → `requireApiKey` → `model` (400) → `prompt`
  (400 "Missing required field: prompt") → `enforceKeyAccess` → combo
  expansion (`handleComboChat`) → `getModelInfo` → noAuth providers
  (`sdwebui`, `comfyui`, `veoaifree-web`) skip credentials → credential
  loop → adapter entitlement check (`canUseCredentials`; ineligible
  accounts skipped WITHOUT locking, imageGeneration.js:139–146) →
  `handleImageGenerationCore` with `streamToClient`/`binaryOutput`.
- **Outputs:** image payload (JSON or binary per `response_format`),
  SSE stream when requested.
- **Error cases:** same auth/validation family; no credentials → 400;
  exhausted → 503 + `retry-after`; core failure → `result.response` or
  `errorResponse(result.status, result.error)`.
- **Edge cases:** `x-connection-id` pins account for retries;
  `apiKey` rotated in place persisted via `updateProviderCredentials`
  (imageGeneration.js:174–178).
- **Test evidence:** none found specific to this handler → UNKNOWN/PARTIAL.
- **OpenProxy comparison:** OpenProxy adds `/v1/images/edits` too
  (`media.rs`, mod.rs:225–232); parity of generation path not fully
  audited → PARTIAL.
- **Rust migration requirements:** preserve binary/SSE output modes,
  connection pinning header, entitlement-skip-without-lock semantics.
- **Verification status:** VERIFIED (handler read fully).
- **Unresolved questions:** `handleImageGenerationCore` response shapes
  per provider adapter — deferred to provider spec.

## API-OC-04 — `POST /v1/audio/speech` (TTS)

- **Description:** OpenAI-compatible TTS. `response_format` from query
  param first, then body, default `mp3`; optional `language`, `style`.
- **Source:** `src/app/api/v1/audio/speech/route.js`;
  `src/sse/handlers/tts.js` lines 22–127; `open-sse/handlers/ttsCore.js`.
- **Inputs:** JSON `{ model, input, response_format?, language?, style? }`;
  query `response_format`.
- **Processing:** JSON parse → `requireApiKey` → `model` (400) → `input`
  (400) → `enforceKeyAccess` → combo expansion → `getModelInfo` →
  `CREDENTIALED_PROVIDERS` set decides credential requirement (derived
  from `AI_PROVIDERS` serviceKinds+noAuth+authType, tts.js:16–20) →
  credentialed loop or direct `handleTtsCore`. Special case: provider
  `ollama-local` without credentials retries core once with
  `credentials: null` (tts.js:101–106).
- **Outputs:** audio bytes/JSON per `responseFormat`.
- **Error cases:** standard family; all-unavailable → 503 +
  `retry-after`; non-credentialed core failure → 502 default.
- **Edge cases:** model is a **voice id** for TTS providers (log line
  "Provider: X, Voice: Y"), not an LLM model.
- **Test evidence:** `tests/unit/audio-voices-internal-auth.test.js`
  covers voices route auth, not speech → PARTIAL.
- **OpenProxy comparison:** `media.rs` audio endpoints; PARTIAL.
- **Rust migration requirements:** keep `response_format` precedence
  (query > body > "mp3") and combo expansion for TTS.
- **Verification status:** VERIFIED.
- **Unresolved questions:** per-provider voice id resolution inside
  `ttsCore` — provider spec scope.

## API-OC-05 — `POST /v1/audio/transcriptions` (STT)

- **Description:** OpenAI Whisper-compatible STT over `multipart/form-data`.
- **Source:** `src/app/api/v1/audio/transcriptions/route.js`
  (`maxDuration = 300`); `src/sse/handlers/stt.js` lines 40–140;
  `open-sse/handlers/sttCore.js`.
- **Inputs:** `FormData` with `model`, `file`, plus provider fields.
- **Processing:** `request.formData()`; parse failure → 400
  "Invalid multipart form data" → `requireApiKey` → `model` (400) →
  `file` (400 "Missing required field: file") → `getModelInfo` →
  codex provider restricted to model `transcribe` (400 otherwise,
  stt.js:66) → `resolveCustomModelTransport` (custom STT models may pin
  `transport` e.g. `gemini-live`) → `enforceKeyAccessResolved` →
  credential loop (codex uses `checkAndRefreshToken` + one forced
  refresh+retry on 401, stt.js:105–116).
- **Outputs:** transcription JSON.
- **Error cases:** standard family; request aborted → 504
  "Transcription cancelled" (stt.js:125); codex 400/413/504 returned
  directly without account fallback (stt.js:126–129); transport
  exception → 502 "STT credential or transport failure".
- **Edge cases:** noAuth STT providers bypass credentials;
  `request.signal.aborted` checked mid-loop.
- **Test evidence:** `tests/unit/gemini-live-stt.test.js` (transport
  level) → PARTIAL.
- **OpenProxy comparison:** `stt.rs` + `stt_gemini_live.rs` exist;
  PARTIAL.
- **Rust migration requirements:** multipart parsing parity, codex
  transcribe-only rule, abort→504 mapping.
- **Verification status:** VERIFIED.
- **Unresolved questions:** full `sttCore` provider matrix.

## API-OC-06 — `GET /v1/audio/voices`

- **Description:** Lists TTS voices in OpenAI `{"object":"list","data":[…]}`
  shape; each entry gets `model: "{alias}/{voiceId}"` ready for
  `/v1/audio/speech`.
- **Source:** `src/app/api/v1/audio/voices/route.js` lines 1–76.
- **Inputs:** query `provider` (required, one of `elevenlabs`,
  `deepgram`, `inworld`, `edge-tts`, `local-device`), optional `lang`.
- **Processing:** unknown/missing provider → 400
  `invalid_request_error`; `edge-tts`/`local-device` read voices via
  `listTtsVoices` directly (server self-fetch cannot use API-key-protected
  route); others proxy to `/api/media-providers/tts/{p}/voices` on the
  same origin; upstream error → same status with `server_error` body;
  flat-map `byLang` or `voices` → map to `{id,name,lang,gender,model}`.
- **Outputs:** `{"object":"list","data":[{id,name,lang,gender,model}]}`.
- **Error cases:** 400 bad provider; upstream status passthrough;
  exception → 502.
- **Edge cases:** `lang` filter changes internal response shape
  (`data.voices` vs `data.byLang`).
- **Test evidence:** `tests/unit/audio-voices-internal-auth.test.js` →
  VERIFIED-adjacent.
- **OpenProxy comparison:** `media.rs::audio_voices` (mod.rs:300–306) →
  PARTIAL.
- **Rust migration requirements:** replicate provider allowlist and the
  self-fetch workaround for edge-tts/local-device.
- **Verification status:** VERIFIED.
- **Unresolved questions:** none material.

## API-OC-07 — `GET /v1/models` (+ `/v1/models/{kind}`, `/v1/models/{provider}/{model}`, `/v1/models/info`)

- **Description:** OpenAI-style model catalog. Default GET returns LLM
  kind only; kind slugs `image|tts|stt|embedding|image-to-text|web`
  filter by service kind; two-segment paths resolve a single model;
  `info` returns rich per-model metadata.
- **Source:** `src/app/api/v1/models/route.js` (`buildModelsList`
  lines 330–658, GET lines 677–695); `src/app/api/v1/models/[...model]/route.js`
  (GET lines ~40–80); `src/app/api/v1/models/info/route.js`
  (lookup/buildInfo lines ~1–104).
- **Inputs:** `GET /v1/models`; `/v1/models/{kind}`; catch-all segments;
  `/v1/models/info?id={alias}/{model}&kind={kind}`; header
  `x-9r-internal-models-fetch: 1` suppresses dynamic upstream `/models`
  fetches (loop guard).
- **Processing:** gather active provider connections, combos, custom
  models, model aliases, disabled-model map → emit combo entries first
  (`owned_by:"combo"`, aggregated `capabilities`, `context_length`,
  `max_completion_tokens` = min across seats) → per-provider entries
  `{id:"{outputAlias}/{modelId}", object:"model", owned_by, capabilities,
  context_length, max_completion_tokens, thinking_levels}` → web
  search/fetch virtual models `{alias}/search`, `{alias}/fetch` → dedupe
  by id. Dynamic sources: `enabledModels` allowlist, compatible-provider
  `/models` fetch (5 s timeout, Bearer or x-api-key+anthropic-version per
  provider type), `LIVE_MODEL_RESOLVERS` per provider (kiro, qoder,
  qoder-cn, kimchi, github/copilot, clinepass, cline, grok-cli, cursor,
  zed, commandcode). `FREE_PROVIDERS` with `noAuth` get a virtual
  connection so their models list without credentials.
- **Outputs:** `{"object":"list","data":[…]}` filtered per API key by
  `filterModelsListForKey` (restricted keys see only allowed entries).
- **Error cases:** handler exception → 500 `server_error`; kind slug
  unknown → treated as provider/model lookup → 404
  `model_not_found` (`[...model]/route.js`); `info` missing `id` → 400,
  unknown id → 404 `not_found`.
- **Edge cases:** alias prefixes stripped from model ids (outputAlias →
  staticAlias → providerId precedence, route.js:519–531); imageToText
  custom models appear in LLM list; nested combos expand recursively for
  limit computation with cycle guard (route.js:290–324).
- **Test evidence:** `tests/unit/v1-models-combo-context.test.js`,
  `v1-models-thinking-levels.test.js`, `models-route-shadow-dedupe.test.js`,
  `capabilities*.test.js` → VERIFIED-adjacent.
- **OpenProxy comparison:** `src/server/api/v1_models.rs` implements
  `/v1/models`, `/v1/models/{kind}`, `/v1/models/{provider}/{model}`,
  `/v1/models/info` as explicit routes (mod.rs:93–115);
  `skip_dynamic_fetch` header guard ported (v1_models.rs:~85). Line-level
  parity of `buildModelsList` not fully diffed → PARTIAL.
- **Rust migration requirements:** preserve entry field names
  (`context_length`, `max_completion_tokens`, `thinking_levels`,
  `capabilities`, `kind`), dedupe order, disabled-model filtering, and
  the internal-fetch loop guard.
- **Verification status:** VERIFIED for structure; PARTIAL for live
  resolver parity per provider.
- **Unresolved questions:** full `PROVIDER_MODELS`/`AI_PROVIDERS` tables
  and per-provider live resolvers — provider spec scope.

## API-OC-08 — `POST /v1/api/chat` (Ollama-compatible shim)

- **Description:** Accepts an Ollama-style chat request, runs it through
  `handleChat`, then converts the SSE/JSON response to Ollama NDJSON
  (`application/x-ndjson`).
- **Source:** `src/app/api/v1/api/chat/route.js` lines 1–37;
  `open-sse/utils/ollamaTransform.js` `transformToOllama`.
- **Inputs:** JSON body; `model` defaults to `"llama3.2"` when absent or
  unparseable (route.js:26–33).
- **Processing:** clone request to sniff model → `handleChat(request)` →
  `transformToOllama(response, modelName)`.
- **Outputs:** NDJSON lines `{model, message:{role:"assistant",content},
  done:bool}`; tool_calls emitted as parsed `function.arguments` objects;
  stream always ends with a `done:true` line (flush guarantees it);
  `Content-Type: application/x-ndjson`, `Access-Control-Allow-Origin:*`.
  Empty upstream body → empty 200-ish response with ndjson content type.
- **Error cases:** inherits `handleChat` errors **before** transform —
  note `transformToOllama` pipes `response.body` regardless of status,
  so a non-2xx JSON error body would be fed through the SSE parser and
  likely yield just the trailing `done:true` line (no error propagation)
  → PARTIAL/edge.
- **Edge cases:** `[DONE]` sentinel triggers immediate `done:true`;
  malformed JSON lines silently ignored; tool-call name/arguments are
  concatenated across deltas then `JSON.parse`d (fallback `{}`).
- **Test evidence:** none found → UNKNOWN.
- **OpenProxy comparison:** `v1_api_chat.rs` `handle_ollama_chat`
  (lines 21–35+) exists → PARTIAL.
- **Rust migration requirements:** replicate NDJSON shape and the
  done-terminator guarantee.
- **Verification status:** VERIFIED for transform; PARTIAL for error
  passthrough behaviour.
- **Unresolved questions:** whether non-SSE error responses from
  `handleChat` are transformed lossily (appears yes — error JSON has no
  `data:` lines so output is just the flush `done` line).
