# streamHelpers — SSE line/chunk helpers + stream error bytes

Source: `js/9router/open-sse/utils/streamHelpers.js` (9Router
`open-sse/utils/streamHelpers.js`, 192 lines).
Crate: `rust/stream-helpers` (N-API, `streamhelpers-rs`).

Consumers: `handlers/chatCore/streamingHandler.js`,
`handlers/responsesHandler.js`, executors; tests
`tests/unit/stream-tool-call-id.test.js`,
`tests/unit/responses-abort-terminal.test.js`,
`tests/unit/extract-usage-cache-shapes.test.js`.

## Ported (RUST_PASS) — all 6 exports

`parseSSELine(line, format = null)`:

- Falsy `line` → `null`. `format === "ollama"` → trim + `{`-prefix
  `JSON.parse` (failure → `null`); otherwise `charCodeAt(0) !== 100` →
  `null`, `slice(5)` (UTF-16 units) + trim, `"[DONE]"` → `{done:true}`,
  else `JSON.parse` (failure → `null`; the `console.log` warn for
  0<len<1000 payloads is a stdout side effect — dropped, documented).
- Non-string truthy `line` throws `line.trim is not a function` /
  `line.charCodeAt is not a function` (exact V8 text, chosen by format).
- `JSON.parse` ≈ serde_json: lone-surrogate `\uD800` escapes and
  out-of-range floats (`1e999` → Infinity in JS) diverge — documented.

`hasValuableContent(chunk, format)`:

- **Returns the `||`-chain's value, not a boolean** (verified by diff):
  first truthy of `content && content!==""` → `true`, same for
  `reasoning_content`, `tool_calls && length>0` → `true`, then
  `finish_reason`/`role` verbatim; all-falsy → last operand (`undefined`
  when absent). Non-openai/non-claude formats → `true`.
- `chunk.choices?.[0]?.delta` — `chunk` null/undefined + openai format →
  TypeError `Cannot read properties of null/undefined (reading
  'choices')`; `choices[0]` resolved via array index or object `"0"`.
- claude: `content_block_delta` with no text/thinking/partial_json →
  `false`, else `true`; `chunk.type` on null → TypeError.

`ensureStreamToolCallIds(chunk, seenIds)` → `changed` bool:

- `!chunk?.choices?.length` → `false` (raw truthiness of `.length`).
  Iterables: Array, String (UTF-16 units), Set (`$set`), Uint8Array
  (`$bytes`), Map (`$map` → entries, all skipped); other truthy-length
  non-iterables → `TypeError: chunk.choices is not iterable`.
- `Array.isArray(delta.tool_calls)` only; `typeof tc === "object"` skips
  revived undefined/number/string/bigint markers but keeps
  Date/Map/Set/Buffer/Uint8Array/objects/arrays.
- String `id` with length>0 → `seenIds.set(index, id)`; otherwise reuse
  `seenIds.get(index)` or mint `fallbackToolCallId(index)` =
  `call_${index}_${Date.now()}` / `call_${Date.now()}` — **nondeterministic
  id values** (return value `changed` stays deterministic).
- `seenIds` must be a Map: `.get`/`.set` on other values throws the exact
  V8 `seenIds.get is not a function` / `Cannot read properties of null
  (reading 'get')` etc. Access is lazy — untouched when no fragment needs
  it (e.g. id-less tc without `index` never touches seenIds).
- Map keys: SameValueZero approximation — numbers (NaN/-0 equal), strings,
  bools, null; **object keys compared structurally, not by identity**
  (documented limitation).

`fixInvalidId(parsed)` → bool; mutates `parsed.id`:

- `parsed.id` truthy && (`"chat"`/`"completion"`/`length < 8`) →
  `parsed.id = "chatcmpl-" + (extend_fields.requestId || traceId ||
  Date.now().toString(36))`. `Date.now` fallback nondeterministic (bool
  return deterministic). `null`/`undefined` parsed → TypeError reading
  `'id'`; primitives → `false`.
- `length < 8` uses JS `.length` semantics (string UTF-16 units, array
  length, object `length` prop via ToNumber).

`formatSSE(data, sourceFormat)`:

- `null`/`undefined` → `"data: null\n\n"`; `data.done` truthy →
  `"data: [DONE]\n\n"`; `data.event && data.data` → Responses API
  `event:`/`data:` frame (`event` via `String()`).
- `cleanUsagePayload`: recursive — removes `usage: null`, strips
  `usage.perf_metrics === null`, recurses into `response` objects;
  spread preserves key order; `in`-operator/`typeof` semantics kept.
- claude + `data.type` → `event: ${type}` frame; else `data:` frame.
- `JSON.stringify` reimplemented in Rust (same engine as `rust/sse`:
  `$num`/`$bigint`/`$utf16`/`$bytes`/`$date`/`$map`/`$set`/`$buffer`
  markers, undefined-member omission).

`buildStreamErrorBytes(statusCode, message, clientFormat)` → Uint8Array:

- `buildErrorBody` copied from `rust/error-utils` (napi crates can't be
  cargo deps — they leak `#[napi]` exports; same finding as
  `tool-deduper`/`models-rs`): ERROR_TYPES + DEFAULT_ERROR_MESSAGES
  tables, `ToPropertyKey` statusCode coercion, `Number()` string parsing
  (hex/octal/binary/Infinity/exponent), `||` message fallback.
- claude → `event: error` frame, **no** `[DONE]`; other formats →
  `data: {error}` frame + `data: [DONE]\n\n`.

## Bridge boundary

- `ensureStreamToolCallIds`/`fixInvalidId` mutate args → adapter calls
  `ensureStreamToolCallIdsEdits`/`fixInvalidIdEdits` (extra napi exports,
  JSON-path only) and replays `{tc_ids:[{choice,call,id}], seen:[[k,v]]}`
  / `{changed,id}` onto the originals — verified edit-for-edit identical
  to the JS original by smoke.
- `index.cjs` wire decoders patched: `t = revive(rDyn())` so `$`-markers
  in results (Uint8Array return, operand values like `$utf16` strings)
  revive correctly — same fix as `aws-event-stream`.
- `index.cjs` object decode uses `Object.defineProperty` (`__proto__` fix).

## Verification

- `rust-anything record --count 150 --inputs`: **614 cases (73 throws) —
  diff 614/614** (all return values deterministic; mutation contents are
  nondeterministic only in minted `Date.now()` ids).
- Repo tests: `stream-tool-call-id` + `responses-abort-terminal` +
  `extract-usage-cache-shapes` = **22/22 pass** through the bridge.
  `translator-request-normalization` 4 fails are pre-existing
  known-fails (verified identical with original JS stashed).
- Edits replay smoke: chunk + seenIds mutations identical to JS.
- `cargo fmt`, `clippy -D warnings`, `cargo test` clean.
- `gate`: expected FAILs only — `size` (~1160 Rust lines vs 192 JS; the
  port embeds `JSON.stringify` + `buildErrorBody`/`ToNumber` engines V8
  and error-utils provide for free), known env-wide `rust-anything build`
  manifest bug, stale recording fingerprint post-adapter.
