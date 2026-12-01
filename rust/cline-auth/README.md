# clineauth-rs

Real Rust port of `open-sse/shared/clineAuth.js` (`getClineAccessToken`,
`getClineAuthorizationHeader`) — typed domain API, no JS-semantics engine
in the default build. `buildClineHeaders` stays JS-only. See
`docs/migration/real-crate-migration.md`.

## API

- `cline_access_token(&str) -> String` — trims, normalizes `workos:` /
  WorkOS-JWT tokens.
- `cline_authorization_header(&str) -> String` — `"Bearer <token>"` or `""`.

String-only: JS non-string arguments all map to `""`, which callers
express by passing `""`.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (24 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature so
the JS wrapper `js/9router/open-sse/shared/clineAuth.js` keeps working
until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/clineauth_rs.dll -> clineauth_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
