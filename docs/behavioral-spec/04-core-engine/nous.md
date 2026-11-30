# `open-sse/services/nous.js` — Nous Research model catalogue + API-key probe helpers

Source: `js/9router/open-sse/services/nous.js` (126 lines, 5 function exports
+ 14 `NOUS_*` URL/credential constants).
Port: `rust/nous` (`nous-rs` N-API crate).
Adapter: `nous.js` delegates all 5 functions; the constants stay JS (imported
by `open-sse/providers/registry/nous.js`).

Consumers: `open-sse/providers/registry/nous.js` (constants + `modelsFetcher`),
`open-sse/services/model.js` catalogue path, `src/app/api/models/test/ping.js`
credential probe, and `tests/unit/nous-provider.test.js`.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `normalizeNousModels(payload)` | `getRawModels`: array payload → itself; else first truthy of `payload?.data`/`?.models`/`?.results` (JS `||`), non-array → `[]`. Per element: `isTextCapable` (`architecture?.output_modalities` not an array, empty, or `includes("text")` — SameValueZero), then map: `id = typeof model?.id === "string" ? model.id.trim() : ""`, empty → dropped; `name = model.name \|\| id` (raw truthy value passes through, any type); `contextLength = asPositiveInteger(context_length ?? top_provider?.context_length)` — `Number(v)` must be a positive integer (`"2000"`→2000, `"0x10"`→16, `true`→1, `[5]`→5, `[]`→drop, `"Infinity"`→drop); `maxOutputTokens` from `top_provider?.max_completion_tokens` (no `??` fallback); `description` when truthy. Key order id, name, contextLength?, maxOutputTokens?, description?. Stable sort: `id.startsWith("nousresearch/")` first. | **Ported** |
| `normalizeNousFreeModels(payload)` | Same raw list, filtered to `isTextCapable` AND `isZeroPrice(pricing?.prompt)` AND `isZeroPrice(pricing?.completion)` (`v !== null && v !== undefined && Number(v) === 0` — `"0"`/`false`/`[]`/`-0` count, `null`/missing/`1`/`"x"` don't) AND `asPositiveInteger(context_length ?? top_provider?.context_length) >= 200000`. Then runs the full `normalizeNousModels` pipeline and stable-sorts by `(b.contextLength \|\| 0) - (a.contextLength \|\| 0)` descending. | **Ported** |
| `createNousApiKeyProbe(apiKey)` | `{url: NOUS_CHAT_COMPLETIONS_URL, options: {method:"POST", headers:{Authorization: `Bearer ${apiKey}`, "Content-Type":"application/json"}, body: JSON.stringify({model: NOUS_VALIDATION_MODEL, messages:[{role:"user",content:"ping"}], max_tokens:1, stream:false})}}`. `${apiKey}` is JS ToString (objects → `[object Object]`, arrays → join, `null`→`"null"`, ill-formed strings stay ill-formed via `$utf16`). | **Ported** |
| `isNousApiKeyAccepted(status)` | `status >= 200 && status < 300` after JS `ToNumber` (`"2e2"`→true, `"0x12C"`→300→false, `[200]`→true, `null`→0→false, `NaN`→false). | **Ported** |
| `getNousApiKeyValidationError(status)` | `status === 401 \|\| status === 403` (strict, numbers only — `"401"` misses) → `"Invalid or inactive API key"`; else `` `Unable to verify API key (Nous returned ${status})` `` with JS ToString. | **Ported** |

## Bridge conventions

- `safe_prop` reads own JSON properties only; primitives/markers read as
  `undefined`, matching `?.`/property access on JS primitives.
- `js_typeof`/`js_truthy`/`js_to_string_units`/`js_to_number`/
  `js_str_to_number`/`is_js_decimal_literal` replicate the sibling-crate
  helper set (account-fallback et al.): `$undefined`/`$num`/`$utf16`/`$bigint`/
  `$map`/`$set`/`$bytes`/`$buffer`/`$date` markers, `Number()` coercion
  (hex `0x`, binary `0b`, octal `0o`, `Infinity`, decimal literals, array
  join), `String()` coercion (array `join(",")`, `[object Object]`,
  `[object Map]`/`[object Set]`).
- `trim`/`ToNumber` whitespace is the full JS `WhiteSpace`+`LineTerminator`
  set incl. `FEFF`, applied on UTF-16 units so lone surrogates survive
  (`id`/`Authorization`/error strings emit `$utf16` markers when needed).
- Both sorts go through `js::sort` (V8 TimSort replica for <64 elements);
  comparators are consistent total orders, so stability is preserved.
- `PROBE_BODY` is the exact `JSON.stringify` output (fixed key order).

## Bugs caught by parity/fuzz

- None on first pass — 281 recorded cases matched immediately; 221 curated
  inputs covered the coercion edges above.

## Verification

- `rust-anything record`: **281 cases** (60 generated + 221 curated via
  `gen-inputs.mjs`/`inputs.jsonl`).
- `rust-anything diff`: **281/281**.
- `parity-manual.mjs`: **299 pass / 2 fail** — the 2 fails are `$date`
  marker args where JS `Date#toString()` is locale/TZ-bound
  (`Fri Jan 02 2026 ... GMT+0700`); cannot cross the JSON wire
  deterministically. Same accepted divergence as sibling units.
- `fuzz-parity.mjs`: **40000/40000**.
- `tests/unit` nous consumers: **36/36** (nous-provider,
  nous-provider-routes, nous-attribution).
- Crate: fmt/clippy/cargo-test clean; `rust-anything build` + `diff`
  281/281; `gate` all pass except `size` (492 Rust lines vs 92 JS
  lines — the JS-`ToNumber`/`ToString`/whitespace engine dominates;
  accepted, same as `sse.js`).

## Known divergences

- `$date` inputs: `Number(date)` would be epoch-ms and `String(date)` is
  locale/TZ-dependent; the port yields `NaN`/`"Invalid Date"`. Only
  reachable via hand-built marker args — never from JSON API payloads.
  This is the source of the 2 manual-parity fails above.
- `$bytes` in `String()`: comma-joined byte values; `$buffer` implements
  real Buffer `toString()` UTF-8 lossy decode.
