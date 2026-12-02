# claude-to-openai-response — behavioral spec

Source: `js/9router/open-sse/translator/response/claude-to-openai.js`
(196 lines).
Port: `rust/claude-to-openai-response` (RUST_PASS).
Registers CLAUDE → OPENAI (response direction; the request direction lives
in `rust/claude-to-openai`).

## Contract

`claudeToOpenAIResponse(chunk, state)` → an ARRAY of
`chat.completion.chunk` objects or `null` (empty `results` → `null`);
mutates `state` in place. Staged oracle:
`(chunk, state, { now }) → { response, state }`; `entropy.now` replaces
every `Date.now()` — the `msg_<now>` message_id fallback AND the per-chunk
`created` seconds inside `createChunk` (the original calls `Date.now()`
once per emitted chunk).

State fields: `messageId`, `model`, `toolCallIndex`, `usage`,
`finishReason`, `finishReasonSent`, `textBlockStarted`,
`thinkingBlockStarted`, `serverToolBlockIndex`, `toolCalls` (**Map**,
keyed by Claude content-block `index`), `toolNameMap` (**Map**, written
by the request translator — read-only here).

## Behavior

1. `!chunk` → `null` (before any state work; `entropy.now` is NOT
   evaluated for falsy chunks in the port — the staged wrapper evaluates
   it eagerly like the other response ports).
2. `event = chunk.type`; unmatched types → `null`.
3. **message_start**: `state.messageId = chunk.message?.id ||
   `msg_${Date.now()}`` (falsy id → fallback; `0`/`""` included);
   `state.model = chunk.message?.model` (may be `undefined` — key is
   still written); `state.toolCallIndex = 0`. When `message.usage` is a
   non-null object: `input_tokens`/`cache_read_input_tokens`/
   `cache_creation_input_tokens` coerced via `typeof === "number" ? v : 0`
   (NOT the `n()` helper); `prompt_tokens = input+cacheRead+cacheCreate`;
   `state.usage = {prompt_tokens, completion_tokens:0, total_tokens:
   prompt_tokens, input_tokens, output_tokens:0}`; `cache_read` /
   `cache_creation` keys added ONLY when `> 0`. Emits one chunk
   `{role:"assistant"}` delta.
4. **content_block_start**: `block?.type === "server_tool_use"` →
   `state.serverToolBlockIndex = chunk.index`, no output. `"text"` →
   `state.textBlockStarted = true`. `"tool_use"` →
   `toolCallIndex = state.toolCallIndex++` (postfix — ToNumber on the old
   value, so `"3"` yields numeric `3`); `toolName =
   state.toolNameMap?.get(block.name) || block.name` (Map `.get` requires
   a real Map — non-Map `toolNameMap` falls back to `block.name`);
   `state.toolCalls.set(chunk.index, toolCall)` where toolCall =
   `{index: toolCallIndex, id: block.id, type:"function",
   function:{name: toolName, arguments:""}}`. Emits one chunk with
   `delta.tool_calls:[toolCall]` — **the same object reference** stored
   in the Map (see Port notes).
5. **content_block_delta**: `chunk.index === state.serverToolBlockIndex`
   → skip entirely (strict equality — `"0"` does NOT match `0`).
   `delta.type === "text_delta" && delta.text` (truthy) → content chunk.
   `"thinking_delta" && delta.thinking` → `reasoningDelta(thinking)` →
   `{reasoning_content}` (no `<think>` markers in content).
   `"input_json_delta" && delta.partial_json` → `toolCall =
   state.toolCalls.get(chunk.index)`; truthy → `toolCall.function.
   arguments += partial_json` (string concat on whatever is there) and
   emits `{index: toolCall.index, id: toolCall.id, function:
   {arguments: partial_json}}` — a FRESH object, not the shared one.
   Falsy `partial_json` or missing toolCall → no output.
6. **content_block_stop**: `chunk.index === state.serverToolBlockIndex`
   → `serverToolBlockIndex = -1`, no output. Otherwise
   `textBlockStarted = thinkingBlockStarted = false`, no output.
7. **message_delta**: when `chunk.usage` is a non-null object —
   `input_tokens`: number→v else `prev.input_tokens || 0`;
   `output_tokens`: number→v else **0** (never falls back);
   `cache_read`/`cache_creation`: number→v else `prev.X || 0`.
   `prompt = input+cacheRead+cacheCreate`;
   `state.usage = {prompt_tokens:prompt, completion_tokens:output,
   total_tokens:prompt+output, input_tokens, output_tokens}` + cache keys
   only when `> 0`. `prev = state.usage || {}` — non-object `state.usage`
   still works via `|| {}` fallback reads (`prev.input_tokens` on `5`
   → undefined → `|| 0`).
   When `chunk.delta?.stop_reason` truthy: `state.finishReason =
   toOpenAIFinish(stop_reason, "claude")` (`end_turn→"stop"`,
   `max_tokens→"length"`, `tool_use→"tool_calls"`,
   `stop_sequence→"stop"`, `refusal→"content_filter"`, default→`"stop"`).
   `refusal` + truthy `delta.stop_details?.explanation` → content chunk
   with the explanation text FIRST. Then final chunk `{}` delta +
   finish_reason; when `state.usage` truthy → `finalChunk.usage =
   toOpenAIUsage({input_tokens: state.usage.input_tokens || 0,
   output_tokens: state.usage.output_tokens || 0,
   cache_read_input_tokens: state.usage.cache_read_input_tokens,
   cache_creation_input_tokens: state.usage.cache_creation_input_tokens},
   "claude")`. `state.finishReasonSent = true`.
8. **message_stop**: only when `!state.finishReasonSent` —
   `finishReason = state.finishReason || (state.toolCalls?.size > 0 ?
   "tool_calls" : "stop")`. Emits `{...createChunk({}, finishReason),
   ...usageObj}` where `usageObj` exists only when `state.usage` is an
   object: `{usage:{prompt_tokens: input||0, completion_tokens:
   output||0, total_tokens: input+output}}` (reads `input_tokens`/
   `output_tokens` fields — NOT prompt/completion). `finishReasonSent =
   true`.
9. Return `results.length > 0 ? results : null`.

## Port notes

- `toolCalls`/`toolNameMap` Map reads/writes via `$map` markers +
  SameValueZero key equality; `.size`/`.get`/`.set` modeled on `$map`,
  `$set` (real size), and plain objects (`size` own-prop only — `{}.size`
  is undefined, `state.toolCalls?.size > 0` on `{}` → false).
- **Shared-reference aliasing**: the original's start chunk embeds the
  live `toolCall` object; `input_json_delta` mutates
  `toolCall.function.arguments` and deferred readers see the accumulated
  value (documented JS_ONLY in `concerns/chunk.js` — "Object identity
  cannot cross the Rust bridge"). The JS adapter re-links `arguments` as
  a getter resolving against the current `state.toolCalls` entry (matched
  by static `index`+`id`) at read time.
- Array/Map/Set/Date `state` + wire-unencodable args delegate to
  `.claude-to-openai.orig.js` (named-prop invisibility).
- `state.usage` spread order in message_stop: `{...createChunk(...),
   ...usageObj}` — `usage` key lands at top level AFTER chunk fields.
- Lone-surrogate / exotic values at the `&str` boundary remain a
  documented approximation (same class as prior units).

## Verification

- `rust-anything diff`: **327/327** (291 generated + 36 hand inputs, 36 threw)
- `parity-manual.mjs`: 114/114 vs staged oracle (real Map state)
- `fuzz-parity.mjs`: 20000/20000
- `gate`: all pass except `size` 8.9x (shared JS-semantics toolkit — accepted)
- Consumers: golden-response-stream + claude-refusal-stream +
  claude-thinking-stream-boundaries + golden-translator-concerns +
  claude-cache-budget-single-object (37/37) + bugs-claudeCode-context +
  bugs-openai-bridge + claude-claude-stream-decloak +
  anthropic-gateway-passthrough + openai-responses-usage-pivot
  (23 pass, 3 expected-fail)
