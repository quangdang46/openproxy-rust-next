# Streaming & SSE — 9Router Core Engine (Part A)

Scope: how upstream provider streams become client SSE (or JSON), including
chunk parsing, translation, usage injection, termination, error frames,
disconnect/stall handling, and cancellation.
Reference: `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`,
`open-sse/`.

Pipeline: `executor.execute()` returns a `Response` whose body is piped
through `pipeWithDisconnect` → `createSSEStream` transform →
`createDisconnectAwareStream` → client `Response` (`streamingHandler.js`,
`utils/stream.js`, `utils/streamHandler.js`).

---

## SS-001 — Stream mode selection & stream flag decision

- **Behavior ID:** SS-001
- **Source:** `open-sse/handlers/chatCore.js:144-168`.
- **Rules:**
  - `clientRequestedStreaming = body.stream===true || sourceFormat ∈
    {antigravity, gemini, gemini-cli}` — Gemini-family clients ALWAYS get
    SSE even without `stream:true` (`:144`).
  - `providerRequiresStreaming = PROVIDERS[provider].forceStream===true` →
    upstream always streamed (`:145-146`).
  - `stream = providerRequiresStreaming ? true : (body.stream !== false)` —
    default TRUE; only explicit `stream:false` disables.
  - Image-gen models on antigravity/gemini-cli → `stream=false`
    (`:149-153`).
  - `deepseek-tui` client tool without explicit `stream:true` → false
    (`:155-159`).
  - `Accept: application/json` without `text/event-stream` and no explicit
    `stream:true` → false (`:161-168`).
- **Verification status:** VERIFIED.

---

## SS-002 — SSE parsing (`parseSSELine`)

- **Behavior ID:** SS-002
- **Source:** `open-sse/utils/streamHelpers.js:9-39`.
- **Rules:**
  - Ollama target → NDJSON: lines starting `{` parsed as raw JSON (`:13-23`).
  - Standard: line must start with `d` (charCode 100, i.e. `data:`); slice
    5 chars, trim; `"[DONE]"` → `{done:true}` sentinel; JSON.parse else
    null (warn logged for payloads <1000 chars).
  - Lines are split on `\n`; `buffer` carries the unterminated tail across
    chunks; `TextDecoder("utf-8",{fatal:false})` with `{stream:true}` for
    split multi-byte chars (`stream.js:64,74,154-159`).
- **Verification status:** VERIFIED.

---

## SS-003 — Transform stream: translate mode

- **Behavior ID:** SS-003
- **Source:** `open-sse/utils/stream.js:47-591` (`createSSEStream`,
  `STREAM_MODE.TRANSLATE`).
- **State:** `initState(sourceFormat)` + `{provider, toolNameMap,
  customToolNames:Set, model, sessionId, targetFormat}` (`:76-84`).
  `targetFormat` recorded so response translators can tell direct vs pivot
  routes (affects deferred `response.completed`, see SS-006).
- **Per line (`transform`, `:161-471`):**
  1. Skip empty lines; capture `event:` name for Responses framing
     (`:165-174`).
  2. `parseSSELine` → skip null.
  3. `parsed.done && targetFormat!=="ollama"` → `[DONE]` sentinel handling
     (`:339-365`): flush deferred Responses completion if pending; synthesize
     `response.failed` when a Responses→Responses passthrough saw no terminal
     event; emit `data: [DONE]` once for responses passthrough; set
     `streamDoneSent`; `continue`.
  4. Accumulate content/thinking lengths for usage estimation
     (claude `delta.text`/`delta.thinking`, openai
     `choices[0].delta.content`/`reasoning_content`, gemini parts with
     `thought===true` → thinking else content) (`:367-402`).
  5. `extractUsage(parsed)` → `state.usage = mergeUsage(...)` (`:404-406`).
  6. Responses same-format passthrough: re-emit with original `event:` name
     via `formatSSE({event,data}, sourceFormat)`; finalize on terminal
     events (`:408-418`).
  7. `translateResponse(targetFormat, sourceFormat, parsed, state)`; log
     `_openaiIntermediate` chunks; for each translated item:
     - skip null/undefined and `!hasValuableContent(item, sourceFormat)`
       (`streamHelpers.js:42-67`: openai requires content/reasoning_content/
       tool_calls/finish_reason/role; claude drops content_block_delta with
       no text/thinking/partial_json).
     - Finish-chunk usage injection: when `state.finishReason` set and item
       is finish (`type==="message_delta" || choices[0].finish_reason`) —
       no valid usage + content>0 → `estimateUsage` filtered for format;
       else `addBufferToUsage(state.usage)` filtered (`:441-451`).
     - `formatSSE(item, sourceFormat)` → enqueue bytes.
  8. Arm 3s `completionFlushTimer` when a chat→responses translation has
     `completionPending` (`:463-470`).
- **Flush (`:474-589`):** decode tail; passthrough mode forwards leftover
  buffer (unless it IS a `[DONE]` line) then appends `data: [DONE]\n\n`
  UNLESS provider ∈ {antigravity, gemini, vertex} (they 400 on the
  sentinel) and not already sent (`:482-510`); translate mode parses the
  tail, translates remaining buffer + calls `translateResponse(…, null,
  state)` for terminal events, synthesizes `response.failed` for
  unterminated Responses passthrough, appends `[DONE]` for responses
  passthrough (`:513-582`); `finalizeStream()` always runs (`:584`).
- **`finalizeStream` (`:110-135`):** once-only; usage = state.usage;
  `estimateUsage` fallback when invalid and content>0; `logUsage`;
  `onStreamComplete({content,thinking}, usage, ttft)`.
- **Verification status:** VERIFIED.

---

## SS-004 — Transform stream: passthrough mode

- **Behavior ID:** SS-004
- **Source:** `utils/stream.js:177-318` (`STREAM_MODE.PASSTHROUGH`),
  created by `createPassthroughStreamWithLogger` (`:611-623`) when
  `needsTranslation` is false and provider is not a Responses-format
  provider (`streamingHandler.js:38-45`).
- **Rules:**
  - `data: [DONE]` upstream → `streamDoneSent=true`, forwarded as a normal
    line (`:183`).
  - `data:` JSON lines: parse; `fixInvalidId` rewrites generic/short ids
    (`"chat"`,`"completion"`,len<8) to `chatcmpl-<requestId|traceId|
    ts36>` (`streamHelpers.js:114-123`); `ensureStreamToolCallIds`; optional
    `restoreToolNames` when `toolNameMap` present (#4986);
    `liftReasoningAliases` when provider quirk `reasoningAliasFields`
    (adds `reasoning_content` from `reasoning`/`reasoning_details[]`,
    `concerns/reasoning.js`); inject `object:"chat.completion.chunk"` +
    `created` when `choices` present; delete `prompt_filter_results` and
    per-choice `content_filter_results`; delete EMPTY `tool_calls:[]`
    arrays (AI SDK reasoning bug) (`stream.js:185-256`).
  - `hasValuableContent` filter applies (same as translate).
  - Accumulate content/reasoning; `extractUsage`/`mergeUsage`.
  - Finish chunk without valid usage → inject `estimateUsage` as `usage`;
    with prior usage → `addBufferToUsage` + `filterUsageForFormat`
    (`:281-296`).
  - Non-JSON `data:` lines skipped silently (upstream HTML/text errors must
    not reach client, `:297-302`).
  - `responsesTerminal` (Responses passthrough terminal events) →
    `finalizeStream` (`:316`).
- **Verification status:** VERIFIED.

---

## SS-005 — SSE output framing (`formatSSE`)

- **Behavior ID:** SS-005
- **Source:** `open-sse/utils/streamHelpers.js:153-171`,
  `utils/sseConstants.js` (headers — not read, PARTIAL).
- **Rules:**
  - `data.event && data.data` → `event: <event>\ndata: <cleaned json>\n\n`
    (Responses API events).
  - `sourceFormat==="claude"` and `data.type` → `event: <type>\ndata: <json>`
    (Anthropic events).
  - `data.done` → `data: [DONE]\n\n`.
  - null → `data: null\n\n`; else `data: <json>\n\n`.
  - `cleanUsagePayload` removes `usage:null` and nested
    `usage.perf_metrics:null` recursively through `response` (`:125-150`).
- **Verification status:** VERIFIED.

---

## SS-006 — Responses API terminal semantics & deferred completion

- **Behavior ID:** SS-006
- **Source:** `open-sse/utils/responsesStreamHelpers.js` (full file read),
  `utils/stream.js:28-31,139-149,333-365,463-470,567-582`.
- **Rules:**
  - Terminal event names: `response.completed`, `response.done`,
    `response.failed`, `error`; also `chunk.response.status ∈
    {completed, failed}` (`responsesStreamHelpers.js:5-26`).
  - Responses→Responses passthrough: on `[DONE]` or flush without a
    terminal event → synthesize `response.failed` with
    `{type:"stream_error", code:"stream_disconnected", message:"stream
    closed before response.completed"}` then `[DONE]` (`:29-45`).
  - Chat→Responses translation: `response.completed` deferred until usage
    known; bounded by `[DONE]`, flush, or 3s `PENDING_COMPLETION_FLUSH_MS`
    watchdog — ONLY on the direct `openai→openai-responses` route
    (`state.targetFormat==="openai"`); pivot routes emit immediately
    because the terminal `null` chunk is dropped upstream
    (`stream.js:343-346,463-470`; `response/openai-responses.js:163-172`).
  - Abort mid-stream → `buildAbortedResponsesTerminalBytes` =
    response.failed + `[DONE]` (`streamingHandler.js:93-96`).
- **Verification status:** VERIFIED.

---

## SS-007 — Disconnect, abort & stall handling

- **Behavior ID:** SS-007
- **Source:** `open-sse/utils/streamHandler.js` (full file),
  `handlers/chatCore/streamingHandler.js:60-118`.
- **Rules:**
  - `createStreamController`: AbortController + `disconnected` flag;
    `handleDisconnect` delays `abort()` 500ms (cleanup grace) and calls
    `onDisconnect`; `handleComplete`/`handleError` clear the abort timer
    (`streamHandler.js:18-88`).
  - `pipeWithDisconnect`: an `upstreamTap` TransformStream resets a stall
    timer on EVERY upstream chunk (raw bytes, not transform output —
    reasoning models can be silent for long stretches);
    `STREAM_STALL_TIMEOUT_MS` default (per-provider `stallTimeoutMs`
    override) → `handleError("stream stall timeout")` + `abort()`
    (`streamHandler.js:195-259`; `streamingHandler.js:97-98`).
  - Non-SSE upstream content-type (not `text/event-stream`/
    `application/json`) → read body, extract `<title>`, sanitize (strip
    tags, clamp 160 chars), return JSON error `{error:{message:
    "[<status>]: <msg>"}}` with upstream status — prevents "failed to pipe
    response" crashes (`streamingHandler.js:60-85`).
  - `createDisconnectAwareStream`: downstream cancel →
    `handleDisconnect` + cancel reader/abort writer; upstream error →
    network-close errors (AbortError, ECONNRESET, ETIMEDOUT, EPIPE,
    UND_ERR_SOCKET, "socket hang up") treated as graceful close; otherwise
    `onAbortTerminal(message)` emits synthesized terminal bytes (error
    frame + `[DONE]` for openai/claude formats; `response.failed`+`[DONE]`
    for responses passthrough) then close — NEVER fabricate a success
    finish_reason (`streamHandler.js:102-177`;
    `streamHelpers.js:184-192` `buildStreamErrorBytes`: claude gets
    `event: error` frame, others get `{error}` data + `[DONE]`).
- **Error mid-stream (pre-200 impossible — status already sent):** error
  surfaces only as terminal SSE frames per SS-005/SS-006.
- **Verification status:** VERIFIED.
- **Unresolved questions:** `STREAM_STALL_TIMEOUT_MS` default value
  (`config/runtimeConfig.js` not read); `SSE_HEADERS` exact content
  (`utils/sseConstants.js` not read).

---

## SS-008 — Client-facing entry (`src/sse/handlers/chat.js`)

- **Behavior ID:** SS-008
- **Source:** `src/sse/handlers/chat.js` (NOT fully read — PARTIAL).
- **Known from call chain:** parses body, does combo expansion +
  account-selection loop (documented in `routing.md`,
  `account-selection.md`, `fallback.md`, `retry.md` by sibling specs), then
  calls `handleChatCore` per attempt; `handleChatCore` returns
  `{success, response}` consumed by the route.
- **Verification status:** PARTIAL — entry glue not in this spec's detail
  scope; see sibling spec files.

---

## SS-009 — `transformer/responsesTransformer.js` & `streamToJsonConverter.js`

- **Behavior ID:** SS-009
- **Source:** `open-sse/transformer/responsesTransformer.js` (443 lines —
  NOT fully read), `transformer/streamToJsonConverter.js:49`
  (`convertResponsesStreamToJson` — signature only).
- **Known:** `responsesTransformer` converts Chat Completions SSE → Codex
  Responses API SSE (used by codex executor paths); `streamToJsonConverter`
  aggregates a Responses SSE stream into one JSON object (used by
  `handleForcedSSEToJson`).
- **Verification status:** PARTIAL — files identified but not fully read;
  flag for follow-up if Codex-specific streaming parity is required.
