# `open-sse/utils/claudeCloaking.js` — Claude Code tool cloaking

Source: `js/9router/open-sse/utils/claudeCloaking.js` (240 lines, 5 exports).
Port: `rust/claude-cloaking` (`claude-cloaking-rs` N-API crate).
Adapter: `claudeCloaking.js` delegates the 4 pure sync exports via `callRust`;
`applyCloaking` and its private helpers (`generateBillingHeader`, `deriveUuid`,
`generateFakeUserID`, `CC_ENTRYPOINT`) stay JS-side — they need
`randomBytes`/`randomUUID`/`sha256` and `getClaudeCliVersion()`.

Consumers: `open-sse/translator/index.js` (`cloakClaudeTools`,
`decloakStreamChunk`), `open-sse/translator/formats/claude.js`
(`applyCloaking`), `open-sse/handlers/chatCore/nonStreamingHandler.js`
(`decloakToolNames`), `open-sse/executors/default.js`
(`extractClaudeSessionIdFromUserId`).

## Exports

| Export | Behavior |
|---|---|
| `extractClaudeSessionIdFromUserId(userId)` | Non-string/empty → `null`. Leading `{` → `JSON.parse` (full-string; trailing junk → `null`), `?.session_id` string non-empty → strip `/^claude:/i` + trim → `null` if empty. Otherwise same strip+trim on the raw string. **Ported** (includes a hand-rolled JS `JSON.parse`). |
| `cloakClaudeTools(body)` | `body.tools` falsy or `.length === 0` → `{body, toolNameMap:null}` **with `body` the same reference**. Otherwise renames every tool lacking a truthy `type` to `${name}_ide`, injects 20 `CC_DECOY_TOOLS`, rewrites `tool_use`/`tool_reference` names in `messages`, and `tool_choice` when it targets a renamed client tool. Returns `{body, toolNameMap: Map\|null}`. **Ported.** |
| `decloakToolNames(body, toolNameMap)` | `!Array.isArray(body?.content)` → `body` **same reference**. Per `tool_use` block: `toolNameMap?.has(name)` → `name = get(name)` (raw value); else `stripCloakSuffix` fallback; else unchanged. **Ported.** |
| `decloakStreamChunk(chunk, toolNameMap)` | `!chunk || typeof !== "object"` → `chunk`; `type !== "content_block_start"` → `chunk`; non-`tool_use`/non-string-name block → `chunk`; else `name = get(name) \|\| stripCloakSuffix(name)`, falsy → `chunk`, truthy → `{...chunk, content_block:{...block, name}}` (mapped value kept raw — may be non-string). **Ported.** |
| `applyCloaking(body, apiKey, sessionId)` | **js_only** — `sk-ant-oat` gate, billing header (`sha256`+`randomBytes`), fake `metadata.user_id` (`randomUUID`). |

## Ported-slice semantics worth recording

- **`$passthrough` identity sentinel.** The JS original returns input
  references (`return body`, `return chunk`, `{body}` echo). The port emits
  `{"$passthrough":true}` at the result root or `result.body`; `index.cjs`
  substitutes the raw original argument, preserving both value and `===`
  identity (verified by `toBe` tests).
- **JS `undefined` vs `null`.** Every `member_get` miss yields the `$undefined`
  marker, never `null` — observable as `"undefined_ide"` suffixes,
  `Set.has(undefined)` hits on nameless tools, and `{...body, messages:
  undefined}` own-props.
- **`Map.set` dedup.** Duplicate suffixed keys keep first position, last value
  (`tools:[{name:1},{name:'1'}]` → one entry `'1_ide'→'1'`).
- **`toolNameMap` polymorphism.** `$map` → `has`/`get`; `$set` → `has` works
  (SVZ membership), `get` throws `toolNameMap.get is not a function`;
  anything else non-nullish → `toolNameMap?.has is not a function` /
  `toolNameMap?.get is not a function` (V8 keeps the `?.` in the callee text
  for the optional call sites, plain `.get` inside `decloakToolNames`).
- **Iteration.** `for..of tools`: arrays, strings (per **code point** —
  surrogate pairs stay joined, lone surrogates become `$utf16` one-unit
  strings), `Map`→entry pairs, `Set`→values, typed arrays→numbers; anything
  else → `TypeError: tools is not iterable`. `tools.length === 0` is strict —
  `{length:'0'}` proceeds to the iterable error; typed arrays report element
  length.
- **`messages?.map`.** Non-nullish non-`.map` values (string/number/object/
  Map/Set/plain object) → `TypeError: body.messages?.map is not a function`.
  Typed arrays (`$bytes`/`$buffer`) DO have `.map` → identity result.
  `null`/`undefined` elements and `null`/`undefined` content blocks throw
  `Cannot read properties of null|undefined (reading 'content'|'type')`;
  `part?.type` inside `tool_result.content` is optional-chained (null parts
  pass through).
- **`{...spread, k:v}`.** Override keeps the key's original position; canonical
  array-index keys sort first; string primitives spread per UTF-16 unit;
  marker objects (`$map`/`$set`/`$date`) spread to nothing.
- **`stripCloakSuffix`** (private, both decloak paths): string ending `_ide`,
  full name not in `CC_DEFAULT_TOOLS`, non-empty remainder — else `null`.
  Decoy names (`Task`, `Bash`, …) are never stripped.
- **JSON.parse engine.** Strict JSON grammar (ws = space/tab/LF/CR only),
  dup keys last-value/first-position, depth cap, f64 numbers; ill-formed
  strings/keys → `$utf16`/`$utf16obj` markers so lone surrogates survive.
- **`/^claude:/i` + `trim`.** ASCII case-insensitive prefix (JS regex `/i`
  canonicalization differs only for exotic fold chars — documented edge);
  trim covers the full JS WhiteSpace+LineTerminator set.

## Verification

- Recorded diff: **980/980** cases (128 throws) — all 4 ported exports are
  deterministic; `applyCloaking` excluded as js_only.
- Curated parity: **1037/1037**; fuzz: **80000/80000** (20000×4 exports).
- Consumer tests: `unit/claude-cloaking.test.js` +
  `translator/claude-claude-stream-decloak.test.js` → **21/21**.
- `cargo fmt`/`clippy`/`test` clean.

## Known wire limitations

- Functions, prototypes, and shared object identity cannot cross the codec —
  unreachable from JSON-sourced request bodies.
- `$date`/`$bigint` tool names stringify via approximations (`$date` → ISO,
  not `Date#toString` — host-TZ dependent in JS).
- `CC_DECOY_TOOLS` entries are fresh objects per call (JS shares module-level
  references — unobservable unless callers mutate them).
