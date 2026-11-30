# `open-sse/utils/usageTracking.js` — token usage extract/normalize/estimate

Source: `js/9router/open-sse/utils/usageTracking.js` (~470 lines, 14 exports).
Port: `rust/usage-tracking` (`usagetracking-rs` N-API crate, ~1276 lines —
the size is the JS-semantics engine: `ToNumber`/`ToString`/`ToPropertyKey`,
`JSON.stringify` length accounting, UTF-16 units).
Adapter: `usageTracking.js` delegates the 11 pure functions; `COLORS`,
`DEBUG_USAGE`, `getTimeString`, `logUsage` stay JS (env/console I/O).
Original kept at `.usageTracking.orig.js` for parity harnesses.

Consumers: `open-sse/utils/stream.js` (extractUsage, mergeUsage,
hasValidUsage, estimateUsage, logUsage, addBufferToUsage,
filterUsageForFormat, COLORS), `open-sse/handlers/chatCore/
nonStreamingHandler.js` (addBufferToUsage, filterUsageForFormat),
`open-sse/handlers/chatCore/requestDetail.js` (canonicalizeUsage),
`open-sse/executors/cursor.js` (estimateUsage). Covered by
`tests/unit/extract-usage-cache-shapes.test.js`,
`tests/unit/cached-token-usage.test.js`,
`tests/unit/antigravity-nonstream-usage-3260.test.js`,
`tests/unit/cached-token-e2e.test.js`.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `addBufferToUsage(usage)` | Non-object/falsy → returned unchanged. Shallow-copies own enumerable props, then `+= 2000` (`BUFFER_TOKENS`) on `input_tokens`/`prompt_tokens`/`total_tokens` **only when `!== undefined`**; if `total_tokens` absent but both `prompt_tokens` and `completion_tokens` are defined, sets `total_tokens = prompt + completion` via JS `+`. | **Ported** |
| `filterUsageForFormat(usage, targetFormat)` | Non-object/falsy → unchanged. `formatFields[targetFormat]` lookup: own keys `claude`/`gemini`/`openai-responses`/`default`; `gemini-cli`/`antigravity` → gemini list; `openai-response` → responses list; anything else → default list. `Object.prototype` members (`__proto__`, `constructor`, `toString`, …) resolve to inherited non-iterable values → `TypeError: fields is not iterable`. Picks fields where `usage[field] !== undefined`, in list order. | **Ported** |
| `normalizeUsage(usage)` | Picks the canonical numeric fields (`prompt_tokens`, `completion_tokens`, `total_tokens`, `cached_tokens`, `reasoning_tokens`, cache-read/creation aliases) with `Number()` coercion (`assignNumber`); `prompt_tokens_details`/`completion_tokens_details` copied only when truthy objects. Empty result → `null`. | **Ported** |
| `canonicalizeUsage(usage)` | Folds provider-native shapes into OpenAI canonical: Claude `input/output_tokens` (+cache fields) and Gemini `promptTokenCount`/`candidatesTokenCount`/`thoughtsTokenCount` etc. → `prompt_tokens`/`completion_tokens`/`cached_tokens`/`reasoning_tokens`/`total_tokens`; cached-tokens precedence and `cache_creation_input_tokens` first-write rules preserved; already-canonical input passes through (idempotent). | **Ported** |
| `hasValidUsage(usage)` | `true` iff any of `prompt_tokens`, `completion_tokens`, `total_tokens`, `input_tokens`, `output_tokens`, `promptTokenCount`, `candidatesTokenCount` is a `typeof "number"` value `> 0`. | **Ported** |
| `extractUsage(chunk)` | Five chunk dialects: Claude `message_start` (`message.usage`) and `message_delta` (`usage`) with `input/output_tokens` + cache fields; OpenAI Responses `response.completed`/`response.done` (`response.usage`, `input/output_tokens` preferred over `prompt/completion_tokens`, `input_tokens_details.cached_tokens` → `prompt_tokens_details`); OpenAI chat `usage` (requires `prompt_tokens !== undefined`; `cached_tokens` = `prompt_tokens_details.cached_tokens \|\| prompt_cache_hit_tokens` with **no trailing `\|\| 0`** — last operand passes through raw); Gemini `usageMetadata` (top-level, else `response.usageMetadata`; `promptTokenCount`/`candidatesTokenCount`/`totalTokenCount`/`cachedContentTokenCount`/`thoughtsTokenCount`); Ollama NDJSON (`done === true` && `typeof prompt_eval_count === "number"`; `prompt_eval_count + eval_count` via JS `+`). All funnel through `normalizeUsage`; no match → `null`. | **Ported** |
| `mergeUsage(prev, next)` | Falsy `prev` → `next` if truthy else `null`; falsy `next` → `prev`. Otherwise copies `prev`'s own entries, then per `next` entry: finite `typeof "number"` values → `Math.max(existing \|\| 0, v)`; truthy `typeof "object"` values (incl. arrays, Dates, Maps) → set wholesale; everything else (strings, null, false, 0, bigint, undefined) skipped. Integer-like keys keep canonical numeric-first ordering via `js_own_entries`. | **Ported** |
| `estimateInputTokens(body)` | Non-object/falsy → 0. Else `Math.ceil(JSON.stringify(body).length / 4)`; `JSON.stringify` throwing (nested BigInt, lone-surrogate-free circular impossible via wire but BigInt yes) → catch → 0. Stringify length counted in **UTF-16 code units** with correct escaping (`\uXXXX` for control chars and lone surrogates = 6 units, `\"`, `\\`, `\n` etc.). | **Ported** |
| `estimateOutputTokens(contentLength)` | `!contentLength \|\| contentLength <= 0` → 0 (relational compare: bigint compares fine, NaN → false). Else `Math.max(1, Math.floor(contentLength / 4))` — the `/` **throws `TypeError: Cannot mix BigInt`** on bigint input (checked *after* the `<= 0` guard, so `-5n` returns 0 without throwing). `NaN` → `Math.max(1, NaN)` = `NaN`. | **Ported** |
| `formatUsage(inputTokens, outputTokens, targetFormat)` | `targetFormat === FORMATS.CLAUDE` (strict string ===) → `{input_tokens, output_tokens, estimated:true}`; anything else → `{prompt_tokens, completion_tokens, total_tokens: inputTokens + outputTokens, estimated:true}` where `+` is real JS `+` (string concat wins incl. `string + bigint`; bigint+number throws). Result passed through `addBufferToUsage`. | **Ported** |
| `estimateUsage(body, contentLength, targetFormat = FORMATS.OPENAI)` | `formatUsage(estimateInputTokens(body), estimateOutputTokens(contentLength), targetFormat)`. | **Ported** |
| `COLORS`, `DEBUG_USAGE`, `logUsage` | ANSI palette; `LOG_USAGE_VERBOSE=1` gate; console line builder. | **JS kept** (env/console I/O) |

## Semantics pinned down

- `addBufferToUsage` guards on `!== undefined`, not truthiness: `null`,
  `false`, `0`, `""` fields still get `+= 2000` (e.g. `null + 2000 = 2000`,
  `"" + 2000 = "2000"`, `false + 2000 = 2000`).
- `total_tokens` recomputation inside `addBufferToUsage` uses JS `+`
  (`prompt_tokens`/`completion_tokens` may be strings → concatenation).
- `extractUsage` OpenAI-chat `cached_tokens` fallback chain has no trailing
  `|| 0`: `prompt_tokens_details?.cached_tokens || prompt_cache_hit_tokens`
  passes the raw last operand (undefined stays undefined → key omitted by
  `normalizeUsage`'s defined-check).
- `mergeUsage` number branch requires `typeof v === "number"` **and**
  `Number.isFinite`-equivalent (`as_number` finite check): `NaN`,
  `Infinity`, `-Infinity`, numeric strings, bigints all skip the max branch;
  objects (incl. arrays, Dates, Maps) that are truthy overwrite wholesale.
- `filterUsageForFormat` proto-member keys throw `TypeError` because
  `formatFields[key]` resolves an inherited `Object.prototype` member
  (function → not iterable). All 12 V8 proto members enumerated.
- `estimateInputTokens` counts `JSON.stringify` output length — key order,
  `undefined`-prop omission, `toJSON` (`Date` → ISO, `Buffer` →
  `{"type":"Buffer","data":[…]}`), typed-array index-object shape, Map/Set →
  `{}` all matter. Lone surrogates escape as `\uXXXX` (6 units).
- `estimateOutputTokens` bigint: relational `<=` allows bigint↔number, but
  `/` does not — the throw is reproduced exactly, including that negative
  bigints return 0 before reaching the division.
- `formatUsage`/`estimateUsage` `targetFormat` is a strict `===` against
  `FORMATS.CLAUDE`; every other value (including `"CLAUDE"`, arrays,
  objects) takes the OpenAI branch. The adapter coerces non-string /
  lone-surrogate formats to `FORMATS.OPENAI`, which is observationally
  identical since only `'claude'` is special-cased.

## Verification

- `rust-anything record`: **913 cases** (727 generated + 186 curated via
  `gen-inputs.mjs`/`inputs.jsonl`; re-recorded post-integration with
  `--module open-sse/utils/.usageTracking.orig.js` so the oracle stays the
  true JS original — 5 cases throw).
- `rust-anything diff`: **913/913**.
- `parity-manual.mjs`: **493 pass / 1 fail** — the fail is
  `filterUsageForFormat(u, {toString: () => 'claude'})`: a *callable*
  `toString` cannot cross the JSON/binary wire (same documented bridge
  limit as prior units); upstream `targetFormat` is always a `FORMATS`
  string constant.
- `fuzz-parity.mjs`: **79648/80000** — all 352 fails are `Date` values in
  `+`/`ToString` concat paths: V8 `Date#toString()` is locale/timezone-bound
  (`"Thu Jan 01 1970 08:00:00 GMT+0800 (Indochina Time)") and unrecoverable
  in Rust; the port emits `"Invalid Date"` (same accepted `$date`
  divergence as `nous`, `provider-pricing`, `gemini-web-mode-selection`).
  `Invalid Date` objects themselves round-trip correctly (harness
  normalizes them — `deepStrictEqual` treats two NaN-time Dates as
  unequal even for identical values).
- Consumer tests: `extract-usage-cache-shapes` 8/8, `cached-token-usage`
  pass; `antigravity-nonstream-usage-3260` and `cached-token-e2e` fail at
  `@/lib/*` alias resolution — pre-existing environment issue, unrelated
  (they fail before reaching `usageTracking`).
- `rust-anything gate`: **all pass** (fmt, clippy, cargo test 6/6, size
  2.3x, panics, api 11 exports, behavior 913/913).

## Known divergences

- `$date` → `Date#toString()` in string-concat/`ToString` paths emits
  `"Invalid Date"` instead of the locale/TZ string — accepted, same class
  as prior `$date` divergences. `$date` → `Number()`/`<=`/`/` **is**
  exact (epoch-ms parser for the `toISOString` codec shape).
- Callable members (`toString`, `valueOf`, getters) cannot cross the wire;
  objects relying on them for property-key or `+` coercion diverge.
  Unreachable from real usage (formats are `FORMATS` constants; usage
  objects come from `JSON.parse` upstream bodies).
- `logUsage`, `COLORS`, `DEBUG_USAGE` intentionally remain JS.
