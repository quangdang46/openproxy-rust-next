# `open-sse/services/commandcodeModels.js` — CommandCode catalog parsing

Source: `js/9router/open-sse/services/commandcodeModels.js` (~60 lines, 3 exports).
Port: `rust/commandcode-models` (`commandcodemodels-rs` N-API crate).
Adapter: `commandcodeModels.js` delegates `parseCommandCodeModels`; the
fetch half and `COMMANDCODE_MODELS_URL` const stay JS-side.

## Exports

| Export | Behavior |
|---|---|
| `parseCommandCodeModels(data)` | `Array.isArray(data?.data) ? data.data : []` → `.filter(model => model?.id && !model.hidden)` → `.map` to `{id, name, description, contextLength, maxOutputTokens, isVL, isReasoning}` (fixed key order; `contextLength`/`maxOutputTokens` keep own-prop `undefined` via `$undefined` markers). |
| `resolveCommandCodeModels` | **js_only** — async fetch with injectable `fetchImpl`; calls the ported parse. |
| `COMMANDCODE_MODELS_URL` | const — stays JS-side. |

## Field semantics

- `name` = `model.display?.label || model.name || model.id` — `||` chain,
  first **truthy** raw value (no coercion).
- `description` = `model.display?.description || null`.
- `contextLength` = `model.context_length` raw (any type, incl. undefined).
- `maxOutputTokens` = `model.maxOutputTokens ?? undefined` (nullish → undefined).
- `isVL` = `inputModalities.includes("image")` — `Array.isArray` gate,
  SameValueZero string compare (UTF-16 units; `"IMAGE"` does NOT match).
- `isReasoning` = `reasoningEfforts.length > 0` — non-array → `[]` → false.
- Filter: `model?.id` truthy AND `!model.hidden` — `hidden` must be JS-falsy
  (`0`/`""`/`false`/absent pass; any truthy incl. `"false"` drops).
- `model?.id`/`model.display?.X` optional chains never throw; primitive
  `display`/`model` box to `undefined` reads.

## Verification

- Recorded diff: **1223/1223** cases (`cases.jsonl` via `gen-inputs.mjs`).
- Manual parity: **4023/4023** (`parity-manual.mjs` — randomized
  id/display/name/hidden/context/modalities pools, deepStrictEqual incl.
  own-undefined-prop checks).
- Consumer tests: `commandcode-live-models` + `commandcode-new-models`
  **11/11**.
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
