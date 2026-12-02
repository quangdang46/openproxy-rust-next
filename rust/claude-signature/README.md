# claudesignature-rs

Real Rust port of `open-sse/utils/claudeSignature.js` — Claude
thinking-signature validation (`hasClaudeSignaturePrefix`,
`isValidClaudeSignature`; E-form single-layer / R-form double-layer
base64 with the `0x12` marker byte, `#` cache-prefix strip,
Node-lenient base64). `&str -> bool`; no JS-semantics engine in the
default build. See `docs/migration/real-crate-migration.md`.

## API

- `has_claude_signature_prefix(&str) -> bool`
- `is_valid_claude_signature(&str) -> bool`
- `MAX_CLAUDE_SIGNATURE_LEN`, `CLAUDE_SIGNATURE_MARKER` — limits/marker.

## Tests

```sh
cargo test        # unit.rs (typed) + recorded.rs (24 recorded cases)
```

## Transition bridge (`napi-compat`)

The rust-anything scaffold (`src/{js,utf16,wire,port}.rs`, `src/napi.rs`,
`index.cjs`) is compiled only under the non-default `napi-compat` feature
so the JS wrapper `js/9router/open-sse/utils/claudeSignature.js` keeps
working until openproxy consumes the real API:

```sh
cargo build --features napi-compat
# copy target/debug/claudesignature_rs.dll -> claudesignature_rs.node (Windows)
```

Sunset: delete the feature, scaffold modules, `index.cjs` once the JS call
site is retired.

## Recorded oracle (kept)

`cases.jsonl`, `recorded-from.json`, `rust-anything.json` remain as the
behavioral oracle; `tests/recorded.rs` replays the typed-representable
subset.
