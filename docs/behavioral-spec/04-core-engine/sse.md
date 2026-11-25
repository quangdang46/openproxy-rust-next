# sse — SSE frame builders (`sseChunk`, `chatChunkSse`)

Source: `js/9router/open-sse/utils/sse.js` (9Router
`open-sse/utils/sse.js`, 14 lines, no imports).
Crate: `rust/sse` (N-API, `sse-rs`).

Consumers: many executors + `handlers/chatCore/streamingHandler.js`,
`handlers/responsesHandler.js`, `executors/cursor.js` (`chatChunkSse`).

## Ported (RUST_PASS)

`sseChunk(data)`:

- Returns `` `data: ${JSON.stringify(data)}\n\n` `` — a JS `JSON.stringify`
  reimplemented in `src/port.rs` (`write_json`), because V8's built-in
  cannot be called from Rust. Semantics preserved:
  - `undefined` (wire `$undefined`) at top level → literal text
    `data: undefined\n\n` (template `${undefined}`).
  - Object members that are `undefined` are **omitted**; array elements
    become `null`. Nested markers are handled recursively.
  - `$num` (NaN/±Infinity/−0) → `null`; plain numbers via JS
    `Number.prototype.toString` (`crate::js::number_to_string`).
  - `$bigint` → `TypeError: Do not know how to serialize a BigInt`
    (exact V8 message).
  - `$utf16` → string with lone-surrogate handling via
    `String::from_utf16_lossy`.
  - `$bytes` (Uint8Array) → `{"0":b0,"1":b1,…}`.
  - `$date` → `Date.prototype.toJSON` → ISO-8601 millis `…Z`, or `null`
    for `Invalid`/unparseable (chrono RFC3339 parse + reformat).
  - `$map`/`$set` → `{}` (JSON.stringify of Map/Set); `$buffer` →
    `{"type":"Buffer","data":[…]}`.
  - Non-finite JSON numbers (`Value::Number` NaN/Inf cannot occur through
    serde_json but `$num` markers can) → `null`.

`chatChunkSse({ id, created, model, delta, finishReason = null })`:

- **No `= {}` default** on the destructured parameter, so `undefined` →
  `TypeError: Cannot destructure property 'id' of 'undefined' as it is
  undefined.` and `null` → `TypeError: Cannot destructure property 'id'
  of 'object null' as it is null.` (exact V8 messages; primitives coerce
  to `{}`).
- `finishReason = null` default applies only when the property is
  `undefined`; explicit `null` stays `null`.
- Builds `{ id, object:"chat.completion.chunk", created, model,
  choices:[{ index:0, delta, finish_reason }] }` with that exact key order;
  `undefined` members are dropped by `JSON.stringify` (e.g.
  `chatChunkSse({})` → `{"object":"chat.completion.chunk","choices":
  [{"index":0,"finish_reason":null}]}`).
- Delegates to the same `sseChunk` path.

## Bridge boundary

- `chatChunkSse`'s destructured arg crosses as a single `Value`; `args:[]`
  (missing arg) maps to the `undefined` throw — verified by recording.
- JS adapter (`open-sse/utils/sse.js`) is a pure re-export; no flattening
  needed since all inputs are JSON-serializable.

## Verification

- `rust-anything record`: 51 cases (29 `sseChunk` + 22 `chatChunkSse`,
  incl. `inputs.jsonl` edge cases: undefined/null/no-arg, `$num`,
  `$utf16`, `$bigint` throw, `$date`, `$map`/`$set`/`$buffer`, `$bytes`,
  nested undefined omission) — **diff 51/51**.
- JS smoke through the adapter: chunk strings, destructure TypeErrors,
  BigInt TypeError all match V8 text.
- `cargo fmt`, `clippy -D warnings`, `cargo test` clean.
- `gate`: all pass except `size` (177 Rust lines vs 12 JS lines, 14.8x —
  inherent: the port reimplements `JSON.stringify`, which V8 provides for
  free; heuristic over-counts per pitfalls.md) and the known env-wide
  `rust-anything build` manifest-path bug + expected stale-recording
  fingerprint after adapter conversion (same as all prior units).
- No dedicated repo test file exists for this util; consumers exercise it
  indirectly.
