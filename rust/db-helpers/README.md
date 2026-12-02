# helpers-rs (db-helpers)

Real Rust port of `src/lib/db/helpers/` — `parseJson`, `stringifyJson`
(`jsonCol.js`) and `stripNullBytes` (`nullBytes.js`), the SQLite
JSON/text column guards. Plain `serde_json::Value` boundary; V8-exact
`Number::toString` via `js-bridge` (pure Rust, no napi). See
`docs/migration/real-crate-migration.md`.

`makeKv`, `getMeta`, `setMeta`, `getMetaSync`, `setMetaSync` stay JS
(`js_only` — SQLite adapter I/O).

## API

- `parse_json(&Value, Option<&Value>) -> Value` — `JSON.parse` with
  fallback for nullish input and parse failures; non-strings pass through.
- `stringify_json(&Value) -> String` — `JSON.stringify` text.
- `strip_null_bytes(&Value) -> Value` — removes `\0` from top-level
  strings; everything else passes through.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (127 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,port,wire}.rs`, `src/napi.rs`,
`index.cjs` incl. the binary wire) is compiled only under the non-default
`napi-compat` feature so the JS wrappers under
`js/9router/src/lib/db/helpers/` keep working until openproxy consumes
the real API:

```sh
cargo build --features napi-compat
# copy target/debug/helpers_rs.dll -> helpers_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS
call sites are retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the corpus (127/127).
