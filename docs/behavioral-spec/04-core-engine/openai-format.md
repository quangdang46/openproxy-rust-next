# filterToOpenAIFormat — behavioral spec

Source: `js/9router/open-sse/translator/formats/openai.js` (134 lines, single
export + two re-exported constants). Port: `rust/openai-format`
(crate `openai-format`, `src/port.rs`). Adapter: `formats/openai.js` →
`rust/openai-format/index.cjs`, oracle preserved at
`formats/.openai.orig.js`.

Status: **RUST_PASS** — diff 102/102, parity-manual 125/0, fuzz-parity
20000/0, gate all-pass. Consumer test `alicode-cache-control-2069` 4/4.

## Contract

`filterToOpenAIFormat(body, opts = {})` **mutates `body` in place** and
returns it. Mutated keys: `messages` (always, when it proceeds), `tools`
(deleted when empty array, reassigned when non-empty), `tool_choice`
(conditionally reassigned). The adapter copies those three keys back onto
the caller's object because the wire can only return a new value —
`translator/index.js` uses the return value, but callers/tests that inspect
`body` afterwards rely on the mutation.

Early return: `!body.messages || !Array.isArray(body.messages)` → returns
`body` untouched (no mutation). `body.messages` property read throws
TypeError on null/undefined `body`.

`opts = {}` defaults **only on undefined**; explicit `null` throws
TypeError on `opts.preserveCacheControl`. `keepCache = !!opts.preserveCacheControl`.

## Pass 1 — message normalization (`body.messages.map`)

- `role === "developer"` → `{...msg, role: "system"}` then falls through to
  the same checks (role is now `"system"`, so content handling applies).
- `role === "tool"` → kept as-is.
- `role === "assistant" && msg.tool_calls` (truthy) → kept as-is.
- `typeof content === "string"` → kept as-is.
- `Array.isArray(content)` → per-block filter:
  - `type` `"thinking"`/`"redacted_thinking"` → dropped.
  - `type` ∈ VALID_OPENAI_CONTENT_TYPES (`text, image_url, image,
    input_audio, audio_url, file`) → `stripBlock`.
  - `type === "tool_use"` → dropped.
  - `type === "tool_result"` → `stripBlock`.
  - any other type → dropped silently.
  - `block.type` read throws on null/undefined blocks.
  - empty result → `[{type:"text", text:""}]`.
  - returns `{...msg, content: filtered}`.
- other content → kept as-is.

`stripBlock(block)`: `const {signature, cache_control, ...rest} = block;
return keepCache && cache_control ? {...rest, cache_control} : rest`.
signature always dropped; cache_control re-appended **last** only when
`keepCache` AND the value is truthy (falsy cache_control is dropped even
with preserveCacheControl). Destructuring throws on null/undefined block
(before `cache_control` is read — `signature` binds first).

## Pass 2 — empty-message filter (`body.messages.filter`)

- `role === "tool"` → always kept.
- `role === "assistant" && msg.tool_calls` truthy → always kept.
- string content → kept iff `content.trim() !== ""` (ECMAScript trim set).
- array content → kept iff some block satisfies
  `(b.type === "text" && b.text?.trim()) || b.type !== "text"`.
  `b.text?.trim()` throws TypeError when `text` is non-string non-nullish
  and `b.type === "text"`.
- other content → kept.

## tools

- `body.tools` falsy or non-array → untouched.
- empty array → `delete body.tools`.
- non-empty → `.map(tool).flat()` (one level):
  1. `tool.type === "function" && tool.function` truthy → as-is.
  2. `tool.name` truthy AND (`tool.input_schema` OR `tool.description`
     truthy) → `{type:"function", function:{name: tool.name (raw value),
     description: String(tool.description || ""), parameters:
     tool.input_schema || {type:"object", properties:{}}}}`.
  3. `tool.functionDeclarations` truthy AND `Array.isArray` → each `fn` →
     `{type:"function", function:{name: fn.name (raw), description:
     String(fn.description || ""), parameters: fn.parameters ||
     {type:"object", properties:{}}}}` — contributes an ARRAY (flattened).
     Empty array → tool contributes nothing (dropped by flat).
  4. else → tool as-is.

`String(x)` uses full JS ToString: arrays/typed arrays join with `,`
(nullish elements → `""`), Buffer → utf8 (U+FFFD), Map/Set →
`[object Map]`/`[object Set]`, plain object → `[object Object]`, Date →
V8 locale string (**approximated UTC** — host TZ name not reproducible;
same documented UNKNOWN as responsesapi-rs), bigint → digits.

## tool_choice

`body.tool_choice && typeof === "object"` → `choice.type`:
`"auto"` → `"auto"`; `"any"` → `"required"`;
`"tool" && choice.name` truthy → `{type:"function", function:{name:
choice.name}}`. All other shapes untouched. (`null` is falsy → skipped;
arrays are objects → `choice.type` undefined → untouched.)

## UNKNOWN / approximations

- `String(Date)` renders host-local V8 format; port emits UTC
  (`GMT+0000 (Coordinated Universal Time)`). Recorded host-TZ outputs are
  inherently non-portable — no recorded case covers it.
- Error message text mirrors V8 (`Cannot read properties of null
  (reading 'x')`, destructure errors); only the `TypeError:` kind is
  contractually compared by the parity harness.

## Wire notes

- `opts` is a required `Value` (not `Option`) so explicit `null` stays
  distinguishable from `undefined` — `read_dyn_opt` would collapse both to
  `None`. Same fix class as aws-credentials.
- Adapter `wireSafe()` mirrors `wDyn`: BigInt/functions/symbols/class
  instances/circular args delegate to `.openai.orig.js` — a documented
  transport limitation, not a silent fallback.
