# `open-sse/services/model.js` — model string parsing & provider inference

Source: `js/9router/open-sse/services/model.js` (159 lines, 4 exports).
Port: `rust/model-utils` (`modelutils-rs` N-API crate).
Adapter: `model.js` delegates the 3 sync exports; `getModelInfoCore` stays
JS-side (async aliases getter) and calls the ported primitives.

## Exports

| Export | Behavior |
|---|---|
| `resolveProviderAlias(aliasOrId)` | `ALIAS_TO_PROVIDER_ID[String(aliasOrId)] \|\| aliasOrId` — the map is embedded as `alias-map.json` (254 entries, snapshot of the REGISTRY-derived map + `MEDIA_ONLY_ALIASES`). |
| `parseModel(modelStr)` | Falsy → `{provider:null,model:null,isAlias:false,providerAlias:null}`. Contains `"/"` → split at FIRST slash → `{provider: resolveProviderAlias(head), model: tail, isAlias:false, providerAlias: head}`. Else `{provider:null, model: modelStr, isAlias:true, providerAlias:null}`. |
| `resolveModelAliasFromMap(alias, aliases)` | `!aliases` → null; `resolved = aliases[alias]`; falsy → null; string containing `"/"` → `{provider: resolveProviderAlias(head), model: tail}`; object with truthy `.provider`/`.model` → `{provider: resolveProviderAlias(resolved.provider), model: resolved.model}`; else null. |
| `getModelInfoCore(modelStr, aliasesOrGetter)` | **js_only** — async (`await aliasesOrGetter()`); adapter reimplements the flow over the ported primitives. |
| `inferProviderFromModelName(modelName)` | Private in JS; ported for the adapter. `MODEL_PREFIX_PROVIDERS` first-match table → provider, fallback `"openai"`. |

## Fidelity details

- **`"/"` detection works on strings AND arrays**: `modelStr.includes("/")` uses
  substring semantics for strings (UTF-16 `indexOf`, `slice` in code units —
  astral chars/lone surrogates handled via `$utf16` markers) and
  `Array.prototype.includes`/`indexOf` element-`===`-`"/"` semantics for arrays
  (array `slice` too). Truthy non-string/non-array →
  `TypeError: modelStr.includes is not a function`.
- **`aliases[key]` member access**: plain objects by coerced key;
  strings/arrays by canonical index (`"0"`,`"42"` yes; `"01"`,`"1.5"`,`"-1"`,
  `" 1"` → undefined) plus `"length"`; `$map`/`$set` markers → undefined
  (Map/Set have no indexed props); `$utf16` markers get string semantics.
- **`Object.prototype` member keys**: `ALIAS_TO_PROVIDER_ID["__proto__"]` etc.
  return the inherited member in JS — the port emits a `{"$aliasproto": name}`
  sentinel that `index.cjs` revives to the real `Object.prototype` member, so
  `parseModel("__proto__/x").provider` is identical to the original.
- **`inferProviderFromModelName`**: `!modelName` → `"openai"`; truthy
  non-string → `TypeError: modelName.toLowerCase is not a function`;
  `toLowerCase()` then `^`-anchored prefix table (hand-rolled byte checks —
  `^gpt-[56]\.` needs the literal `.`; `^o[134]` is a 2-byte check).
- Adapter `callRust` restores the `TypeError` class from the port's
  `"TypeError: …"` reason prefix.

## Staleness contract

`alias-map.json` must be regenerated (`gen-alias-map.mjs`) when
`open-sse/providers/registry/` or `MEDIA_ONLY_ALIASES` changes — `diff` does
not detect registry drift.

## Verification

- `rust-anything record --count 0 --inputs inputs.jsonl`: **478 cases**
  (4 throws) → `rust-anything diff`: **478/478 match** (stale-fingerprint
  warning expected post-adapter).
- `parity-manual.mjs`: **1524/1524** vs original (incl. `__proto__` member
  keys, array `modelStr`, string/array `aliases`, all infer prefixes).
- `fuzz-parity.mjs`: **12000/12000** randomized inputs.
- `getModelInfoCore` smoke: alias object, async getter, builtin
  `grok-build`→`gcli` chain, prefix inference — all correct through adapter.
- Repo tests: codex-auto-review-routing, claude-bare-model-fallback,
  codex-registry-model-routing, bedrock-provider, grok-cli-executor,
  hf-model-routing, nous-provider{,-routes}, codex-image-models,
  commandcode-{kimi-k3-1-pro,new-models}, cursor-auto-model — **127/127 pass**.
- `cargo fmt`/`clippy`/`test` clean.
