# ollama-to-openai — behavioral spec

Source: `js/9router/open-sse/translator/response/ollama-to-openai.js` (134 lines).
Port: `rust/ollama-to-openai` (RUST_PASS, unit 81).

## Exports

- `ollamaToOpenAIResponse(chunk, state)` — streaming NDJSON chunk → OpenAI
  `chat.completion.chunk`. Mutates `state` in place (JS) / returns mutated
  clone (Rust staged contract `{response, state}`).
- `ollamaBodyToOpenAI(body)` — non-streaming body → OpenAI `chat.completion`.

## Staged contract

`(chunk, state, { now }) → { response, state }`. `entropy.now` replaces every
`Date.now()` in the original: the `chatcmpl-<ts>` id, `created` seconds, and
`fallbackToolCallId`'s `call_<i>_<ts>`. The adapter passes one `Date.now()`
for all sites (the original calls it up to three times per chunk — same-ms in
practice; documented approximation).

## Behavior

### ollamaToOpenAIResponse

1. `!chunk || typeof chunk !== "object"` → `null`, state untouched.
   (`typeof` sees through wire markers: `$num`→number, `$utf16`→string,
   `$undefined`→undefined.)
2. `!state.ollama` → init `state.ollama = { id: "chatcmpl-"+now,
   created: floor(now/1000), model: chunk.model || state.model }`.
   - `state` null/undefined → TypeError `Cannot read properties of
     null/undefined (reading 'ollama')`.
   - `state` primitive → write throws `Cannot create property 'ollama' on
     <type> '<v>'` (strict mode).
   - `state` array → expando props work in JS but are JSON-invisible; the
     adapter delegates `Array.isArray(state)` (and Map/Set/Date states) to the
     preserved original.
3. `const { id, created, model } = state.ollama` — nullish → V8 destructure
   TypeError; primitives box → all three `undefined` (emitted as
   `{"$undefined":true}` markers, matching the recorded wire form).
4. `chunk.done` truthy → done chunk: `delta: {}`, `finish_reason` from
   `toOpenAIFinish(chunk.done_reason, "ollama")` — `tool_calls`/`tool_use`→
   `tool_calls`, `length`/`max_tokens`→`length`, else `stop`; overridden to
   `tool_calls` when `done_reason === "tool_calls"` (strict string equality,
   `$utf16` content-compared) or `state.hadToolCalls` truthy. `usage` always
   present (object; never null here since chunk is object-typed).
   - `toOpenAIUsage(chunk,"ollama")`: guard `!raw || typeof !== "object"`→null;
     extractor reads `prompt_eval_count`, `eval_count`,
     `prompt_eval_cached_count` via `n(v)` (`typeof number ? v : 0`);
     `buildUsage` emits `prompt_tokens`/`completion_tokens`/`total_tokens`
     (input+output) and `prompt_tokens_details.cached_tokens` only when
     `cached > 0`. Non-finite numbers cross as `null` (JSON semantics).
5. Otherwise `message = chunk.message`; falsy → `null` (state keeps the
   `ollama` init from step 2).
6. `content`/`thinking`: `typeof === "string"` else `""` (`$utf16` counts as
   string). `tool_calls`: `Array.isArray` else `null`.
7. All three empty → `null`. NOTE: `tool_calls: []` is truthy → passes the
   guard, sets `state.hadToolCalls = true`, emits `delta.tool_calls: []`.
8. Accumulation: `state.accumulatedContent = (prev || "") + content` and
   `accumulatedThinking` likewise — JS `+` semantics (number+string→string
   concat via ToPrimitive/ToString).
9. `delta`: `content`, `reasoning_content`, `tool_calls` inserted in that
   order when truthy. `finish_reason: null`.
10. `convertToolCalls`: per element `tc` —
    - `index: tc.function?.index ?? i` (`??` on null/undefined only;
      `tc.function` read throws on null/undefined `tc`).
    - `id: tc.id || "call_<i>_<now>"`.
    - `type: "function"`, `function.name: tc.function?.name || ""`.
    - `arguments`: string passthrough (`$utf16` included); otherwise
      `JSON.stringify(arg || {})` — faithful stringify (key order, undefined
      prop dropping, lone-surrogate escaping, BigInt → TypeError).

### ollamaBodyToOpenAI

- `body.message || {}` (null body → TypeError); `msg.content || ""` and
  `msg.thinking || ""` — **no typeof check**: any truthy value passes through
  (numbers, objects, arrays).
- `message = { role: "assistant" }` + conditional `content`,
  `reasoning_content`, `tool_calls` (converted, only when array non-empty);
  `content: ""` appended last when neither content nor tool_calls.
- `finish_reason`: same ollama mapping; forced `tool_calls` when the array is
  non-empty.
- Result `{ id: "chatcmpl-"+now, object: "chat.completion",
  created: floor(now/1000), model: body.model || "ollama",
  choices: [{ index: 0, message, finish_reason }], usage }`.
- `usage`: `toOpenAIUsage(body, "ollama")` → `null` for primitive bodies
  (`"usage": null` present in output).

## Wire/adapter notes

- Staged `{response, state}` contract; adapter copies `r.state` keys back onto
  the caller's object (original mutates in place).
- `wireSafe` gate + delegation to `.ollama-to-openai.orig.js` for: wire-
  unencodable args (BigInt, circular, functions, symbols, class instances),
  `state === undefined`, array/Map/Set/Date states.
- `Date.now()` approximated by a single injected `now` (see contract above).

## Verification

- `rust-anything record` → 299 cases (74 threw); `diff` 299/299.
- `parity-manual.mjs` 103/103 vs `oracle.mjs`; `fuzz-parity.mjs` 20000/20000.
- `gate`: all pass except `size` (12.2x — shared JS-semantics toolkit copied
  per crate; same accepted class as responsesapi/openai-format).
- Consumer tests: `golden-response-stream`, `ollama-usage`,
  `ollama-stream-tail`, `finish-reason-concern`, `usage-concern`,
  `usage-dispatch` — 64/64.
