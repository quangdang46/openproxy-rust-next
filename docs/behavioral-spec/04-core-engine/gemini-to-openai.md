# gemini-to-openai — behavioral spec

Source: `js/9router/open-sse/translator/response/gemini-to-openai.js` (163 lines).
Port: `rust/gemini-to-openai` (RUST_PASS, unit 82).
Registers for GEMINI, GEMINI_CLI, ANTIGRAVITY, VERTEX → OPENAI.

## Contract

`geminiToOpenAIResponse(chunk, state, { now }) → { response, state, effects }`.

- `response`: array of `chat.completion.chunk` objects, or `null`.
- `state`: mutated clone — copied back onto the caller's object by the adapter
  (original mutates in place): `messageId`, `model`, `functionIndex`,
  `geminiToolCallCount`, `pendingThoughtSignature`, `usage`, `finishReason`.
- `effects`: `[{ callId, signature, sessionId, model }]` — the JS original
  fires `storeGeminiThoughtSignature(callId, signature, state.sessionId,
  state.model)` (fire-and-forget, self-guarding) inside `emitFunctionCall`
  whenever `signature` is truthy; the adapter replays them in order.
- `entropy.now` replaces every `Date.now()`: `chunkMeta.created`,
  `msg_<ts>` fallback id, `${fcName}-<ts>-<idx>` callId fallback.

## Behavior

1. `!chunk` → `null` (falsy only — no typeof check; primitives proceed and
   yield `null` deeper down).
2. `response = chunk.response || chunk`; `!response.candidates?.[0]` → `null`.
   `?.[0]` reads index `"0"` — strings yield their first char, primitives
   yield absent.
3. First chunk (`!state.messageId`): init `messageId =
   response.responseId || "msg_"+now`, `model = response.modelVersion ||
   state.model || "gemini"`, `functionIndex = 0`, `geminiToolCallCount = 0`,
   and emit a leading `{ role: "assistant" }` delta chunk. State writes throw
   on primitive state (strict mode), read-throw on null/undefined.
4. `content?.parts` truthy → `for..of` iteration: arrays, strings (code
   points), `$map` entries, `$set` values, typed-array numbers; anything else
   → `TypeError: content.parts is not iterable`.
5. Per part:
   - `hasThoughtSig = part.thoughtSignature || part.thought_signature`;
     truthy **string** → `state.pendingThoughtSignature = sig`.
   - `isThought = part.thought === true` (strict — `1`/`"true"` don't count).
   - Signature branch (any truthy sig): `part.text !== undefined &&
     part.text !== ""` is a STRICT check — `null`/`0`/`false` count as text
     and are emitted raw. Standalone sig parts (no text, no functionCall)
     `continue`, keeping the signature pending. Text → `reasoningDelta` when
     thought else `{content: text}`; functionCall → `emitFunctionCall` with
     the sig, then `pendingThoughtSignature = null`.
   - Non-sig branch: same strict text check; `part.functionCall` truthy →
     `emitFunctionCall` with `state.pendingThoughtSignature || null`, then
     pending cleared to `null`.
   - `inlineData || inline_data` truthy with truthy `.data` → image chunk
     `{ images: [{ type: "image_url", image_url: { url: "data:"+mime+
     ";base64,"+data } }] }`; mime = `mimeType || mime_type || "image/png"`.
6. `emitFunctionCall`: `fcName = state.toolNameMap?.get(rawName) || rawName`
   (`$map` lookup; non-Map truthy toolNameMap → `?.get is not a function`
   TypeError; nullish → rawName). `fcArgs = args || {}`.
   `index = state.functionIndex++` (ToNumber+1 stored; index is the OLD
   numeric value — `undefined`→NaN). `id = functionCall.id ||
   "${fcName}-${now}-${index}"`. `arguments = JSON.stringify(fcArgs)`
   (faithful stringify; BigInt → TypeError). `geminiToolCallCount =
   (prev || 0) + 1` via JS `+` (string prev → concat).
7. Usage: `response.usageMetadata || chunk.usageMetadata` → gemini extractor
   (`cachedContentTokenCount`, `promptTokenCount`, `thoughtsTokenCount`,
   `totalTokenCount`, `candidatesTokenCount` with `candidates==0 && total>0`
   → `total-prompt-thoughts` clamped ≥0) → `buildUsage` (cached>0 →
   `prompt_tokens_details.cached_tokens`; thoughts>0 →
   `completion_tokens_details.reasoning_tokens`). Truthy → `state.usage`.
8. `candidate.finishReason` truthy → `String(reason).toUpperCase()`:
   STOP→stop, MAX_TOKENS→length, SAFETY|RECITATION|BLOCKLIST|
   PROHIBITED_CONTENT→content_filter, else stop; overridden to `tool_calls`
   when stop && `geminiToolCallCount > 0` (numeric compare). Final chunk
   `delta:{}` + `finish_reason`; `state.usage` attached when truthy;
   `state.finishReason` set.
9. `results.length > 0 ? results : null`.

## Verification

- `record` → 210 cases (21 threw); `diff` 210/210.
- `parity-manual.mjs` 86/86; `fuzz-parity.mjs` 20000/20000.
- `gate`: all pass except `size` 10.3x (shared JS-semantics toolkit).
- Consumers: `golden-response-stream` + `antigravity-thought-signature-family`
  14/14; `gemini-usage-projectid` + `gemini-unknown-schema-fields` +
  `claude-trailing-user-turn-source-formats` 19/19.
