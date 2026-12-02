# kiro-to-claude-response — behavioral spec

Source: `js/9router/open-sse/translator/response/kiro-to-claude.js`
(285 lines).
Port: `rust/kiro-to-claude-response` (RUST_PASS).
Registers KIRO → CLAUDE (response direction, direct route — no OpenAI
pivot). The file also exports `kiroToClaudeNonStreaming`, a defensive
helper for non-streaming callers (ported in the same crate).

## Contract

`kiroToClaudeResponse(chunk, state)` → an ARRAY of Claude streaming
events or `null`; mutates `state` in place. `chunk` may be an OpenAI
`chat.completion.chunk` object OR a string (SSE line: trimmed, `[DONE]`
→ null, `data:` prefix stripped, `JSON.parse` failure → null).
Staged oracle: `(chunk, state, { now }) → { response, state }`;
`entropy.now` replaces every `Date.now()` (`msg_`/`toolu_` fallbacks).

`kiroToClaudeNonStreaming(data)` → the aggregated message object;
staged `(data, { now }) → result`.

## Behavior (streaming)

1. String chunk: `trim()`; empty or `"[DONE]"` → null; strip leading
   `data:` then trim again; `JSON.parse` in try/catch → null on failure.
   Parsed primitives fall through to the `!data || !data.choices?.[0]`
   guard.
2. Guard: `!data || !data.choices?.[0]` → null. `choice =
   data.choices[0]`; `delta = choice.delta || {}`.
3. Usage: `data.usage` truthy AND `typeof === "object"` (arrays enter).
   `prompt_tokens`/`completion_tokens` via `typeof === "number" ? v : 0`.
   `state.usage = {input_tokens: prompt, output_tokens: completion}`;
   `cacheRead = cache_read_input_tokens ?? prompt_tokens_details
   ?.cached_tokens`, `cacheCreation` likewise; each written only when
   `typeof === "number"`.
4. message_start (first chunk): `messageId = (typeof data.id ===
   "string" && data.id.replace("chatcmpl-","")) || msg_<now>` — the
   `typeof` guard means non-string ids skip `.replace` entirely;
   `model = data.model || "kiro"`; `nextBlockIndex = 0`.
5. Reasoning: `delta.reasoning_content || delta.reasoning` truthy →
   stopTextBlock; lazily start thinking block (`nextBlockIndex++`),
   `thinking_delta` with the raw value.
6. Content: `delta.content` truthy → stopThinkingBlock; lazily start
   text block, `text_delta` verbatim.
7. Tool calls: `delta.tool_calls` truthy → **eagerly** creates
   `state.toolCalls`/`state.toolArgBuffers` as `new Map()` when falsy
   (BEFORE the for-of — a non-iterable `tool_calls` still leaves the
   Maps created). Per `tc`: `idx = tc.index ?? 0`; `tc.id` truthy →
   ALWAYS opens a new block (no `.has` dedup — duplicate ids stack),
   name via `restoreToolName(state, tc.function?.name)`; `tool_use`
   block emitted with the SAME restored name. `tc.function?.arguments`
   truthy → `toolCalls.get(idx)` truthy → append
   `(toolArgBuffers.get(idx) || "") + arguments` (JS `+` concat).
8. `restoreToolName(owner, name)`: `raw = name || ""`; `map =
   owner?.toolNameMap || owner?._toolNameMap`; returns `map.has(raw) ?
   map.get(raw) : raw` — only when `typeof map.get === "function"`
   (over the wire: only `$map` markers qualify).
9. Finish (`choice.finish_reason` truthy): stop blocks; `if
   (state.toolCalls)` → `for (const [idx, toolInfo] of
   state.toolCalls)` — buffered args emitted RAW as `input_json_delta`
   (NO sanitizeToolArgs — differs from openai-to-claude), then
   `content_block_stop` per tool; `state.finishReason` set;
   `message_delta` with `stop_reason = convertFinishReason(reason)`
   (**default → "end_turn"**, no passthrough — "weird" reasons map to
   end_turn) and `usage = state.usage || {input_tokens:0,
   output_tokens:0}`; `message_stop`.
10. Empty `results` → null.

## Behavior (non-streaming)

`data?.choices?.[0]` / `choice?.message || {}`; `message.content`
truthy → text block; `Array.isArray(message.tool_calls)` → per `tc`:
`input` = `typeof tc.function?.arguments === "string" ?
JSON.parse(...) : (arguments || {})` inside try/catch → `{}` on any
error; `id = tc.id || toolu_<now>`; name via `restoreToolName(data, …)`
(reads `data.toolNameMap`/`_toolNameMap`, not state). `usage =
data?.usage || {}`; `input_tokens = prompt_tokens || 0`,
`output_tokens = completion_tokens || 0`; cache keys spread only when
`typeof (a ?? b?.c) === "number"` — the emitted value re-reads
`a ?? b.c` with NON-optional `.c` (provably safe: gate guarantees the
details object is non-nullish when reached). `model = data?.model ||
"kiro"`; `stop_reason = convertFinishReason(choice?.finish_reason ||
"stop")`; `id = msg_<now>`.

## Port notes

- `??` RHS laziness matters: `a ?? b.c` must not evaluate `b.c` when `a`
is non-nullish (`kt_nn_lazy`) — the non-streaming cache spreads threw
`Cannot read properties of undefined (reading 'cached_tokens')` before
this was fixed.
- `data?.model || "kiro"`: the `?.` yields undefined for nullish data
  and `||` still applies — a nullish shortcut that skips the fallback is
  a bug (caught by diff).
- V8 error fidelity catalogued in `cases.jsonl` (181 recorded throws):
  `X is not iterable`, `.for is not iterable` (for-of destructure),
  `state.toolCalls.METHOD is not a function`, `Cannot read properties
  of null/undefined`, `Cannot create property … on number`.
- Map state values (`toolCalls`, `toolArgBuffers`, `toolNameMap`,
  `_toolNameMap`) cross as `$map` markers with SameValueZero; `revive`
  restores them on the binary-wire path.
- Array/Map/Set/Date `state` and wire-unencodable args delegate to
  `.kiro-to-claude.orig.js` (named-prop-on-array limitation).
