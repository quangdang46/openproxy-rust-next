# `open-sse/providers/capabilities.js` — model capability tables + resolution

Source: `js/9router/open-sse/providers/capabilities.js` (888 lines: ~640 lines
of data tables + 8 exports) and `open-sse/providers/visionPatterns.js` (42
lines, sole consumer was capabilities.js — folded into the same crate).
Port: `rust/provider-capabilities` (`provider-capabilities-rs` N-API crate).
Adapter: `capabilities.js` delegates the four functions and re-exports the
four data tables from the crate's `capabilities-data.json` snapshot
(generated from the original module, including the module-private
`SERVICE_KIND_CAPABILITIES` and `COMMANDCODE_TEXT_ONLY`).

Consumers: 62 files — `open-sse/services/combo.js`,
`translator/concerns/*`, `handlers/chatCore.js`, `src/app/api/v1/models`,
`src/lib/modelCatalog/sync.js` (installs the catalog source), dashboard hooks.

## Exports

| Export | Disposition |
|---|---|
| `DEFAULT_CAPABILITIES`, `MODEL_CAPABILITIES`, `PROVIDER_CAPABILITIES`, `PATTERN_CAPABILITIES` | const re-exports from Rust table getters |
| `capabilitiesFromServiceKind(kind)` | ported — `SERVICE_KIND_CAPABILITIES[kind] \|\| null` with full `Object.prototype` chain |
| `isGemini4Model(model)` | ported — `/(?:^\|\/)gemini-4(?:$\|[-.])/i.test(String(model \|\| ""))` |
| `getCapabilitiesForModel(provider, model)` | ported, two-phase (see below) |
| `looksLikeVisionModel` (visionPatterns.js) | ported into same crate; `visionPatterns.js` is a thin adapter |
| `aggregateComboCapabilities` | **js_only** — `resolveCaps` callback + recursion cannot cross N-API; stays JS, delegates leaves to ported `getCapabilitiesForModel` |
| `setCatalogSource` | **js_only** — owns the `globalThis.__9rCatalogSource` slot |

## `getCapabilitiesForModel` resolution chain

1. `!model` → `{...DEFAULT_CAPABILITIES}` (no refine).
2. `baseModel = model.includes("/") ? model.split("/").pop() : model`
   (per-receiver method semantics: String/Array/Buffer/TypedArray/plain
   object — identical helper to provider-pricing).
3. `provider === "commandcode" \|\| "cmc"` → `PROVIDER_CAPABILITIES.commandcode`
   exact hits, else literal `{...DEFAULT, reasoning:true,
   thinkingFormat:"commandcode", thinkingEffortSupported:true,
   vision:!isCommandCodeTextOnly(model), contextWindow:1000000,
   maxOutput:384000}` (no refine).
4. `PROVIDER_CAPABILITIES[provider]?.[model]` then `?.[baseModel]` →
   `{...DEFAULT, ...hit}` (no refine).
5. `MODEL_CAPABILITIES[baseModel]` then `[model]` → `refine(hit)`.
6. `PATTERN_CAPABILITIES` first glob match on baseModel then model →
   `refine(caps)`.
7. Floor → `refine(null)`.

All table lookups walk `Object.prototype` (`"toString"`, `"constructor"`,
`"__proto__"`, `"hasOwnProperty"`… resolve to real members — functions
serialize as `{"$function":…}`/`{"$aliasproto":…}`). Second-level
`providerCaps?.[model]` lookups model function receivers
(`length`/`name`/`prototype`/`call`/`apply`/`bind`/`constructor`, strict-mode
`arguments`/`caller` TypeError).

`refine(base, provider, model)` = `{...DEFAULT, ...base}` then, only when a
catalog source is installed: `getModalities(provider, model)` truthy →
`vision/pdf/audioInput/videoInput` keys flip to `true` **only** on `=== true`;
`getLimits` truthy → `contextWindow`/`maxOutput` overwrite when `> 0`
(relational compare, raw value assigned). Finally
`!result.vision && looksLikeVisionModel(model)` → `vision: true`.

## Two-phase N-API split (lazy catalog semantics)

`refine()` calls `source.getModalities`/`getLimits` ONLY on steps 5–7 — the
early returns never invoke them, and `getLimits` runs even when
`getModalities` returns null. Functions can't cross the wire, so:

- `__resolveCapabilities(provider, model)` (internal) returns
  `{"$caps": v}` for early/final results or
  `{"$refine": {base, provider, model}}` — `base` is the pre-spread plain
  object (functions/proto objects contribute no enumerable props).
- `index.cjs getCapabilitiesForModel` reads `globalThis.__9rCatalogSource`,
  calls `getModalities` then `getLimits` in order (a throw in the first
  skips the second, matching the original), then calls
  `__refineCapabilities(base, provider, model, modalities, limits)`.
- Stage payloads stay in raw wire form (JSON.parse without revive) so
  `$undefined`/`$utf16`/`$num` markers round-trip byte-exact.

`isCommandCodeTextOnly`: `String(model || "").toLowerCase()` exact-Set match,
then per-id base (`id.slice(id.lastIndexOf("/")+1)`) equality or
`key.endsWith("/" + base)` — bases precomputed in a LazyLock.

`looksLikeVisionModel`: `!modelId → false`; `String(modelId).toLowerCase()`
then two case-insensitive regexes — NOT_VISION denylist (image-gen/video/
embed/tts/stt/audio terms) checked first, then VISION_NAME (modality words,
`<digit>.<digit>v` suffix, `glm-<n>v`, known VL families). Only ever turns
vision ON.

## Bugs caught by parity/fuzz/diff

- `getCapabilitiesForModel` must NOT eagerly call catalog getters — the
  two-phase split preserves call timing (verified by catalog-scope tests).
- `providerCaps?.[model]` on a function-valued provider slot resolves
  `Function.prototype` members (`call`, `length`…) — fn_lookup models this.
- `modalities[key] === true` is strict — truthy non-`true` values don't flip.
- `limits.contextWindow > 0` assigns the RAW value (e.g. `"999999"` string
  passes `> 0` via ToNumber and is stored as a string).
- Key order: `{...DEFAULT, ...base}` keeps DEFAULT positions for overridden
  keys (serde `preserve_order`); the CommandCode literal's six keys all exist
  in DEFAULT so order is unchanged.

## Documented divergences

- `$date` → `Date.prototype.toString`/`String(date)` is tz-bound (same class
  as provider-pricing/mode-selection); `$date` is valid in numeric positions.
- Lone-surrogate strings cross as `$utf16` (lossy U+FFFD on decode) —
  matches prior units.
- `aggregateComboCapabilities` remains JS (documented js_only).

## Verification

- `rust-anything record`: **1429 cases** (129 throws) — `diff` **1429/1429**.
- Curated parity: **1423/1423** (incl. catalog-source refine paths);
  fuzz: sampled `getCapabilitiesForModel` (oracle costs ~300ms/call —
  226 RegExp compiles) + dense cheap-export fuzz.
- Consumer suites: capabilities×4, combo-capabilities, combo-caps-resolver,
  model-catalog-scope, gpt-6-context-window + 30 capability-consuming files —
  **363/363** (nvidia-params "no suite" is a pre-existing quirk).
- `cargo fmt`/`clippy`/`test` clean.
