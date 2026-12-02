# clientdetector-rs (client-detector)

Real Rust port of `open-sse/utils/clientDetector.js` —
`detectClientTool` (UA / `x-app` / `openai-intent` / `x-initiator` /
`originator` / `body.userAgent` heuristics → CLI tool id) and
`isNativePassthrough` (`NATIVE_PAIRS` lookup with JS property-key
coercion). `ClientTool` enum + `Option<&Value>` boundary for JS
`undefined`; JS `TypeError`s surface as `Err(String)` with the bare V8
message. V8-exact `Number::toString` via `js-bridge` (pure Rust).
See `docs/migration/real-crate-migration.md`.

## API

- `detect_client_tool(Option<&Value>, Option<&Value>) -> Result<Option<ClientTool>, String>`
- `is_native_passthrough(Option<&Value>, Option<&Value>) -> Result<bool, String>`
- `ClientTool::{Antigravity, Claude, Codex, DeepseekTui, GeminiCli, GithubCopilot}` — `as_str()` gives the JS id.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (344 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs` incl. the binary wire) is compiled only under the non-default
`napi-compat` feature so the JS wrapper
`js/9router/open-sse/utils/clientDetector.js` keeps working until
openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/clientdetector_rs.dll -> clientdetector_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS
call site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the corpus (344/344).
