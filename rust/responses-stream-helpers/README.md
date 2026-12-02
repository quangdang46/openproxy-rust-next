# responsesstreamhelpers-rs

Real Rust port of `open-sse/utils/responsesStreamHelpers.js` — the two
pure exports (`getOpenAIResponsesEventName`,
`isOpenAIResponsesTerminalEvent`); the encoder/`formatSSE` functions stay
JS-only. `serde_json::Value` at the boundary (passthrough exception,
plan §2.3); no JS-semantics engine in the default build. See
`docs/migration/real-crate-migration.md`.

## API

- `openai_responses_event_name(&Value, &Value) -> Option<Value>`
- `is_openai_responses_terminal_event(&Value, &Value) -> bool`

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (178 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature so
the JS wrapper `js/9router/open-sse/utils/responsesStreamHelpers.js` keeps
working until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/responsesstreamhelpers_rs.dll -> responsesstreamhelpers_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
