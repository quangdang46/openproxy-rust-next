# responsesApi.js — behavioral spec

Source: `js/9router/open-sse/translator/formats/responsesApi.js` (194 lines,
5 exports + 1 const). Ported to `rust/responsesapi-rs` (crate
`responsesapi_rs`).

## Contract

All five functions are synchronous, pure, and take/return plain JS values.
The Rust port receives values over the binary wire (`index.cjs` `wDyn`
encoder); values JSON cannot represent (BigInt, functions, symbols, class
instances, circular references) cannot cross — the JS adapter
(`responsesApi.js` wrapper) detects them with a `wireSafe` walk mirroring
`wDyn` and delegates those rare calls to the preserved original
(`.responsesApi.orig.js`). Everything else runs in Rust; Rust errors
propagate (no silent fallback).

### `normalizeResponsesInput(input)`

- `typeof input === "string"`: `text = input.trim() === "" ? "..." : input`
  (the ORIGINAL string, not the trimmed one). Returns
  `[{type:"message", role:"user", content:[{type:"input_text", text}]}]`.
- `Array.isArray(input)`: empty array → same placeholder message (`"..."`);
  non-empty → returned **as-is** (same reference in JS).
- anything else → `null`.

Note: JS `Array.isArray` is false for typed arrays and other objects; the
port checks `Value::Array` only, matching.

### `MAX_RESPONSES_CALL_ID_LEN = 64`

Re-exported unchanged from the adapter (constant, not ported logic).

### `clampResponsesCallId(id)` + `responsesCallIdSeq`

- `typeof id !== "string" || !id` → `` `call_${Date.now()}_${++seq}` ``.
  `Date.now()` is injected via trailing `entropy.now` (adapter passes
  `{now: Date.now()}`); absent it falls back to the OS clock. `seq` is a
  per-process counter (`AtomicU64` in Rust, module-level `let` in JS) —
  incremented ONLY on the fallback path, so same-millisecond fallback ids
  stay unique. The oracle (`oracle.mjs`) accepts `entropy` as a second arg.
- string `id`: `id.length > 64` → `id.substring(0, 64)` — **UTF-16 code
  units**, not bytes or scalar values (the port slices `&[u16]`).
- Non-fallback path returns `id` unchanged.

### `coerceResponsesArguments(value)`

- `undefined | null | ""` → `"{}"`.
- non-string → `JSON.stringify(value)`; on throw → `"{}"`.
  `JSON.stringify` here is a faithful V8 port (`js_json_stringify`):
  undefined→absent, Infinity/NaN→`null`, BigInt→TypeError, Date→ISO via
  `$date` marker, Map/Set→`{}`, Buffer→`{"type":"Buffer","data":[...]}`,
  Uint8Array→`{"0":b,...}`, lone surrogates→`\uXXXX` while valid pairs stay
  literal.
- string → `JSON.parse(value)` succeeds → return the string **unchanged**
  (no re-serialization); parse fails → `"{}"`.
  `json_parse_ok` is a spec-level syntax validator, NOT serde_json:
  serde rejects out-of-range numbers (`1e999`) that JS parses as ±Infinity.

### `coerceResponsesOutput(value)`

- string → unchanged.
- `undefined | null` → `""`.
- Array → `value.map(c => { try { return c?.text ?? JSON.stringify(c) }
  catch { return String(c) } }).join("")` — per element: `c?.text`
  (optional chain; null/undefined → undefined) wins when not nullish;
  else `JSON.stringify(c)` (undefined result → empty in join; throw →
  `String(c)`).
- other → `JSON.stringify(value)`; throw → `String(value)`.

### `convertResponsesApiFormat(body)`

- `!body.input` (falsy: missing/null/undefined/""/0/false/empty) → return
  `body` unchanged. Property read on null/undefined `body` throws in JS —
  the port propagates `Err`.
- `result = {...body}` (shallow spread — nested object identity is
  preserved in JS; over the wire everything is a deep copy, which is why
  object-identity assertions like `toBe` cannot be satisfied through Rust
  and such inputs are covered by the `wireSafe` passthrough only when
  unencodable — plain-object identity loss is an accepted wire limitation).
- `result.messages = []`; `body.instructions` truthy → prepend
  `{role:"system", content:instructions}`.
- `inputItems = normalizeResponsesInput(body.input)`; null → return `body`.
- Iterate items; `itemType = item.type || (item.role ? "message" : null)`
  (truthiness, not strict compare — the port reproduces via `js_truthy`).
  - `"message"`: flush pending assistant + pending tool results; map
    content parts — `input_text`/`output_text` → `{type:"text",text}`,
    `input_image` → `{type:"image_url", image_url:{url: c.image_url ||
    c.file_id || "", detail: c.detail || "auto"}}`, other parts pass through;
    non-array content passes through. Push `{role, content}`.
  - `"function_call"`: lazily create `currentAssistantMsg`
    `{role:"assistant", content:null, tool_calls:[]}`; skip item when
    `!item.name || typeof item.name !== "string" || item.name.trim() === ""`
    (#444); else push `{id: call_id, type:"function", function:{name,
    arguments}}`.
  - `"function_call_output"`: flush assistant; push pending
    `{role:"tool", tool_call_id, content: typeof output === "string" ?
    output : JSON.stringify(output)}`.
  - `"reasoning"` (and any other type): skipped.
  - Property reads on null/undefined items throw (propagated as `Err`).
- Flush remaining assistant + tool results; `delete` the Responses-only
  keys `input, instructions, include, prompt_cache_key, store, reasoning`;
  return `result`.

## Entropy / nondeterminism

Only `clampResponsesCallId` is nondeterministic (`Date.now()` + module
seq). Recorded cases pin `entropy.now`; the adapter passes
`{now: Date.now()}`. The seq counter state is per-process and matches
because both oracle and port increment only on fallback calls in call
order.

## Verification

- `rust-anything diff`: 130/130 recorded cases (`--count 0 --inputs`;
  generated cases excluded because unpinned `Date.now()` is inherently
  nondeterministic).
- `parity-manual.mjs`: 145/0 (inputs replay + curated edges, markers
  revived identically on both sides, entropy pinned).
- `fuzz-parity.mjs`: 4000/0 random JSON-ish values.
- `gate`: all pass except accepted `size` FAIL (3.6x — JS-semantics
  engine: UTF-16 units, V8 JSON.stringify, wire marker decoding; same
  class as nous/web-tools).
- Consumer tests: `responses-parallel-tool-calls.test.js` 7/7; broader
  responses suites 122/124 — the 2 failures (`codex-tool-normalization`
  identity `toBe`, `headroom-responses-format` skip) reproduce identically
  with the original module (verified via stash) → pre-existing baseline,
  not port regressions.
