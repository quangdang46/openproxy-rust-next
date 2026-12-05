# executors-antigravity

Pure helpers of 9router `open-sse/executors/antigravity.js` (`sanitizeFunctionName`,
`stripBlacklisted`, `isImageModel`, `parseImageConfig`, `uuidFromSeed`) as a
real Rust crate. Generated N-API bindings remain available behind the
non-default `napi-compat` feature during the JS→Rust transition.

## Real API

- `sanitize_function_name(&Value) -> Result<SanitizedName, String>` — JS
  UTF-16-unit replace/prefix/`substring(0,64)`.
- `strip_blacklisted(Value) -> Result<Value, String>` — delete the seven
  fields in `REQUEST_BLACKLIST`.
- `is_image_model(&Value) -> bool` — `/image/i` test on `String(model)`.
- `parse_image_config(&Value) -> Result<ImageConfig, String>` — `WxH`
  suffix → `aspectRatio`, with JS `parseInt`/`gcd` semantics.
- `uuid_from_seed(Option<&str>) -> String` — sha256-derived UUID
  (`"antigravity"` for a falsy seed).

`SanitizedName::{WellFormed, IllFormed}` and `ImageConfig::to_value()`
carry the JS-shaped results. Documented coercions/divergences are in
`src/lib.rs`.

## Tests

- `tests/unit.rs` — typed domain tests.
- `tests/recorded.rs` — replays all 60 `cases.jsonl` recordings.

The `napi-compat` feature restores `index.cjs` / `rust-anything build`
behavior verbatim (`cargo build --features napi-compat`), including the
binary wire and the full JS-semantics port. It is scheduled for deletion
once the JS wrapper is retired (GOAL.md directive 4).
