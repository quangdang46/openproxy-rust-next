# commandcode-to-openai — behavioral spec

Source: `js/9router/open-sse/translator/response/commandcode-to-openai.js` (183 lines).
Port: `rust/commandcode-to-openai` (RUST_PASS, unit 83).
Registers COMMANDCODE → OPENAI.

## Contract

`commandCodeToOpenAIResponse(chunk, state)` → array of `chat.completion.chunk`
or `null`; mutates `state` in place. Staged oracle:
`(chunk, state, { now }) → { response, state }`; `entropy.now` replaces every
`Date.now()` (ensureState `chatcmpl-<ms>` id, `created` seconds,
fallbackToolCallId timestamp).

State fields (all written by `ensureState` on first typed event):
`responseId`, `created`, `model`, `chunkIndex`, `toolIndex`,
`toolIndexById` (**Map**), `openTools` (**Set**, written but never read),
`openText`, `finishReason`, `usage`.

## Behavior

1. `!chunk` → `null`. `chunk.object === "chat.completion.chunk"` → pass
   through unchanged (before any state work).
2. String chunks: `trim()`; empty → null; `data:` prefix stripped + re-trim;
   `[DONE]`/empty → null; `JSON.parse` failure → null (faithful parse).
   Non-string non-object chunks (number/bool) → `typeof !== "object"` → null.
   Objects/arrays without truthy `type` → null.
3. **`ensureState` runs for EVERY event with a truthy `type` — including
   ignored types** (`start`, `start-step`, `reasoning-start`, `text-start`,
   `provider-metadata`, …). First call writes all state fields;
   `state.model = state.model || event.model || "commandcode"`.
   `state.responseId` falsy → full re-init (overwrites existing fields).
4. `text-delta`: `text = event.text || event.delta || ""`; falsy → nothing.
   First chunk (`state.chunkIndex === 0`, strict) gets `role:"assistant"`.
   `state.chunkIndex++`, `state.openText = true`.
5. `reasoning-delta`: `event.text || ""`; delta =
   `reasoningDelta(text, chunkIndex===0)` → `{reasoning_content}` or
   `{role:"assistant", reasoning_content}`.
6. `tool-input-start`: `id = event.id || event.toolCallId ||
   fallbackToolCallId(state.toolIndex)` (`call_<idx>_<now>` or `call_<now>`
   when toolIndex undefined). `toolIndexById.get(id)` miss (`== null`,
   loose) → `idx = state.toolIndex++` (**postfix yields ToNumber(old)** —
   `"7"`→`7`, `null`→`0`, missing→NaN), store `idx` in map.
   `openTools.add(id)`. Delta: optional `role` + `tool_calls:[{index:idx,
   id, type:"function", function:{name: toolName||"", arguments:""}}]`.
7. `tool-input-delta`: `id = event.id || event.toolCallId` (no fallback);
   map miss/`== null` → nothing. Delta `tool_calls:[{index:idx,
   function:{arguments: event.delta || event.inputTextDelta || ""}}]` — no
   id/type/name, no chunkIndex increment.
8. `tool-call`: skip if `toolIndexById.has(toolCallId)` (consolidated dup).
   Else same index allocation; `arguments` = `event.input` when string,
   else `JSON.stringify(event.input ?? {})` (faithful stringify; BigInt
   throws). `name: toolName||""`.
9. `finish-step`: `state.finishReason = toOpenAIFinish(reason,
   "commandcode")` — stop/length/tool_calls/tool_use/content_filter/stop
   for error; **unknown truthy reasons pass through raw** (non-string
   finish_reason possible). `event.usage` truthy → `state.usage`.
10. `finish`: `finishReason = state.finishReason ||
    toOpenAIFinish(event.finishReason || "stop")`; final chunk `delta:{}` +
    finish_reason; `usage = toOpenAIUsage(event.totalUsage || state.usage,
    "commandcode")` — extractor reads `inputTokens`/`outputTokens`/
    `totalTokens` (missing/non-number → in+out) +
    `inputTokenDetails.{cacheRead,Write}Tokens` → `buildUsage`
    (`cached_tokens`/`cache_creation_tokens` details only when >0).
    Truthy usage → `finalChunk.usage`.
11. `error`: `errVal = event.error ?? event.message ?? "unknown"`;
    `errStr` = string itself or `JSON.stringify(errVal)`; throws
    `Error("[CommandCode error: <errStr>]")` — mid-stream error, never a
    content chunk.
12. `out.length ? out : null`.

## Port notes

- Map/Set state fields cross the wire as `$map`/`$set` markers; SameValueZero
  key equality implemented (`NaN`≡`NaN`, `+0`≡`-0`, objects never equal).
- `state.toolIndexById`/`openTools` with wrong types throw the V8
  "not a function" TypeError; nullish receivers throw prop-read TypeError.
- Array state normalized internally (JS arrays take JSON-invisible named
  props); **array/Map/Set/Date states + wire-unencodable args delegate to
  `.commandcode-to-openai.orig.js`** in the adapter.
- **Wire-path marker revive**: binary `rDyn` has no marker tags, so
  port-emitted `$map`/`$set`/`$undefined` leak as plain objects; the adapter
  runs `revive()` (shared `rust/commandcode-to-openai/revive.mjs`) over
  response+state — required for `toolIndexById`/`openTools` to be real
  Map/Set on the next call.

## Verification

- `record` → 210 cases (25 threw); `diff` 210/210.
- `parity-manual.mjs` 172/0; `fuzz-parity.mjs` 20000/20000.
- `gate`: all pass except `size` 8.9x (shared JS-semantics toolkit).
- Consumers: `commandcode-to-openai` + `commandcode-usage` +
  `commandcode-executor` + `finish-reason-concern` 54/54;
  `golden-response-stream` + `commandcode-headers` +
  `commandcode-kimi-k3-1-pro` + `commandcode-live-models` +
  `commandcode-new-models` 40/40.
