# `open-sse/services/qoderModels.js` — Qoder PAT check + routable catalog

Source: `js/9router/open-sse/services/qoderModels.js` (~400 lines, 7 exports).
Port: `rust/qoder-models` (`qodermodels-rs` N-API crate).
Adapter: `qoderModels.js` delegates `isQoderPat` + `routableQoderModels`;
credential exchange, catalog fetch, caches, and invalidate/clear stay JS-side.

## Exports

| Export | Behavior |
|---|---|
| `isQoderPat(token)` | `typeof token === "string" && token.startsWith("pt-")` — ported. |
| `routableQoderModels(catalog)` | Flatten `catalog.models` + `catalog.rawConfigs` into `{id,name,hidden}` rows — ported. |
| `resolveQoderCredentials` | **js_only** — async PAT→job-token exchange (fetch, region/proxy). |
| `getQoderModelConfig` | **js_only** — async per-model config fetch. |
| `resolveQoderModels` | **js_only** — async catalog fetch + TTL cache + inflight dedup. |
| `invalidateQoderCatalog` / `clearQoderCatalog` | **js_only** — mutate JS-side `catalogCache`. |

## `routableQoderModels` semantics (V8-faithful)

- `!catalog` (any JS-falsy) → `[]`.
- `catalogKeys = new Set([...models.map(m=>m?.id), ...(rawConfigs ? [...rawConfigs.keys()] : [])])`
  built FIRST — its TypeErrors fire before any output:
  - `(catalog.models || []).map` missing → `TypeError: (catalog.models ||
    []).map is not a function or its return value is not iterable` (Array and
    TypedArray/Buffer markers have `.map`; strings/Maps/Sets/plain objects do
    not).
  - truthy `rawConfigs` without callable `.keys()` (or non-iterable return) →
    `TypeError: catalog.rawConfigs.keys is not a function or its return value
    is not iterable`. `Set.keys()` yields the set's *values*; `Map.keys()`
    the keys; Array/TypedArray `.keys()` the indices.
- Static fallback `QODER_STATIC_MODEL_CONFIGS` entries first, in
  `Object.entries` order (`smodel`→Sonus, `cmodel`→Cantus — embedded as a
  snapshot of `open-sse/shared/qoder/constants.js`): skipped when `!key`,
  already `seen`, or present in `catalogKeys`; emits `hidden:false`.
- `for (const m of catalog.models || [])`: falsy `m?.id` or `seen` → skip;
  `name = m.name || m.id` (`||` first-truthy, no coercion); `hidden:false`.
- `for (const [key, cfg] of catalog.rawConfigs || [])`: pair-destructures
  each item — non-iterable item → `TypeError: .for is not iterable` (V8's
  literal); string items destructure by code point; Map items yield
  `[k,v]`-entry pairs so `key`/`cfg` are the entry arrays themselves;
  falsy `key` or `seen` → skip; `name = cfg?.display_name || key`;
  `hidden:true`.
- Iteration is JS `for..of`: strings iterate code points, Sets values, Maps
  `[k,v]` entries, TypedArrays byte numbers; non-iterables throw
  `<desc> is not iterable (cannot read property Symbol(Symbol.iterator))`
  where desc is `number <n>` / `boolean true` / `bigint` / `object`.
- `seen`/`catalogKeys` are `Set`s — SameValueZero (NaN==NaN, ±0 equal,
  strings compare UTF-16 units).
- `catalog.models`/`catalog.rawConfigs` reads use plain `.` (not `?.`) — a
  truthy primitive catalog (`5`, `"x"`, `true`) boxes to `undefined` reads
  and yields the static-only list.

## Wire/codec notes

- All throws are V8 `TypeError`s; the port prefixes `TypeError: ` and
  `index.cjs`/`callRust` restore the class.
- `undefined` own-props, lone-surrogate strings (`$utf16`), `NaN`/`±0`
  (`$num`), bigint, Date, Uint8Array/Buffer, Map/Set markers round-trip via
  the standard index.cjs codec.

## Verification

- Recorded diff: **83/83** cases (`cases.jsonl` via `gen-inputs.mjs`;
  js_only exports filtered out — recorder only diffs ported surface).
- Manual parity: **116/116** (`parity-manual.mjs` — original `.orig.js` vs
  `index.cjs` AND vs the live adapter; catalogs cover Set/Map/TypedArray/
  string/primitive/rawConfigs destructure edges).
- Consumer tests: `qoder-model-catalog` + `qoder-context-tier` **22 pass**;
  `qoder-proxy-replay` 6 fails are pre-existing env issues (identical with
  the original stashed — undici/fetch-mock "first argument must be of type
  string or an instance of Buffer").
- `cargo fmt` / `clippy` / `cargo test` clean.
