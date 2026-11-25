# upstreamHeaders — forward-safe upstream response header filter

Source: `js/9router/open-sse/utils/upstreamHeaders.js` (9Router
`open-sse/utils/upstreamHeaders.js`, ~12 lines, no imports).
Crate: `rust/upstream-headers` (N-API, `upstreamheaders-rs`).

Consumers: executors that pass through upstream response headers (e.g.
`anthropic-gateway-passthrough` path; test
`tests/unit/anthropic-gateway-passthrough.test.js`).

## Ported (RUST_PASS)

`upstreamResponseHeaders(headers)`:

- `typeof headers?.forEach !== "function"` → `{}`. JSON-representable values
  with `forEach`: **Array**, **Map** (`$map` marker), **Set** (`$set` marker).
  Everything else (null, undefined, primitives, plain objects) → `{}`.
- Iterates `forEach((value, name) => …)`:
  - Array: callback gets `(element, index)` → `name` is a Number →
    `name.toLowerCase is not a function` TypeError on the first element;
    empty array → `{}`.
  - Map (`$map: [[k,v],…]`): callback `(value, key)` → `name = key`.
  - Set (`$set: […]`): callback `(value, value)` → `name = value`.
- `const key = name.toLowerCase()` runs for **every** pair before the filter
  (non-string name throws even when it would not match). JS `toLowerCase`
  approximated with Rust `str::to_lowercase` (Unicode default mapping;
  header names are ASCII in practice).
- Keeps keys in `FORWARDED = {retry-after, x-should-retry}` or starting with
  `anthropic-ratelimit-` (after lowercasing). Result `out[key] = value`
  preserves value verbatim and insertion order.
- `out["__proto__"] = <string>` is a silent no-op in JS → `__proto__` is
  dropped for every value shape.

## Bridge boundary

Real `Headers`/forEach objects cannot cross N-API (`wDyn` rejects
non-plain objects; JSON.stringify(Headers) → `"{}"`). The JS adapter
(`open-sse/utils/upstreamHeaders.js`) flattens forEach-capable non-Array
inputs to `[[name, value], …]` and calls the adapter-only export
`upstreamResponseHeadersPairs` (added to `index.cjs` + `lib.rs`, not a JS
unit export). Arrays fall through to `upstreamResponseHeaders` so the
TypeError/empty-array semantics stay exact. Map/Set also take the pairs
path with identical callback argument order.

Known codec caveat (shared with other units): a plain object literally shaped
`{"$map": [[k,v],…]}` or `{"$set": […]}` is indistinguishable from a real
Map/Set after JSON encoding — the port treats single-key `$map`/`$set`
objects as the corresponding JS builtins. Such inputs never occur in
practice and are excluded from `inputs.jsonl`.

## Verification

- `rust-anything record` + `inputs.jsonl`: **25/25 cases match** (6 throws:
  non-empty arrays → `name.toLowerCase is not a function`).
- Manual bridge check: real `Headers` → correct filtered object; `Map` →
  pairs path; `null`/plain object/`[]` → `{}`.
- Repo test `tests/unit/anthropic-gateway-passthrough.test.js`: 7/7.
- `cargo fmt` / `clippy -D warnings` / `cargo test`: clean.
- `rust-anything gate`: all pass except the known env-wide
  `rust-anything build` manifest-path bug; "recording" check flags the
  expected stale fingerprint because the JS file is now the adapter
  (re-recorded against the restored original — 25/25).
