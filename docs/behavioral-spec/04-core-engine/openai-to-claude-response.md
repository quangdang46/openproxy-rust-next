# openai-to-claude-response — behavioral spec

Source: `js/9router/open-sse/translator/response/openai-to-claude.js`
(265 lines).
Port: `rust/openai-to-claude-response` (RUST_PASS).
Registers OPENAI → CLAUDE (response direction; the request direction is a
separate unit, `request/openai-to-claude.js`).

## Contract

`openaiToClaudeResponse(chunk, state)` → an ARRAY of Claude streaming
events (`message_start`, `content_block_start`, `content_block_delta`,
`content_block_stop`, `message_delta`, `message_stop`) or `null`; mutates
`state` in place. Staged oracle:
`(chunk, state, { now }) → { response, state }`; `entropy.now` replaces
every `Date.now()` — both `msg_${Date.now()}` fallbacks in the
messageId resolution (initial `chunk.id?.replace("chatcmpl-", "")` result
and the `extend_fields.requestId/traceId` fallback).

Early return: `!chunk || !chunk.choices?.[0]` → `null` (before any state
work). `results.length === 0` at the end → `null`.

State fields: `messageStartSent`, `messageId`, `model`, `nextBlockIndex`,
`textBlockStarted`, `textBlockIndex`, `textBlockClosed`,
`thinkingBlockStarted`, `thinkingBlockIndex`, `usage`, `finishReason`,
`toolCalls` (**Map**, keyed by `tool_call.index ?? 0`, value
`{id, name, blockIndex}`), `toolArgBuffers` (**Map**, lazily created,
keyed by the same index, value = concatenated raw argument string).

## Behavior

1. **Usage tracking** (before message_start, every chunk): when
   `chunk.usage` is a non-null object — `prompt_tokens` /
   `completion_tokens` read with `typeof === "number" ? v : 0` (NOT `n()`);
   `cached_tokens` / `cache_creation_tokens` read via
   `prompt_tokens_details?.x` (no typeof guard on the details object
   itself — `?.` only); `input_tokens = prompt - cacheRead - cacheCreate`
   (can go negative); `state.usage = {input_tokens, output_tokens}`;
   `cache_read_input_tokens` / `cache_creation_input_tokens` added ONLY
   when `> 0`. Non-object `usage` (array/string/number/null) is skipped.
2. **message_start** (first chunk only, `!state.messageStartSent`):
   sets `messageStartSent`, `messageId`, `model`, `nextBlockIndex = 0`.
   `messageId = chunk.id?.replace("chatcmpl-", "") || msg_<now>`; then if
   falsy OR `=== "chat"` OR `length < 8` →
   `extend_fields?.requestId || extend_fields?.traceId || msg_<now>`.
   `model = chunk.model || MODEL_FALLBACK`. Emits `message_start` with
   `message.usage = {input_tokens:0, output_tokens:0}`.
3. **Reasoning**: `extractReasoningText(delta)` (inlined —
   `reasoning_content` non-empty string wins, else `reasoning`, else
   concatenated `reasoning_details[]` `.text`/`.content` strings). When
   truthy: `stopTextBlock` first; lazily starts a thinking block
   (`thinkingBlockIndex = nextBlockIndex++`,
   `content_block: {type:"thinking", thinking:""}`), then emits
   `thinking_delta` with the raw string (no coercion).
4. **Content**: `delta?.content` truthy → `stopThinkingBlock`; lazily
   starts a text block (`textBlockIndex = nextBlockIndex++`,
   `content_block: {type:"text", text:""}`, `textBlockClosed=false`),
   then `text_delta` with `delta.content` verbatim (non-string values
   pass through).
5. **Tool calls**: `delta?.tool_calls` truthy → `for (const tc of
   delta.tool_calls)` (non-iterable container throws V8
   `delta.tool_calls is not iterable`; string iterates chars). Per `tc`:
   `idx = tc.index ?? 0` (null/undefined → 0; `""`/`false` kept — Map
   SameValueZero keys). If `tc.id` truthy AND `!toolCalls.has(idx)`:
   stop thinking+text blocks, `blockIndex = nextBlockIndex++`,
   `toolCalls.set(idx, {id, name: tc.function?.name || "", blockIndex})`;
   emitted `content_block_start` uses `name` with `proxy_` prefix
   stripped (`CLAUDE_OAUTH_TOOL_PREFIX`), `input: {}`.
   Then if `tc.function?.arguments` truthy: `toolInfo =
   toolCalls.get(idx)`; only when truthy, lazily create
   `state.toolArgBuffers = new Map()` and append
   `(get(idx) || "") + arguments` — string concat coerces non-strings.
6. **Finish** (`choice.finish_reason` truthy): stop thinking+text
   blocks; `for (const [idx, toolInfo] of state.toolCalls)` — iterates
   Map insertion order; for each, `buffered =
   state.toolArgBuffers?.get(idx)`; when truthy emit
   `content_block_delta` `input_json_delta` with
   `sanitizeToolArgs(toolInfo.name, buffered)` (JSON.parse → strip
   `proxy_` → `Read` gets `sanitizeReadArgs`: numeric-string
   `limit`/`offset` coerced, `limit` clamped to ≤2000 and `<1` deleted,
   `offset <0` → 0, `pages` deleted unless `isValidPdfPagesArg`
   (file_path string ending `.pdf` case-insensitive + pages matching
   `^\d+(-\d+)?$`); parse failure returns the raw string); then
   `content_block_stop`. Sets `state.finishReason`, emits
   `message_delta` with `stop_reason = fromOpenAIFinish(reason,
   "claude")` (stop→end_turn, length→max_tokens, tool_calls→tool_use,
   content_filter→refusal, else the raw reason) and `usage =
   state.usage || {input_tokens:0, output_tokens:0}` (same object
   reference), then `message_stop`.
7. Block-stop helpers: `stopThinkingBlock` emits `content_block_stop`
   with `thinkingBlockIndex` when `thinkingBlockStarted`; `stopTextBlock`
   requires `textBlockStarted && !textBlockClosed`, sets
   `textBlockClosed=true` BEFORE pushing the stop event, then clears
   `textBlockStarted`.

## Port notes

- `?.` and `??` chains reproduce V8 error strings exactly
  (`Cannot read properties of null/undefined`, `X is not iterable`,
  `state.toolCalls.METHOD is not a function`, `Cannot create property …
  on number`, …) — catalogued in `cases.jsonl` (50 recorded throws).
- `for (const [idx, toolInfo] of state.toolCalls)` destructuring
  failures report V8's literal `.for is not iterable` (the for-of head
  pattern text), NOT the offending value — `oc_destructure` takes the
  label explicitly.
- Map/Set state values cross as `$map`/`$set` markers; `revive.mjs`
  restores them on the binary-wire path.
- Array/Map/Set/Date `state` itself and wire-unencodable args delegate
  to `.openai-to-claude.orig.js` (named-prop-on-array limitation).
- No object-identity aliasing: `message_delta.usage` references
  `state.usage`, but state.usage is only ever reassigned (never mutated
  after emission), so no getter bridge is needed (unlike
  claude-to-openai's shared toolCall).
