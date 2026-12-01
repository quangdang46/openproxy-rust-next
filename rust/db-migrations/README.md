# migrations-rs

Real Rust port of `src/lib/db/migrations/` (`latestVersion`) — typed domain
API, no JS-semantics engine in the default build. See
`docs/migration/real-crate-migration.md`.

## API

- `Migration { version, name }` + `MIGRATIONS: &[Migration]` — registry
  metadata (the JS `up(db)` migration functions are not ported).
- `latest_version() -> u32`

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (1 recorded case replayed)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature so
the JS wrapper `js/9router/src/lib/db/migrations/index.js` keeps working
until the db layer consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/migrations_rs.dll -> migrations_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
