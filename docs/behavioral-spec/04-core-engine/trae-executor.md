# Trae executor — query flattening

Scope: the one portable export of `js/9router/open-sse/executors/trae.js`
migrated to `rust/executors-trae` (`executors-trae`). Behavior is recorded
by `rust/executors-trae-oracle-tmp/oracle.mjs` (12 cases in
`rust/executors-trae/cases.jsonl`) and replayed by the crate's
`tests/recorded.rs`.

## `flattenQuery(messages)` — VERIFIED / RUST_PASS

- **Source**: `js/9router/open-sse/executors/trae.js:22-42`; called at
  `:179` to build `common_params.initial_message` for a SOLO chat session.
  Staged copy: `rust/executors-trae-oracle-tmp/oracle.mjs:7-29`.
- **Input**: `messages` is iterated with `for...of`; non-iterables throw
  `messages is not iterable` (recorded for `{}`, `null`, plain objects,
  numbers, booleans — `cases.jsonl:1,3-5,7,10-11`). Strings and the
  compat bridge's revived `Map`/`Set` are iterable in JS.
- **Per-message `content`** (read before `role`, `trae.js:26`): a string is
  used verbatim; an array maps each member: strings verbatim, truthy
  objects/arrays → `String(p.text ?? "")`, everything else → `""`,
  then `.join("")`. `null`/`undefined` message receivers throw the V8
  `Cannot read properties of null/undefined (reading 'content')`
  TypeError; other primitives yield `undefined` → `""`.
- **Per-message `role`** (`trae.js:36-38`): exact string `"system"` →
  `[System]\n` prefix, `"assistant"` → `[Assistant]\n`, everything else
  (including absent/null/non-string) → no prefix.
- **Output** (`trae.js:41`): `JSON.stringify([{ type: "text",
  data: { content: parts.join("\n\n") } }])` — a JSON-encoded string.
  `String()` uses V8 number formatting (`1e+21`, not Rust/serde
  notation) on plain JSON text values.
- **Rust**: typed `Message` / `MessageContent` / `MessagePart` /
  `MessageRole` inputs and `TraeQueryBlock` / `QueryData` outputs
  (`src/lib.rs`), with `flatten_query(&[Message]) -> String` and the
  `flatten_query_value(&Value) -> Result<String, String>` request-body
  edge. Property-read TypeErrors carry the bare V8 messages.
- **Oracle**: 12/12 recorded cases replay, 0 mismatches.
- **`js_only`**: `TraeExecutor` class, `STREAM_TIMEOUT_MS` (env),
  `TRAE_UA`, session creation, SSE handling, fetch
  (`rust/executors-trae-oracle-tmp/oracle.mjs:5`, `trae.js:44+`).

## Divergences (INTENTIONAL_CHANGE candidates)

- Wire-marker objects (`$undefined`, `$utf16`, `$num`, …) are
  rust-anything transport artifacts; the typed API treats them as
  ordinary JSON. `$map`/`$set` are the exception at the body edge — they
  are revived as iterable message sequences because JS iterates them.
  No marker cases are present in this corpus.
- JS `String()` of values with custom `toString`/`valueOf`, BigInt or
  Symbol is unrepresentable in plain JSON; plain-JSON coercion including
  V8 number formatting is preserved. Falsy `text` values (`0`,
  `false`, `""`) are kept verbatim: `??` falls back only on
  `null`/`undefined`.
