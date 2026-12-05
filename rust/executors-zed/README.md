# executors-zed

Real Rust port of the three pure helpers in 9router
`js/9router/open-sse/executors/zed.js` (`normalizeZedProvider`,
`unwrapZedLine`, `normalizeStatus`), recorded from
`rust/executors-zed-oracle-tmp/oracle.mjs`.

## API

- `normalize_zed_provider(Option<&Value>, Option<&Value>) -> ZedProvider` —
  exact Zed wire spellings (`as_str()` / `to_value()`).
- `unwrap_zed_line(Option<&Value>) -> Result<Option<ZedLine>, UnwrapError>`.
- `normalize_status(&Value) -> ZedStatus` (with `to_value()`).

Inputs are plain JSON because the JS original coerces unknown values;
outputs are typed. Executor wiring (translators, streams, `Date.now`,
fetch) remains in JS (`js_only` in the oracle).

## Tests

```sh
cargo test                       # 112/112 recorded cases + 9 unit tests
cargo test --features napi-compat
```

`src/{js,utf16,wire,port}.rs` and `src/napi.rs` are the rust-anything
scaffold, compiled only under the non-default `napi-compat` feature for
the JS transition. See `docs/migration/real-crate-migration.md` §6a.
