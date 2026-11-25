# `open-sse/services/grokCliModels.js` — Grok CLI model catalog parsing

Source: `js/9router/open-sse/services/grokCliModels.js` (174 lines, 2 exports).
Port: `rust/grok-cli-models` (`grokclimodels-rs` N-API crate).
Adapter: `grokCliModels.js` delegates `parseGrokCliModels`; the async
`resolveGrokCliModels` fetch/OAuth-refresh half and private `buildHeaders`
stay JS-side.

The module fetches Grok CLI's `/models` endpoint and normalizes entries
into the internal model shape. Only the pure parse half is portable.

## Exports

| Export | Behavior |
|---|---|
| `parseGrokCliModels(data)` | `modelEntries(data)` → per `[key, raw]` pair: string `raw` wraps as `{id: raw}`; non-object/array items skipped. `id` = `String(item.id ?? item.model_id ?? item.modelId ?? item.model ?? item.slug ?? key ?? item.name ?? "").trim()` — first **non-nullish** (`??`, not `||`) wins; empty/duplicate ids skipped (`seen` Set). Model = `{...item, id, name: display_name ?? displayName ?? name ?? id}` (raw `name`, no coercion). `contextLength`/`maxOutputTokens` = `Number(?? chain)` kept only when finite && > 0. `id === "grok-build"` forces `contextLength ||= 500000`, `maxOutputTokens ||= 64000` (JS-falsy LHS only — a truthy spread value like `"abc"` survives). |
| `resolveGrokCliModels` | **js_only** — async fetch + 401/403 → `refreshProviderCredentials` retry; calls the ported `parseGrokCliModels`. |

## `modelEntries(data)` shapes

- `Array.isArray(data)` → `[null, item]` pairs.
- Else `data?.data ?? data?.models ?? data?.results ?? []` (nullish chain,
  optional-chained reads never throw) → array → `[null, item]`; truthy
  non-array object → `Object.entries`; else `[]`.
- `Object.entries`/`{...item}` spread order is JS-canonical: integer-index
  keys (`"0"`..`"4294967294"`, no leading zeros) ascending **first**, then
  remaining keys in insertion order.

## Fidelity notes

- `??` chains skip only `null`/`undefined` — `0`, `""`, `false` **stop** the
  chain (e.g. `modelId: 0` yields id `"0"`).
- `String()`/`Number()` coercions are full JS semantics: arrays join via
  `toString` (`[100]`→100, `[1,2]`→NaN), `"0x10"`→16, lone-surrogate
  strings preserved via `$utf16` markers.
- Item skip predicate: `!item || typeof !== "object" || Array.isArray` —
  arrays are skipped even though `modelEntries` can emit them as `raw`.
- Marker objects that are `typeof "object"` (Map/Set/Date/Uint8Array) pass
  the item check; their prop reads miss like JS boxed reads.

## Verification

- Recorded diff: **1228/1228** cases (`cases.jsonl` via `gen-inputs.mjs`).
- Manual parity: **4028/4028** (`parity-manual.mjs` — randomized
  data/item/key pools incl. integer-like keys, `grok-build` defaults,
  `||=` falsy edges, deepStrictEqual + key-order check).
- Consumer test: `tests/unit/grok-cli-models.test.js` — **2/2**.
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
