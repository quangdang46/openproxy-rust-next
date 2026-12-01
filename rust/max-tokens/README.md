# max-tokens

Real Rust port of `js/9router/open-sse/translator/formats/maxTokens.js`
(`adjustMaxTokens`) — typed domain API, no JS-semantics engine in the
default build. See `docs/migration/real-crate-migration.md`.

## API

- `MaxTokensInput { max_tokens, has_tools, thinking_budget_tokens }` +
  `MaxTokensInput::from_body(&serde_json::Value)`
- `adjust_max_tokens(&MaxTokensInput, ceiling: Option<f64>) -> f64`
- `DEFAULT_MAX_TOKENS` (64 000), `DEFAULT_MIN_TOKENS` (32 000),
  `BUDGET_TOKENS_BUFFER` (1 024)

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (586 recorded cases replayed)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature so
the JS wrapper `js/9router/open-sse/translator/formats/maxTokens.js` keeps
working until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/max_tokens.dll -> max_tokens.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` and the JS wrapper
+ `.maxTokens.orig.js` once the JS call site is retired.

## Recorded oracle (kept)

`cases.jsonl` (2 130 cases), `inputs.jsonl`, `oracle.mjs`,
`parity-manual.mjs`, `fuzz-parity.mjs`, `gen-inputs.mjs`,
`recorded-from.json`, `rust-anything.json` remain as the behavioral oracle;
`tests/recorded.rs` replays the typed-representable subset.
