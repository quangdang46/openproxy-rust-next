# kiro-to-openai — behavioral spec

Source: `js/9router/open-sse/translator/response/kiro-to-openai.js` (185 lines).
Port: `rust/kiro-to-openai` (RUST_PASS).
Registers KIRO → OPENAI.

## Contract

`kiroToOpenAIResponse(chunk, state)` → a single `chat.completion.chunk`
object or `null` (NOT an array); mutates `state` in place. Staged oracle:
`(chunk, state, { now }) → { response, state }`; `entropy.now` replaces
every `Date.now()` (chatcmpl id, `created` seconds, `call_<now>` fallback
tool-call id).

State fields: `responseId`, `created`, `model`, `chunkIndex`, `hadToolUse`,
`finishReason`, `usage`, `toolNameMap` (**Map**, written by the request
translator — read-only here).

## Behavior

1. `!chunk` → `null` (before any state work).
2. **OpenAI pass-through**: `chunk.object === "chat.completion.chunk"` (strict)
   AND `chunk.choices` truthy → if `!state?.toolNameMap?.size` return `chunk`
   **by reference** (no state writes; callers rely on identity). Otherwise
   rebuild `{...chunk, choices: mapped}` restoring client tool names via
   `restoreToolName` (`state?.toolNameMap` must have `.get` function +
   `.has(raw)`; `raw = name || ""`). `choices.map` on non-array throws.
3. **String chunks**: split on `\n`; per line, first matching branch wins —
   `event:`→eventType, `:event-type:`→eventType, `data:`→eventData,
   `:content-type:`→skip, else `line.trim()` truthy && raw line not starting
   with `:` → eventData. Field = `line.slice(N).trim()` (slice BEFORE trim).
   Last matching line wins. Empty eventData → `null` (before state init).
   `try { data = JSON.parse(eventData); data._eventType = eventType } catch`
   → `{text: eventData, _eventType: eventType}` — the try wraps BOTH the
   parse AND the `_eventType` assignment, so primitive parses (5, "str",
   null) fall back rather than throw.
4. **State init**: `!state.responseId` → `responseId = chatcmpl-<now>`,
   `created = floor(now/1000)`, `chunkIndex = 0` (model NOT written here —
   `chunkMeta` reads `state.model || "kiro"` per chunk).
5. `eventType = data._eventType || data.event || ""`.
6. **assistantResponseEvent** (eventType match OR truthy
   `data.assistantResponseEvent`): `content =
   data.assistantResponseEvent?.content || data.content || ""`; falsy →
   null. Delta = `{role:"assistant"? , content}` (role only when
   `chunkIndex === 0` strict-number). `chunkIndex++` after build.
7. **reasoningContentEvent**: `reasoning = data.reasoningContentEvent ||
   data`; content = string ? itself : `reasoning.text || reasoning.content ||
   data.content || ""`; falsy → null. Delta = `reasoningDelta(content,
   chunkIndex===0)` → `{reasoning_content}` / `{role, reasoning_content}`.
8. **toolUseEvent**: `state.hadToolUse = true` FIRST. `toolUse =
   data.toolUseEvent || data`; `id = toolUse.toolUseId ||
   fallbackToolCallId(now)` (`call_<now>`); `name = restoreToolName(state,
   toolUse.name)`; `input = toolUse.input || {}`; `arguments =
   JSON.stringify(input)` (faithful stringify — throws on BigInt/circular).
   Delta tool_calls `[{index:0, id, type:"function", function:{name,
   arguments}}]` + role on chunkIndex 0.
9. **messageStopEvent / done** (eventType match OR truthy
   `data.messageStopEvent`): `finishReason = toOpenAIFinish(hadToolUse ?
   "tool_use" : "stop", "kiro")` → `"tool_calls"`/`"stop"`; stored on
   `state.finishReason` for stream.js usage injection. Delta `{}` +
   finish_reason; `state.usage` attached as `chunk.usage` when truthy AND
   `typeof === "object"` (arrays count).
10. **usageEvent**: `raw = data.usageEvent || data`; `toOpenAIUsage(raw,
    "kiro")` — `n(v)` coerces non-numbers to 0; `pick` = first truthyNum of
    `[cache_read_input_tokens, cachedTokens, cached_tokens]` else last;
    emits `{prompt_tokens, completion_tokens, total_tokens}` always for
    objects, `prompt_tokens_details.{cached_tokens,cache_creation_tokens}`
    only when > 0. Truthy result → `state.usage`; returns null ALWAYS.
11. Anything else → null.

## Port notes

- `toolNameMap` Map reads via `$map` marker + SameValueZero key equality;
  `.size` modeled for `$map`/`$set` (Map/Set accessors), plain objects read
  own `size` prop.
- Array `state` normalized internally (JS named-prop invisibility);
  array/Map/Set/Date state + wire-unencodable args delegate to
  `.kiro-to-openai.orig.js`.
- Pass-through returns `chunk` by reference — the JS adapter shortcuts the
  exact guard before the wire call (`toBe` identity preserved).
- `JSON.parse` of SSE data is faithful (spec-level validator; `1e999` →
  Infinity via `$num` placeholder pass). Lone-surrogate SSE text is lossy
  at the `&str` boundary — documented approximation.
- `entropy.now` evaluated eagerly (throws on nullish entropy even for falsy
  chunks); `undefined` now → `"chatcmpl-undefined"` + NaN created.

## Verification

- `rust-anything diff`: **303/303** (200 generated + 93 hand inputs, 99 throws)
- `parity-manual.mjs`: 106/106 vs `.orig.js` oracle
- `fuzz-parity.mjs`: 20000/20000
- `gate`: all pass except `size` 9.1x (shared JS-semantics toolkit — accepted)
- Consumers: bugs-kiro + kiro-tool-name-roundtrip + golden-response-stream +
  claude-kiro-direct + agent-client-fixes + golden-request +
  golden-translator-concerns + format-roundtrip — all pass (2 expected-fail)
