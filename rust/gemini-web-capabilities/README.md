# gemini-web-capabilities-rs (gemini-web-capabilities)

Real Rust port of `open-sse/executors/gemini-web/capabilities.js` — the
request-contract guards for the Gemini Web executor (`isForcingToolChoice`,
`requestsThinkingBudget`, `checkGeminiWebUnsupportedControls`). gemini-web
types one flat prompt into the gemini.google.com editor, so `reasoning_effort`
above `"none"`/`"minimal"` and forcing `tool_choice` values are structurally
unhonorable and rejected up front. Plain `serde_json::Value` boundary; no
JS-semantics engine in the default build. See
`docs/migration/real-crate-migration.md`.

## API

- `is_forcing_tool_choice(&Value) -> bool` — `"required"`/`"any"`, or an
  object whose `type` normalizes to `"function"`/`"tool"`/`"any"`.
- `requests_thinking_budget(&Value) -> bool` — any normalized effort other
  than `"none"`/`"minimal"` (fails closed on unrecognized strings).
- `check_gemini_web_unsupported_controls(&Value) -> Option<UnsupportedControl>`
  — first violation (`reasoning_effort` before `tool_choice`) or `None`.
- `UnsupportedControl { param, message }` — fixed-literal violation record.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (468 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature
so the JS wrapper `js/9router/open-sse/executors/gemini-web/capabilities.js`
keeps working until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/gemini_web_capabilities_rs.dll -> gemini_web_capabilities_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the corpus (468/468).
