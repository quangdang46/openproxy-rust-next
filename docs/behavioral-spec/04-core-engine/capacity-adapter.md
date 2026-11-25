# `open-sse/services/capacityAdapter.js` — capacity fallback pools

Source: `js/9router/open-sse/services/capacityAdapter.js` (174 lines, 7 exports).
Port: `rust/capacity-adapter` (`capacityadapter-rs` N-API crate).
Adapter: `capacityAdapter.js` delegates the 5 pure sync exports via `callRust`;
`augmentModelsWithCapacityAdapter`, `withCapacityAdapterStripping` and the
private `modelSatisfies` stay JS-side (they call `getCapabilitiesForModel`
per model — the 888-line capabilities module).

Consumers: `open-sse/services/combo.js`, `src/sse/handlers/chat.js`,
`src/app/(dashboard)/dashboard/combos/page.js`,
`src/lib/db/repos/settingsRepo.js` (settings shape).

## Exports

| Export | Behavior |
|---|---|
| `getCapacityAdapterConfig(cap, settings)` | `{enabled, roundRobin, models}` for one capability; enabled+empty models → `[DEFAULT_FALLBACK_MODEL]` (`oc/mimo-v2.6-flash-free`). **Ported.** |
| `getCapacityAdapterModels(settings)` | Flattened deduped model list across the 4 capability pools in `CAPABILITY_KEYS` order. **Ported.** |
| `getCapacityAdapterStrategy(cap, settings)` | `"round-robin"` when enabled+roundRobin else `"fallback"`. **Ported.** |
| `getActiveAdapterStrategy(requiredCapabilities, settings)` | First hard-capability (`vision`/`pdf`/`audioInput`/`videoInput`) whose pool is enabled → its strategy; else `"fallback"`. Throws `(requiredCapabilities || []) is not iterable` on non-iterables. **Ported.** |
| `stripHistoryForContext(body, contextWindow)` | Drops middle history to fit `contextWindow`; returns `body` itself or `{...body,[key]:[...]}` sharing element refs. **Ported as indices plan** (below). |
| `augmentModelsWithCapacityAdapter(models, requiredCapabilities, settings)` | **js_only** — prepends satisfying pool models; needs `getCapabilitiesForModel`. |
| `withCapacityAdapterStripping(handleSingleModel, adapterModels)` | **js_only** — callback wrapper; needs `getCapabilitiesForModel` for contextWindow. |

## `normalizeCapEntry` semantics

- Array form (legacy `[{model, enabled}]`): always `{enabled:true, roundRobin:false}`;
  each element maps `e?.model || e` (falsy `model` → the element itself) through
  `upgradeLegacyModel` (`oc/mimo-v2.5-free` → `oc/mimo-v2.6-flash-free`, strict `===`)
  then `.filter(Boolean)`.
- Object form: `enabled: entry.enabled !== false` (only literal `false` disables —
  `0`/`null`/missing all stay enabled), `roundRobin: !!entry.roundRobin`,
  `models` only when `Array.isArray`.
- Anything else (falsy, primitives, functions) → all-disabled entry.

## `capacityAdapter?.[cap]` lookup semantics

- `settings?.capacityAdapter` nullish → miss. `cap === "__proto__"` is special:
  EVERY non-nullish adapter value resolves `["__proto__"]` to a prototype object
  (`Object.prototype`, `Array.prototype`, `String.prototype`, …) which
  `normalizeCapEntry` treats as an enabled entry → default-model pool. An **own**
  `"__proto__"` data property (e.g. `Object.defineProperty`) shadows this.
- Plain objects → own prop only (inherited `Object.prototype` members are
  functions → normalize → disabled, same as a miss). Arrays → canonical index
  (`ToString(ToUint32(k)) === k && !== 2^32-1`; `"01"`/`"-0"`/`"1.5"` miss).
- Codec marker objects (`$map`/`$set`/`$date`/…) expose no such props → miss.

## `getCapacityAdapterModels` dedup

JS `Set` + `seen.has(m)` is SameValueZero **by identity**: primitives dedupe by
value (NaN/-0 equal), objects dedupe only when literally the same reference.
The JSON wire cannot express shared object identity, so the port never dedupes
object-typed models — identical to JS for all JSON-sourced settings (which is
every real caller). Documented wire limitation.

## `getActiveAdapterStrategy` semantics

- `[...(requiredCapabilities || [])]` — falsy → `[]`; strings iterate code
  points; `Set` → values; `Map`/typed arrays → entries/bytes; non-iterables
  throw `TypeError: (requiredCapabilities || []) is not iterable` (the exact
  V8 message is preserved through the `TypeError:` prefix convention).
- `.filter(c => HARD_CAPS.has(c))` — SameValueZero against the 4 strings;
  non-strings never match.
- For each hard cap in order: `getCapacityAdapterConfig` — enabled pools
  ALWAYS have ≥1 model (default injected), so the JS `models.length === 0`
  skip is unreachable; the port checks `enabled` only. Returns that cap's
  strategy; else `"fallback"`.

## `stripHistoryForContext` semantics

- Key pick order: `messages` → `input` → `contents`, first `Array.isArray`
  hit; none → return `body`. `body` nullish throws
  `Cannot read properties of null/undefined (reading 'messages')`.
- `isSystem`: role `=== "system"`/`"developer"` (strict, case-sensitive).
  `isAssistant`: `"assistant"`/`"model"`. `m?.role` optional-chain — never throws.
- `rest` = non-system messages; empty → `body`. Scan from end for last
  assistant; none → `body`. `tail` = messages AFTER it (the media turn),
  `older` = everything through it (inclusive).
- `budgetChars = (contextWindow || 200000) * 0.8 * 4`; truthy BigInt throws
  `Cannot mix BigInt and other types` before any content evaluation.
- `blockLength(content)`: string → UTF-16 length; array → per-element
  `typeof b?.text === "string" ? b.text.length : 50`; else 0.
- `contentOf(m) = m.content ?? m.parts` — throws
  `Cannot read properties of null/undefined (reading 'content')` on nullish
  elements (primitive elements yield `undefined` → length 0).
- `total` = system + first-`HEAD_KEEP`(6) of older + tail; pop head from the
  end while `total > budgetChars`. `head.length === older.length` → `body`
  (note: when `older.length > 6`, head is capped at 6 so this NEVER holds —
  the result always drops `older[6:]` even with zero budget pressure).
- Output `{...body, [key]: [...system, ...head, ...tail]}` — `body` key order
  preserved, `[key]` position kept, all elements are the SAME object refs.

### Indices-plan bridge

The port cannot return shared JS object references, so
`strip_history_for_context` returns `null` (unchanged → adapter returns the
original `body`, preserving `===`) or `{"key": k, "indices": [...]}` —
positions into `body[key]`. `index.cjs` rebuilds
`{...body, [key]: indices.map(i => arr[i])}` — real refs, identical
semantics, verified element-wise `===` in `parity-manual.mjs`.

## Verification

- `rust-anything record` + `diff`: **5666/5666** cases (215 throws).
- `parity-manual.mjs`: **7363/7363** (curated config/strategy/models/active +
  identity-aware strip checks).
- `fuzz-parity.mjs`: **20000/20000** randomized bodies/settings/context-windows.
- Consumer tests: `glm53-context-window` + `hermes-vision-detection` 18/18,
  `combo-smart-router` 19/19.
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.

## Wire limitations (shared by all crates)

- Shared object identity (JS `Set` dedup is by reference) — unreachable from
  JSON-sourced settings.
- Prototype-chain values (`Object.create(null)`, class instances, custom
  `toString`) — not JSON-serializable.
- Lone-surrogate object *keys* — serde_json rejects; lone-surrogate string
  *values* round-trip via `$utf16`.
