# Response Translation — 9Router Core Engine (Part A)

Scope: conversion of provider/upstream responses back to the client wire
format, both streaming (per-chunk) and non-streaming (whole body).
Reference: `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`,
`open-sse/`.

Two mechanisms exist:
1. **Streaming**: `translateResponse(targetFormat, sourceFormat, chunk, state)`
   per SSE chunk (`translator/index.js:184-251`), driven by
   `utils/stream.js` `createSSEStream` (see `streaming-sse.md`).
2. **Non-streaming**: `translateNonStreamingResponse` in
   `handlers/chatCore/nonStreamingHandler.js:97-232` — a SEPARATE, hand-written
   converter that does NOT reuse the streaming translators (important parity
   note: the two paths have different field coverage).

---

## RS-001 — translateResponse pipeline (streaming chunks)

- **Behavior ID:** RS-001
- **Source:** `open-sse/translator/index.js:184-251`.
- **Trigger:** Every parsed upstream SSE chunk in `utils/stream.js`
  (`stream.js:423` translate mode; `:529` flush tail).
- **Inputs:** `targetFormat` (provider/upstream format), `sourceFormat`
  (client format), `chunk` (parsed JSON or `null` at flush), `state`
  (per-stream object from `initState`, `index.js:259-314`).
- **Processing:**
  1. `sourceFormat === targetFormat` → passthrough: `ensureStreamToolCallIds`
     mints ids for tool_call fragments opening a new index without id
     (`utils/streamHelpers.js:84-111`), then
     `restoreToolNames(decloakStreamChunk(chunk, state.toolNameMap),
     state.toolNameMap)` (`index.js:190-199`).
  2. Direct route: `responseRegistry.get("target:source")` — registered:
     `kiro:claude` (`index.js:208-213`).
  3. Pivot: `target→openai` then `openai→source`; intermediate OpenAI chunks
     stashed on `results._openaiIntermediate` for request logging when BOTH
     formats differ from openai (`:216-248`).
  4. `restoreToolNames(results, state.toolNameMap)` on the final array.
- **Chunk `null` semantics:** translators receive `null` at stream flush
  (`stream.js:549`) to emit terminal events; a translator returning `null`
  emits nothing.
- **State (`initState`, `index.js:259-314`):** base fields
  `{messageId, model, textBlockStarted, thinkingBlockStarted,
  inThinkingBlock, currentBlockIndex, toolCalls:Map, streamToolCallIds:Map,
  finishReason, finishReasonSent, usage, contentBlockIndex:-1}`; the
  `openai-responses` source format adds ~20 fields (seq, responseId, buffers,
  per-index maps, completionPending, completedSent).
- **Verification status:** VERIFIED.

---

## RS-002 — Claude → OpenAI response (streaming)

- **Behavior ID:** RS-002
- **Source:** `open-sse/translator/response/claude-to-openai.js:19-190`.
- **Registered:** `claude→openai` (`:195`).
- **Event mapping (Anthropic SSE `chunk.type` → OpenAI chunks):**
  - `message_start` → emit `{role:"assistant"}` delta chunk; capture
    `message.id`→`state.messageId`, `model`; initialize `state.usage` from
    `message.usage` = input_tokens + cache_read + cache_creation as
    prompt_tokens, output 0; cache fields preserved when >0 (`:26-51`).
  - `content_block_start`: `server_tool_use` → remember
    `state.serverToolBlockIndex` and SKIP (built-in tools handled upstream);
    `text` → mark textBlockStarted; `tool_use` → allocate
    `toolCallIndex++`, restore name via `state.toolNameMap`, emit
    `tool_calls:[{index,id,type:"function",function:{name,arguments:""}}]`
    chunk, store in `state.toolCalls` keyed by block index (`:53-79`).
  - `content_block_delta`: skipped for serverToolBlockIndex; `text_delta`→
    `{content}`; `thinking_delta`→`{reasoning_content}` (NO `<think>`
    markers, `:87-90`); `input_json_delta`→append to that tool call's
    `function.arguments` AND emit `{tool_calls:[{index,id,function:
    {arguments: partial_json}}]}` (`:91-103`).
  - `content_block_stop`: clears block flags; resets serverToolBlockIndex
    (`:107-116`).
  - `message_delta`: merge usage — input/cache fall back to message_start
    values, output_tokens from delta; `prompt_tokens = input + cacheRead +
    cacheCreate`; on `delta.stop_reason`: convert via `toOpenAIFinish`,
    `stop_reason==="refusal"` with `stop_details.explanation` first emits a
    `{content: explanation}` chunk (Anthropic refusal surfaced as text,
    `:149-152`); emit final chunk with finish_reason + `usage` built by
    `toOpenAIUsage(...,"claude")`; set `finishReasonSent` (`:118-169`).
  - `message_stop`: if no finish sent, emit finish chunk with
    `toolCalls.size>0 ? "tool_calls" : "stop"` + usage
    `{prompt_tokens: input_tokens, completion_tokens: output_tokens,
    total_tokens: sum}` (`:172-186`).
- **Chunk factory:** `buildChunk` → `{id:"chatcmpl-"+messageId, created:
  now, model, choices:[{index:0, delta, finish_reason}]}`
  (`concerns/chunk.js`).
- **Error cases:** `chunk` falsy → null. Unknown event types ignored.
- **Verification status:** VERIFIED.

---

## RS-003 — OpenAI → Claude response (streaming)

- **Behavior ID:** RS-003
- **Source:** `open-sse/translator/response/openai-to-claude.js:71-260`.
- **Registered:** `openai→claude` (`:265`).
- **Processing:**
  - Requires `chunk.choices[0]`; returns null otherwise (`:72`).
  - Usage capture: `prompt_tokens`, `completion_tokens`,
    `prompt_tokens_details.cached_tokens`/`cache_creation_tokens` →
    `state.usage{input_tokens = prompt - cached - cacheCreate,
    output_tokens, cache_* when >0}` (`:79-110`).
  - First chunk → `message_start` with `message:{id (chatcmpl- stripped,
    fallback extend_fields.requestId/traceId/`msg_<ts>`), type:"message",
    role:"assistant", model (fallback MODEL_FALLBACK="unknown"), content:[],
    stop_reason:null, usage:{0,0}}` (`:113-136`).
  - Reasoning: `extractReasoningText(delta)` reads `reasoning_content`,
    `reasoning` (string), `reasoning_details[]` (`concerns/reasoning.js`);
    non-empty → close text block, open `thinking` block
    (`content_block_start {type:"thinking", thinking:""}`), emit
    `thinking_delta` (`:138-158`).
  - `delta.content` → close thinking block, open `text` block, emit
    `text_delta` (`:160-180`).
  - `delta.tool_calls`: block opens ONLY when `tc.id` present AND index not
    seen (idempotent vs GLM/fireworks repeated id+null-name chunks,
    `:187-211`); name stripped of legacy `"proxy_"` prefix (defensive,
    `:11,196-199`); arguments are BUFFERED per index, not streamed — at
    finish, `sanitizeToolArgs` parses and fixes `Read` tool params
    (limit/offset numeric coercion, limit clamp 1..2000, `pages` only for
    `*.pdf` matching `^\d+(-\d+)?$`) then emits ONE `input_json_delta` with
    the full sanitized JSON + `content_block_stop` (`:14-47, 213-244`).
  - `finish_reason` → close blocks, emit buffered tool deltas + stops,
    `message_delta{delta:{stop_reason: fromOpenAIFinish}, usage}` then
    `message_stop` (`:225-257`).
- **Outputs:** Anthropic SSE event objects `{type, ...}` — serialized by
  `formatSSE` as `event: <type>\ndata: <json>`.
- **Error cases:** Malformed tool args JSON → `sanitizeToolArgs` returns
  original string.
- **Edge cases:** `finish_reason` may arrive with usage already tracked;
  usage injected by stream.js estimate when absent.
- **Verification status:** VERIFIED.
- **OpenProxy comparison:** `src/core/translator/response/openai_to_claude.rs`.

---

## RS-004 — Gemini → OpenAI response (streaming)

- **Behavior ID:** RS-004
- **Source:** `open-sse/translator/response/gemini-to-openai.js:41-156`.
- **Registered:** `gemini`, `gemini-cli`, `antigravity`, `vertex` → openai
  (`:159-162`).
- **Processing:**
  - Unwraps `chunk.response || chunk` (Antigravity envelope, `:45`); needs
    `candidates[0]`.
  - First chunk → `{role:"assistant"}` delta; `messageId =
    responseId||msg_<ts>`; `model = modelVersion||state.model||"gemini"`;
    `functionIndex=0` (`:53-59`).
  - Per `content.parts[]` (`:62-129`):
    - `thoughtSignature`/`thought_signature` string → stored as
      `state.pendingThoughtSignature`; standalone signature parts (no text,
      no functionCall) skipped but signature kept for next call (`:64-78`).
    - `part.thought===true` → reasoning_delta; other `part.text` → content
      delta (`:99-105`).
    - `part.functionCall` → `emitFunctionCall` (`:17-38`): name restored via
      `state.toolNameMap`, `callId = functionCall.id ||
      "<name>-<ts>-<idx>"`, arguments `JSON.stringify(args||{})`, index from
      `state.functionIndex++`; emits tool_call chunk AND stores the
      signature via `storeGeminiThoughtSignature(callId, sig, sessionId,
      model)` for later request-side replay; uses SEPARATE
      `state.geminiToolCallCount` (NOT `state.toolCalls` — avoids clobbering
      downstream Claude block metadata, `:33-36`).
    - `inlineData`/`inline_data` → `{images:[{type:"image_url",
      image_url:{url: data:<mime>;base64,<data>}}]}` delta (mime default
      `image/png`) (`:115-128`).
  - `usageMetadata` (or `chunk.usageMetadata`) → `toOpenAIUsage(...,
    "gemini")` (`:133-135`).
  - `candidate.finishReason` → `toOpenAIFinish`; `STOP` upgraded to
    `tool_calls` when `geminiToolCallCount>0`; final chunk carries
    `state.usage` (`:138-153`).
- **Verification status:** VERIFIED.

---

## RS-005 — OpenAI → OpenAI Responses API response (streaming)

- **Behavior ID:** RS-005
- **Source:** `open-sse/translator/response/openai-responses.js:50-176`
  (`openaiToOpenAIResponsesResponse`), helpers `:179-496`.
- **Registered:** `openai→openai-responses` response (`:707`).
- **Processing:** Chat Completions chunks → Responses SSE events
  `{event:"response.*", data}` with `sequence_number` monotonic (`:64-70`).
  - First chunk → `response.created` + `response.in_progress` with
    `response:{id:"resp_"+chunk.id||resp_<ts>, object:"response",
    created_at, status:"in_progress", output:[]}` (`:77-103`).
  - Reasoning text (`reasoning_content`/`reasoning`/`reasoning_details`,
    plus literal `<think>`/`</think>` tags inside `delta.content`) →
    `response.output_item.added{item:type:"reasoning"}`,
    `response.reasoning_summary_part.added`,
    `response.reasoning_summary_text.delta` events; closed by
    `…text.done`, `…part.done`, `response.output_item.done` with buffered
    summary text (`:106-142, 179-247`). `<think>` inside content switches
    mode; `</think>` closes reasoning and resumes text (`:116-130`).
  - `delta.content` → message item lifecycle: `output_item.added
    {type:"message", role:"assistant"}` → `content_part.added
    {type:"output_text"}` → `output_text.delta` per chunk, text buffered in
    `state.msgTextBuf[idx]` (`:249-284`).
  - `delta.tool_calls` → closes reasoning+message first; per call waits for
    BOTH `id` and `name` before emitting `output_item.added` (id may be
    split across chunks); type is `function_call` or `custom_tool_call`
    (when name ∈ `state.customToolNames`); id = `fc_<callId>`/`ctc_<callId>`;
    argument fragments → `function_call_arguments.delta` only for
    function_call (custom input buffered, NOT streamed — emitted once at
    close after JSON-unwrap) (`:146-152, 339-385`).
  - `finish_reason` → close all open items; if `state.responsesUsage`
    present (or upstream format is NOT openai — pivot second hop where the
    terminal `null` chunk never arrives) emit `response.completed` now;
    else set `completionPending` and wait for usage trailer or flush /
    3s watchdog (`PENDING_COMPLETION_FLUSH_MS`, `stream.js:31,463-470`)
    (`:155-173`).
  - `response.completed` payload: full Response object with `output` =
    items recorded from `output_item.done` (ordered by output_index —
    required by Copilot CLI / SDK final-response helpers, #4307) and
    `usage` in Responses shape when known (`:437-478`).
  - `chunk===null` (flush) → `flushEvents`: close message/reasoning/tool
    items then `sendCompleted` (`:480-496`).
  - `toResponsesUsage` (`:27-48`): input/output tokens required and
    >0 else null; cached/reasoning details mapped.
- **Outputs:** `{event, data}` pairs serialized by `formatSSE` as
  `event: <type>\ndata: <json>`.
- **Error cases:** `response.failed`/`error` event TYPES from upstream are
  handled on the REVERSE translator (RS-006); here a chat chunk with
  `choices` empty only contributes usage.
- **Verification status:** VERIFIED.
- **OpenProxy comparison:** `src/core/translator/response/openai_responses.rs`.

---

## RS-006 — OpenAI Responses API → OpenAI response (streaming, reverse)

- **Behavior ID:** RS-006
- **Source:** `open-sse/translator/response/openai-responses.js:510-704`.
- **Registered:** `openai-responses→openai` response (`:708`).
- **Processing:** Responses SSE events → chat.completion.chunk:
  - `response.output_text.delta` → `{content: delta}` (`:554-562`).
  - `response.output_item.added` with `function_call`/`custom_tool_call` →
    assign chat `index` via `state.respToolChatIndex` keyed by
    `item.id||item_id||call_id` (parallel calls stay separate, `:574-598`).
  - `response.function_call_arguments.delta` /
    `response.custom_tool_call_input.delta` → routed by `item_id` to the
    right index; fallback = last index (`:602-614`).
  - `response.output_item.done` for calls → emit full `arguments` ONCE only
    if no deltas were seen for that index (`:619-634`).
  - `response.completed`/`response.done` → usage extracted
    (`input_tokens`/`prompt_tokens`, `output_tokens`/`completion_tokens`,
    `input_tokens_details.cached_tokens` → `buildUsage`) then final chunk
    with `finish_reason = tool_calls if any call seen else stop` + usage
    (`:637-670`).
  - `error`/`response.failed` → dedup via `finishReasonSent`; emits a chunk
    `{content:"[Error] <message>"}` with finish `stop` (`:673-690`).
  - `response.reasoning_summary_text.delta` → `reasoningDelta` →
    `{reasoning_content}` (`:693-700`).
  - `chunk===null` flush → final finish chunk if not sent (`:511-531`).
- **Verification status:** VERIFIED.

---

## RS-007 — Non-streaming response translation (separate path!)

- **Behavior ID:** RS-007
- **Source:** `open-sse/handlers/chatCore/nonStreamingHandler.js:97-232`.
- **Trigger:** `!stream` requests after executor returns
  (`chatCore.js:530-534`).
- **Processing:**
  - Same format → body returned as-is (`:98`).
  - `targetFormat==="openai" && sourceFormat==="openai-responses"` →
    `openAICompletionToResponses` (`:33-92`): reasoning_content→reasoning
    item, text→message item, tool_calls→function_call/custom_tool_call
    items (`id:"fc_"/"ctc_"+tc.id`, custom input unwrapped), usage mapped;
    `status` = "completed" (or finish_reason passthrough in sseToJson
    variant `:75`).
  - `targetFormat==="openai" && sourceFormat==="claude"` →
    `openAICompletionToClaudeMessage` (`concerns/claudeMessage.js`; ported
    to `rust/translator-concerns`, diff-verified): builds
    Anthropic `message` object — thinking block from
    `reasoning_content`/`provider_specific_fields.reasoning_content`/
    `reasoning` string, text block, tool_use blocks (args parsed, invalid→
    `{}`), `stop_reason` via `fromOpenAIFinish`, usage
    input/output_tokens.
  - `targetFormat` gemini-family → converts Gemini body to CHAT format
    (note direction: provider returned Gemini shape, client gets OpenAI —
    `:110-168`): thought parts→`reasoning_content`, functionCall→tool_calls
    with `call_<name>_<ts>_<n>` ids, inlineData→markdown `![](data:…)` in
    text (!), finishReason lowercased, STOP→tool_calls upgrade, usage
    prompt = promptTokenCount + thoughtsTokenCount.
  - `targetFormat==="claude"` → Claude body to chat (`:171-224`): strips
    ```json fences from text blocks (!), thinking→reasoning_content,
    tool_use→tool_calls, end_turn→stop, tool_use→tool_calls, usage
    input/output_tokens. Early-returns body unchanged when it already has
    `choices` or non-array `content` (some providers answer OpenAI shape on
    Claude transport, `:181`).
  - `targetFormat==="ollama"` → `ollamaBodyToOpenAI`.
- **Post-processing (all formats):** decloak tool names first
  (`decloakToolNames(responseBody, toolNameMap)`); fix
  `finish_reason!=="tool_calls"` when tool_calls present; ensure
  `object:"chat.completion"`+`created` (skipped for claude message /
  responses objects); strip `prompt_filter_results`,
  `content_filter_results`; `usage = filterUsageForFormat(
  addBufferToUsage(usage), sourceFormat)`; delete `reasoning_content` ONLY
  when `content` non-empty (`:282-335`).
- **Verification status:** VERIFIED — note asymmetries vs streaming path
  (e.g. non-stream Gemini images become markdown, not image_url parts).

---

## RS-008 — Forced SSE→JSON conversion

- **Behavior ID:** RS-008
- **Source:** `open-sse/handlers/chatCore/sseToJsonHandler.js:115-183`
  (`parseSSEToOpenAIResponse`), `:189-380` (`handleForcedSSEToJson`);
  `transformer/streamToJsonConverter.js:49` (`convertResponsesStreamToJson`).
- **Trigger:** Provider forces streaming (`forceStream` quirk or
  Responses-format upstream) but client wants JSON
  (`chatCore.js:524-527`).
- **Processing:**
  - Responses-provider SSE → `convertResponsesStreamToJson` assembles the
    full Responses object; returned as-is for `openai-responses` clients,
    else converted per source format (gemini-family gets synthetic
    candidates envelope, claude via `openAICompletionToClaudeMessage`,
    else chat.completion) (`sseToJsonHandler.js:206-300`).
  - Chat SSE → `parseSSEToOpenAIResponse`: accumulate `delta.content`,
    reasoning via `extractReasoningText` (aliases included), tool_calls by
    index (name/arguments CONCATENATED — note: `existing.function.name +=
    tc.function.name` assumes name arrives whole once), finish_reason,
    last usage; `chunk.error` → `{error}` result preserving upstream status
    400-599 (`:115-183`).
  - reasoning_content stripped when content non-empty; usage re-attached
    explicitly (known drop bug worked around, `:349`).
- **Verification status:** VERIFIED.

---

## RS-009 — Usage extraction & finish-reason mapping (shared)

- **Behavior ID:** RS-009
- **Source:** `open-sse/translator/concerns/usage.js` (`toOpenAIUsage`,
  `USAGE_EXTRACTORS`), `concerns/finishReason.js` (`toOpenAIFinish`,
  `fromOpenAIFinish`), `utils/usageTracking.js` (`extractUsage`,
  `mergeUsage`, `estimateUsage`, `addBufferToUsage`,
  `filterUsageForFormat` — not fully read).
- **Usage extractors (raw provider usage → OpenAI usage):**
  - claude: prompt = input + cache_read + cache_creation; completion =
    output; cached/cacheCreation → `prompt_tokens_details`.
  - gemini: prompt = promptTokenCount; completion = candidatesTokenCount +
    thoughtsTokenCount (candidates derived `total - prompt - thoughts` when
    0); cached = cachedContentTokenCount; reasoning = thoughtsTokenCount →
    `completion_tokens_details.reasoning_tokens`.
  - kiro/ollama/commandcode variants per file.
  - `buildUsage` only adds `*_details` when >0.
- **Finish mapping `toOpenAIFinish`:** claude end_turn→stop,
  max_tokens→length, tool_use→tool_calls, stop_sequence→stop,
  refusal→content_filter; gemini STOP→stop, MAX_TOKENS→length,
  SAFETY/RECITATION/BLOCKLIST/PROHIBITED_CONTENT→content_filter,
  MALFORMED_FUNCTION_CALL/UNEXPECTED_TOOL_CALL/OTHER→stop (documented:
  retried via empty-content failover, not mapped distinctly); kiro/ollama
  tool_calls/tool_use→tool_calls, length/max_tokens→length; commandcode
  per-table; default passthrough (`finishReason.js:6-46`).
- **`fromOpenAIFinish` (openai→claude):** stop→end_turn, length→max_tokens,
  tool_calls→tool_use, content_filter→refusal, default→end_turn
  (`:48-62`). Used by openai→claude response translator AND
  `openAICompletionToClaudeMessage`.
- **Verification status:** VERIFIED for tables; `usageTracking.js`
  estimate/buffer/filter internals PARTIAL (not fully read — estimateUsage
  heuristic and addBufferToUsage buffer size UNKNOWN).
- **Unresolved questions:** `estimateUsage` formula; `addBufferToUsage`
  padding amount; `filterUsageForFormat` per-format field whitelist.
