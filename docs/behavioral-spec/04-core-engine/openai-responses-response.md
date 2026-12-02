# openai-responses-response — behavioral spec

Source: `js/9router/open-sse/translator/response/openai-responses.js`
(708 lines). Port: `rust/openai-responses-response` (RUST_PASS).
Two exports, both response-direction:

- `openaiToOpenAIResponsesResponse(chunk, state)` — Chat Completions SSE
  chunk → Responses API SSE events (`register(OPENAI, OPENAI_RESPONSES)`).
  Returns an array of `{event, data}`; `null` chunk flushes.
- `openaiResponsesToOpenAIResponse(chunk, state)` — Responses API SSE
  event → Chat Completions chunk (`register(OPENAI_RESPONSES, OPENAI)`).
  Returns a `chat.completion.chunk` or `null`; `null` chunk flushes.

Staged contract: `(chunk, state[, entropy]) -> { response, state }`.
`entropy.now` (adapter supplies `Date.now()`) replaces every `Date.now()`
in direction B: `chatcmpl-<now>` ids, `Math.floor(now/1000)` created,
`call_<now>` fallback tool-call ids. Direction A has no entropy.

## Direction A — OpenAI chunk → Responses events

Events are `{event, data}` pairs; `data.sequence_number` is a per-state
monotonic `++state.seq` stamped by `emit`.

1. **`null` chunk** → `flushEvents(state)`: if `!state.completedSent`,
   close all open messages (`for i in state.msgItemAdded`), close
   reasoning, close all tool calls (`for i in state.funcCallIds`), then
   `sendCompleted`. Else `[]`.
2. **Usage capture** happens BEFORE the choices guard: `toResponsesUsage`
   accepts `input_tokens`/`prompt_tokens` + `output_tokens`/
   `completion_tokens` integer pairs; rejects missing or
   `input+output <= 0` (zeroed placeholders on every chunk must not freeze
   `response.completed`). Stores under **`state.responsesUsage`** (NOT
   `state.usage` — the stream layer owns that for cost accounting).
   Cached/reasoning token details ride along only when integer.
3. **Empty `choices`** → `[]`, or `flushEvents` when
   `state.completionPending && state.responsesUsage`.
4. **First chunk** (`!state.started`): `responseId =
   chunk.id ? "resp_"+chunk.id : state.responseId`; emits
   `response.created` + `response.in_progress` with the in_progress
   response shell.
5. **Reasoning**: `extractReasoningText(delta)` (vendor shapes:
   reasoning_content / reasoning / reasoning_details). `<think>` opens
   reasoning (`state.inThinking`), `</think>` splits and closes it; if
   `inThinking`, remaining content is buffered as reasoning and the
   function returns early. Plain text content auto-closes open reasoning
   (upstreams using `reasoning_content` never send `</think>`).
6. **Text** (`emitTextContent`): lazy per-index `msg_<respId>_<idx>`
   item; emits `response.output_item.added` (message),
   `response.content_part.added`, `response.output_text.delta` per chunk
   with `logprobs: []`; accumulates `state.msgTextBuf[idx]`.
7. **Tool calls**: `closeReasoning` + `closeMessage` first. `emitToolCall`
   stores `funcNames[tcIdx]`/`funcCallIds[tcIdx]` and waits for BOTH call
   id and function name before announcing the item (providers split them
   across chunks) — emits `response.output_item.added` with
   `fc_<callId>`/`ctc_<callId>` id and `function_call` vs
   `custom_tool_call` type decided by `state.customToolNames.has(name)`
   (real `Set`). Function-call argument deltas stream live
   (`response.function_call_arguments.delta`) EXCEPT custom tools, whose
   input is buffered raw and emitted once at close (JSON `{"input":"…"}`
   wrapper unwrapped by `extractCustomToolInput`).
8. **`closeMessage`/`closeToolCall`** emit the `*.done` events with the
   full buffered text/args and `response.output_item.done`, then
   `recordCompletedOutputItem` into `state.completedOutputItems` — a real
   `Map` keyed by `Number.isInteger ? n : parseInt(n,10)||0`.
9. **`finish_reason`**: closes everything, then `sendCompleted` — BUT
   only if `state.responsesUsage` already known OR the flush will reach
   us (`state.targetFormat === "openai"`, i.e. direct
   openai:openai-responses route). On a pivot second hop the terminal
   null is dropped upstream so `flushEvents` never runs — deferring
   there would swallow `response.completed`; set
   `state.completionPending = true` instead and wait for usage/flush.
10. **`sendCompleted`**: guarded by `completedSent`; emits
    `response.completed` with `response.output =
    collectCompletedOutputItems` (Map sorted by output_index — so
    `response.completed` repeats every done item; clients building final
    results from the terminal event see non-empty turns, issue #4307) and
    `usage` spread only when `responsesUsage` set.

## Direction B — Responses event → OpenAI chunk

`buildChunk({id,created,model}, delta, finishReason)` shapes every output
(`chat.completion.chunk`, model `state.model || "unknown"`).

1. **Init** (`!state.started`): `chatId = "chatcmpl-"+now`,
   `created = floor(now/1000)`, `toolCallIndex = 0`,
   `currentToolCallId = null`, `respToolChatIndex = new Map()`,
   `respToolArgsEmitted = new Set()` (`??=` — lazily created for callers
   that build their own state).
2. **`null` chunk** (flush): null when `finishReasonSent || !started`;
   else finish_reason = `toolCallIndex>0 || currentToolCallId ?
   "tool_calls" : "stop"`, `finishReasonSent=true`, emits final chunk with
   `state.usage` attached if object.
3. **`response.output_text.delta`** → `{content: delta}` chunk (empty
   delta → null). `response.output_text.done` → null.
4. **`response.output_item.added`** for `function_call` /
   `custom_tool_call`: `currentToolCallId = item.call_id ||
   "call_"+now`; index assigned HERE (not on done) keyed by
   `item.id || item_id || currentToolCallId` in `respToolChatIndex` —
   duplicate `added` (retry) reuses the index. Emits tool_calls chunk
   `{index, id, type:"function", function:{name, arguments:""}}`.
5. **Argument deltas** (`function_call_arguments.delta` /
   `custom_tool_call_input.delta`): routed by `item_id` through
   `respToolChatIndex`; unknown → `max(0, toolCallIndex-1)`. Empty delta
   → null. Adds idx to `respToolArgsEmitted`.
6. **`response.output_item.done`** for the two tool types: emits
   `item.arguments` once ONLY if non-empty string AND idx not already in
   `respToolArgsEmitted` (some upstreams send complete args only here).
7. **`response.completed`/`response.done`**: usage →
   `input_tokens||prompt_tokens||0`,
   `output_tokens||completion_tokens||0`, cache from
   `input_tokens_details?.cached_tokens || cache_read_input_tokens || 0`
   via `buildUsage` (input_tokens already includes cached). Then final
   chunk with finish_reason (if not sent) + `state.usage`.
8. **`error`/`response.failed`**: null when `finishReasonSent`; else
   `state.error = error`, `finishReasonSent = true`, emits chunk with
   `content: "[Error] "+(error.message || JSON.stringify(error))`,
   finish_reason `"stop"`. `chatId`/`created` fall back to `now` here.
9. **`response.reasoning_summary_text.delta`** → chunk via
   `reasoningDelta(delta)` (`reasoning_content` field).
10. **Anything else** → null. `currentToolCallId` is intentionally
    sticky so a flush still finishes as `tool_calls`.

## Wire/state notes

`state.completedOutputItems` (Map), `state.customToolNames` (Set),
`state.respToolChatIndex` (Map), `state.respToolArgsEmitted` (Set) cross
the bridge as `$map`/`$set` markers; the adapter `revive()`s them. `for
in` enumeration over `msgItemAdded`/`funcCallIds` uses JS key order —
port sorts string keys numerically-aware per V8 semantics. Rust errors
propagate — no JS fallback after migration.
