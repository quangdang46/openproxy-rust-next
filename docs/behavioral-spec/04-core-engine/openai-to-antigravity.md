# openai-to-antigravity — OpenAI SSE chunk → Antigravity (Gemini-style) response

Unit: `js/9router/open-sse/translator/response/openai-to-antigravity.js`
(`openaiToAntigravityResponse(chunk, state)` + `register(OPENAI, ANTIGRAVITY, null, fn)`).
Port: `rust/openai-to-antigravity` (crate `openai-to-antigravity`).

## Contract

- Staged wire contract (oracle `rust/openai-to-antigravity/oracle.mjs`):
  `(chunk, state, entropy) -> { response, state }`.
  - `entropy.now` replaces the single `Date.now()` in the
    `` `resp_${Date.now()}` `` fallback id (evaluated eagerly by the wrapper —
    a nullish `entropy` throws `Cannot read properties of null/undefined
    (reading 'now')` before `inner` runs, even for falsy chunks).
  - `state` mutations (`_toolCallAccum`, `_responseId`, `_modelVersion`,
    `_usage`) are returned in the result; the JS adapter copies them back onto
    the caller's object (the original mutates in place).
- `register()` stays in the JS wrapper (registry side-effect).

## Behavior (verified against oracle + original)

1. `!chunk` (any falsy) → `null`, state untouched.
2. `choice = chunk.choices?.[0]`; falsy choice → if `chunk.usage` truthy,
   `state._usage = chunk.usage`; return `null`.
3. State init, in order, each only when the current value is falsy:
   `_toolCallAccum = {}`, `_responseId = chunk.id || `resp_${now}``,
   `_modelVersion = chunk.model || ""`.
4. `parts`: reasoning text (`extractReasoningText` — inlined: `reasoning_content`
   → `reasoning` → `reasoning_details[]` text/content join) → `{thought:true,text}`;
   truthy `delta.content` → `{text: content}` (value passed through, any type).
5. `delta.tool_calls` truthy → `for..of` (arrays, strings→code points,
   $bytes/$buffer→byte numbers; anything else → `delta.tool_calls is not
   iterable`). Per `tc`: `idx = tc.index ?? 0` (ToPropertyKey); lazily init
   `_toolCallAccum[idx] = {id:"",name:"",arguments:""}`; `tc.id` truthy →
   `accum.id = tc.id`; `tc.function?.name`/`?.arguments` truthy →
   `accum.name += …` / `accum.arguments += …` (full JS `+` semantics).
   Non-finish chunks with no parts → `null` (accumulation only).
6. On truthy `finish_reason`: for each `Object.keys(_toolCallAccum)`
   (canonical-index-ascending then insertion order): `args = {}` with
   `try { args = JSON.parse(accum.arguments) } catch {}` — property read,
   ToString coercion and parse are ALL inside the try; `name =
   state.toolNameMap?.get(accum.name) || accum.name` (`.get` on a non-Map →
   `state.toolNameMap?.get is not a function`; missing name → `get(undefined)`).
   Emits `{functionCall:{name,args}}` parts.
7. Empty parts + finish → `{text:""}` part.
8. `candidate = {content:{role:"model",parts}}`; truthy finish_reason →
   `candidate.finishReason = reasonMap[finishReason] || "STOP"` where
   reasonMap own keys: stop→STOP, length→MAX_TOKENS, tool_calls→STOP,
   content_filter→SAFETY. Object.prototype members are reachable
   (`toString`, `constructor`, `__proto__`, …): function-valued members are
   emitted as `$undefined` — JSON.stringify drops them identically to real
   functions (wire cannot carry functions; documented approximation);
   `__proto__` → Object.prototype → `{}`.
9. `response = {candidates:[candidate], modelVersion, responseId}`; usage =
   `chunk.usage || state._usage`; truthy → `usageMetadata` with
   `promptTokenCount/candidatesTokenCount/totalTokenCount` (`|| 0` pass-through
   of raw values) plus `thoughtsTokenCount` /
   `cachedContentTokenCount` when the corresponding `*_details` values are
   truthy. Returns `{response}`.

## Edge semantics implemented

- Full V8 coercion toolkit (typeof/truthy/ToString/ToNumber/Add/ToPropertyKey)
  incl. `$`-markers, lone-surrogate strings, -0/NaN/Infinity, BigInt-mix throw.
- `Object.keys` canonical ordering; `for..of` over arrays/strings/typed arrays.
- Faithful `JSON.parse`: spec-level grammar check + placeholder pass for
  out-of-range numbers (`1e999` → ±Infinity `$num` markers).
- Strict-mode assignment errors (`Cannot create property 'x' on number '5'`,
  `Cannot set properties of null/undefined`, string read-only vs create-prop).
- **Array state**: JS arrays accept named props invisible to JSON — the port
  normalizes array→object internally and strips back on return; the adapter
  delegates array-state calls to the preserved original.
- **Error-path state**: mutations before a throw cannot cross the wire
  (adapter only copies state back on success) — documented approximation.

## Verification

- `rust-anything diff`: 212/212 recorded cases (17 throws) via deterministic
  `oracle.mjs` (register-free staged copy).
- `parity-manual.mjs`: 70/70 vs `.openai-to-antigravity.orig.js`.
- `fuzz-parity.mjs`: 20000/20000 randomized chunk/state/entropy.
- `gate`: all pass (size 1.4x).
- Consumers: `bugs-antigravity` + `format-roundtrip` +
  `golden-response-stream` 22/22.
