# cursor-resp

Real Rust port of `js/9router/open-sse/translator/response/cursor-to-openai.js`
(`cursorToOpenAIResponse`) — `serde_json::Value` passthrough, no
JS-semantics engine in the default build. See
`docs/migration/real-crate-migration.md`.

## API

- `cursor_to_openai_response(&Value) -> Option<&Value>` — `Some(chunk)`
  for truthy chunks, `None` for falsy (JS `null`). `state` is unused in
  the original and dropped.

`Value` is kept deliberately: the translator is identity on an arbitrary
JSON chunk (passthrough-translator exception, plan §2.3).

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (272-case corpus replay)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`, `.cursor-to-openai.orig.js` oracle) is compiled only under the
non-default `napi-compat` feature so the JS wrapper keeps working until
openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/cursor_resp.dll -> cursor_resp.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs`, the `.orig.js`
oracle and the `wireSafe` delegation once the JS call site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `inputs.jsonl`, `oracle.mjs`, `parity-manual.mjs`,
`fuzz-parity.mjs`, `gen-inputs.mjs`, `recorded-from.json`,
`rust-anything.json` remain as the behavioral oracle; `tests/recorded.rs`
replays the typed-representable subset.
