# `open-sse/services/copilotModels.js` — Copilot catalog filtering

Source: `js/9router/open-sse/services/copilotModels.js` (~150 lines, 2 exports).
Port: `rust/copilot-models` (`copilotmodels-rs` N-API crate).
Adapter: `copilotModels.js` delegates the **private** `expandCatalog`;
`resolveCopilotModels` (fetch + 401/403 token-refresh retry + TTL cache),
`clearCopilotModelCache`, `fetchCatalogRaw`, `buildHeaders`, `cacheKey`
stay JS-side.

Only the catalog filter is portable; everything else is network/state-bound.

## `expandCatalog(raw)` (private, ported)

`for (const m of raw)` → per item:

1. `!m || typeof m !== "object"` → skip.
2. `m.capabilities?.type !== "chat"` → skip (optional-chain read; any
   non-`"chat"` value incl. missing/non-string skips).
3. `m.policy && m.policy.state !== "enabled"` → skip (truthy `policy`
   requires `state === "enabled"`; falsy `policy` passes; primitive
   `policy` boxes to `undefined` state → skips).
4. `id = m.id`; `!id || seen.has(id)` → skip (`seen` is a JS `Set` —
   SameValueZero: `NaN` dedups, `-0`/`0` dedup, objects by identity).
5. Push `{id, name: m.name || id}` (`||` — first truthy, raw value kept).

`for..of` iterable semantics: arrays iterate; strings/TypedArrays/Map/Set
markers iterate to values that all skip downstream (chars/numbers/`[k,v]`
arrays); **non-iterables throw `TypeError: raw is not iterable`**.

## Exports

| Export | Status |
|---|---|
| `resolveCopilotModels` | **js_only** — async fetch + refresh + cache. |
| `clearCopilotModelCache` | **js_only** — clears JS-side cache Map. |
| `expandCatalog` | ported (private; not in `rust-anything.json` exports — recorder only sees module exports, same convention as `model-utils` `inferProviderFromModelName`). |

## Verification

- Manual parity: **4036/4036** (`parity-manual.mjs` — randomized
  capabilities/policy/id/name pools incl. NaN/-0/object ids, non-iterable
  throws, deepStrictEqual).
- No recorded diff: no public sync exports to record (private fn).
- Consumer test: `tests/unit/github-model-catalog.test.js` — **31/31**.
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
