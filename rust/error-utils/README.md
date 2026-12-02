# error-rs (error-utils)

Real Rust port of the pure half of `open-sse/utils/error.js` —
`buildErrorBody`, the OpenAI-compatible error envelope builder
(`ERROR_TYPES`/`DEFAULT_ERROR_MESSAGES` tables, JS property-key coercion
on `statusCode`, `||` fallback on `message`). `ErrorBody` struct +
`to_value()`; `Response`/async/`Date.now` exports stay JS (`js_only`).
JS-exact `Number(str)` parsing (radix literals, `Infinity`) and
V8-exact `Number::toString` via `js-bridge` (pure Rust). See
`docs/migration/real-crate-migration.md`.

## API

- `build_error_body(&Value, &Value) -> ErrorBody` — infallible.
- `ErrorBody { message: Value, error_type: &'static str, code: &'static str }` + `to_value()`.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (521 recorded cases, 421 replayed)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs` incl. the binary wire) is compiled only under the non-default
`napi-compat` feature so the JS wrapper
`js/9router/open-sse/utils/error.js` keeps working until openproxy
consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/error_rs.dll -> error_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS
call site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the corpus (421/521 —
100 `$num` non-finite status-code cases are unrepresentable in plain
JSON, documented divergence).
