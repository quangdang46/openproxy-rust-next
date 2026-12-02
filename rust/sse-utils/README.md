# utils-rs (sse-utils)

Real Rust port of `src/sse/utils/logger.js` — the two ported exports
`fmtThink` (thinking-intent → log label) and `maskKey` (API-key masking).
The console-I/O exports (`line`, `debug`, `request`, …) stay JS-only.
No JS-semantics engine in the default build. See
`docs/migration/real-crate-migration.md`.

## API

- `ThinkMode` — `{ mode, budget?, level? }` intent enum
  (`Disabled`/`Auto`/`Budget(f64)`/`Level(String)`).
- `fmt_think(Option<&ThinkMode>) -> Option<String>` — `"off"`/`"auto"`/
  `"{n}k"`/raw budget/level label; `None` ≡ JS `null`.
- `mask_key(&str) -> String` — `"<first4>...<last4>"` on UTF-16 units,
  `"***"` under 8 units.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (24 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature
so the JS wrapper `js/9router/src/sse/utils/logger.js` keeps working
until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/utils_rs.dll -> utils_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
