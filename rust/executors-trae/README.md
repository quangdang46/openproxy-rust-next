# executors-trae

Real Rust port of `flattenQuery` from 9router
`js/9router/open-sse/executors/trae.js:22-42`, recorded from
`rust/executors-trae-oracle-tmp/oracle.mjs`.

## API

- `flatten_query(&[Message]) -> String` — typed messages (`Message`,
  `MessageContent`, `MessagePart`, `MessageRole`) to the JSON-encoded
  Trae query block (`TraeQueryBlock`, `QueryData`).
- `flatten_query_value(&Value) -> Result<String, String>` — plain-JSON
  request-body edge; non-iterable messages raise the recorded V8 error.

The `TraeExecutor` class, session network flow and SSE handling stay in
JS (`js_only` in the oracle).

## Tests

```sh
cargo test                       # 12/12 recorded cases + 8 unit tests
cargo test --features napi-compat
```

`src/{js,utf16,wire,port}.rs` and `src/napi.rs` are the rust-anything
scaffold, compiled only under the non-default `napi-compat` feature for
the JS transition. See `docs/migration/real-crate-migration.md` §6a.
