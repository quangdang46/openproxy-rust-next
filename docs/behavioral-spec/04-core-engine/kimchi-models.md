# `open-sse/services/kimchiModels.js` — Kimchi model catalog normalization

Source: `js/9router/open-sse/services/kimchiModels.js` (176 lines, 5 exports).
Port: `rust/kimchi-models` (`kimchimodels-rs` N-API crate).
Adapter: `kimchiModels.js` delegates `buildKimchiModelsUrl` +
`normalizeKimchiModel`; the fetch/cache half stays JS-side.

The module fetches Kimchi's live model metadata (`GET /v1/models/metadata`)
and normalizes each raw entry into the internal model shape. Only the pure
URL/normalize half is portable.

## Exports

| Export | Behavior |
|---|---|
| `buildKimchiModelsUrl(endpoint)` | `normalizeKimchiEndpoint(endpoint)` = `typeof endpoint === "string" ? endpoint.trim() : ""`, then `(raw \|\| KIMCHI_API).replace(/\/+$/, "")`; result + `"/v1/models/metadata?include_in_cli=true"`. |
| `normalizeKimchiModel(item)` | `null` for falsy/non-object `item`. `id` = first truthy of `slug\|id\|model\|name`; must be a non-blank-after-trim string else `null`. Builds `{...item, id: id.trim(), name: String(display_name\|\|displayName\|\|name\|\|id).trim(), provider: upstreamProvider, upstreamProvider, reasoning: item.reasoning===true, inputModalities: filter(input_modalities ∈ {"text","image"}), kind/type: "imageToText" if image present else "llm", capabilities: {vision, reasoning, [contextWindow], [maxOutput], [upstreamProvider]}, [contextLength], [maxOutputTokens]}`; `provider === "anthropic"` appends `compat = {supportsReasoningEffort:false, cacheControlFormat:"anthropic"}` **last**. |
| `getCachedKimchiModelMetadata` | **js_only** — reads module-level `metadataByModelId` Map populated only by `rememberModels` inside the js_only fetch path. |
| `resolveKimchiModels` | **js_only** — async `proxyAwareFetch` + sha256 `cacheKey` + 5-min `catalogCache` TTL; maps raw models through the ported `normalizeKimchiModel`. |
| `clearKimchiCatalog` | **js_only** — clears both JS-side Maps. |

## Fidelity notes

- `limits` accepts any truthy object (`typeof === "object"`, arrays
  included); absent/non-object → `{}`.
- `contextLength`/`maxOutputTokens` = `Number(limits.X \|\| item.Y \|\|
  item.Z) || undefined` — first **JS-truthy raw** candidate wins, then
  `Number()` coercion (arrays join via `toString`, e.g. `[100]`→100;
  `"0x10"`→16; `"abc"`→NaN→omitted). `0`/`NaN` → key omitted.
- All string handling is UTF-16-unit exact: `id`/`name`/`provider` keep lone
  surrogates via `$utf16` wire markers; `.trim()` uses the JS whitespace set.
- `{...item}` spread preserves JS key-insertion order: existing keys are
  overwritten **in place**, new keys append in literal order, `compat` last.
- `input_modalities` filter keeps only exact `"text"`/`"image"` strings
  (`"TEXT"`, numbers, nested arrays dropped).
- `name` fallback `|| id` uses the **untrimmed** id; the final `.trim()`
  makes it equivalent.

## Verification

- Recorded diff: **1749/1749** cases (`cases.jsonl` via `gen-inputs.mjs`).
- Manual parity: **3461/3461** (`parity-manual.mjs` — randomized
  slug/id/name/provider/limits/modalities pools, lone-surrogate strings,
  deepStrictEqual + key-order check).
- Consumer tests: `tests/unit/kimchi.test.js` +
  `kimchi-strip-reasoning.test.js` — **30/30**.
- `cargo fmt` / `clippy -D warnings` clean.
