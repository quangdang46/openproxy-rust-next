# encoding-rs (qoder-encoding)

Real Rust port of `open-sse/shared/qoder/encoding.js` —
`qoderEncodeBody`, the Qoder WAF-bypass body encoding (base64 →
thirds-reorder → custom-alphabet substitution; send with `&Encode=1`).
`&[u8] -> String`, infallible; no JS-semantics engine in the default
build. See `docs/migration/real-crate-migration.md`.

## API

- `qoder_encode_body(&[u8]) -> String` — deterministic encoding;
  `b""` → `""`.
- `QODER_CUSTOM_ALPHABET` — the substitution alphabet.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (200 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature
so the JS wrapper `js/9router/open-sse/shared/qoder/encoding.js` keeps
working until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/encoding_rs.dll -> encoding_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
