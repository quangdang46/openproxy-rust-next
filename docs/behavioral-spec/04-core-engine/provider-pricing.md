# `open-sse/providers/pricing.js` — model pricing tables + cost math

Source: `js/9router/open-sse/providers/pricing.js` (506 lines: ~370 lines of
data tables + 6 functions).
Port: `rust/provider-pricing` (`provider-pricing-rs` N-API crate). Adapter:
`pricing.js` delegates all six functions; the five data tables
(`FREE_MODEL_NAMESPACES`, `ZERO_PRICING`, `MODEL_PRICING`, `PROVIDER_PRICING`,
`PATTERN_PRICING`) are served from the crate's `pricing-data.json` snapshot
(generated from the original module) via table getters.

Consumers: `src/app/api/pricing/route.js`, `src/lib/db/repos/pricingRepo.js`
(`PROVIDER_PRICING` const), `src/lib/db/repos/usageRepo.js`
(`calculateCostFromTokens`), `src/shared/components/PricingModal.js`
(`getDefaultPricing`), `open-sse/providers/capabilities.js` +
`thinkingLevels.js` (`matchPattern`).

## Exports (all ported)

| Export | Behavior |
|---|---|
| `isFreeModel(model)` | `!model` → false; else `String(model).toLowerCase()` startsWith any `FREE_MODEL_NAMESPACES` entry (`["cline-free/"]`). |
| `matchPattern(pattern, model)` | `pattern.split("*")` (strings only — non-strings throw `pattern.split is not a function` / null-deref TypeErrors), each part regex-escaped, joined by JS `.*` (excludes `\n\r\u2028\u2029`), anchored `^…$`, case-insensitive; `.test(model)` ToString-coerces the model. |
| `getPricingForModel(provider, model)` | `!model` → null. Step 1 `PROVIDER_PRICING[provider]?.[model]` truthy → return (full `Object.prototype` chain on both lookups). Step 2 `isFreeModel` → `ZERO_PRICING`. Step 3 `model.includes("/") ? model.split("/").pop() : model` (per-receiver `includes`/`split` availability — String/Array/Buffer/TypedArray semantics), then `MODEL_PRICING[baseModel]` then `MODEL_PRICING[model]`. Step 4 `PATTERN_PRICING` glob match on baseModel then model. Else null. |
| `getDefaultPricing()` | Returns `PROVIDER_PRICING` (deep clone over the wire — consumers only read/spread). |
| `formatCost(cost)` | `null`/`undefined`/`isNaN(cost)` → `"$0.00"`; else `` `$${cost.toFixed(2)}` `` — non-numbers that pass `isNaN` (strings, bools, arrays, objects, Buffer) throw `cost.toFixed is not a function`. |
| `calculateCostFromTokens(tokens, pricing)` | `!tokens \|\| !pricing` → 0. Token reads use `\|\|` chains ending in `0`; pricing fields are RAW member reads (`undefined` → NaN propagates). `nonCachedInput = Math.max(0, in - cached - creation)`; cost = nonCached·(input/1e6) + cached·(cached\|\|input /1e6) + out·(output/1e6) + reasoning·(reasoning\|\|output /1e6) + creation·(cache_creation\|\|input /1e6), each gated by `> 0` on the token side. |

## Port internals

- **Prototype-chain slot model** (`Slot` enum): table lookups resolve own
  props then `Object.prototype` members — functions serialize as
  `{"$function": name}` (matching the recorder's encoding) or
  `{"$aliasproto": name}` for `Object.prototype` members; `Object.prototype`
  itself → `{}`; `Function.prototype` → `{"$function": ""}`. Second-level
  `?.[model]` lookups model function receivers (`length`/`name`/
  `arguments`/`caller` TypeError/`prototype`/`__proto__`→`Function.prototype`)
  and `Function.prototype` members (`call`/`apply`/`bind`/`toString`/
  `constructor`→`Function`).
- `to_property_key`/`to_primitive_string` replicate OrdinaryToPrimitive
  (string hint): own non-callable `toString`/`valueOf` data members (incl.
  `$undefined`) are skipped; absent own `toString` → `"[object Object]"`;
  otherwise `TypeError: Cannot convert object to primitive value`.
- `js_to_number` covers `$num`/`$bigint`(TypeError)/`$date`(ISO→epoch ms)/
  `$buffer`(UTF-8)/`$bytes`(comma-join)/`$map`/`$set`/`$regexp` and arrays
  (join→parse); `js_string_to_number` implements the JS numeric grammar
  (JS whitespace trim set, hex/bin/oct, Infinity, else NaN).
- `js_to_fixed` implements `Number.prototype.toFixed` exactly: binary
  decomposition → u128 exact decimal, round half away from zero on magnitude,
  sign preserved on zero results (`-0.001` → `"-0.00"`), `|x|≥1e21` →
  `number_to_string`, non-finite passthrough.
- BigInt arithmetic: `-`/`*`/`/` throw `Cannot mix BigInt and other types…`;
  `Math.max`/`Number()` throw `Cannot convert a BigInt value to a number`;
  `> 0` relational compares mathematically (sign-aware).
- `PATTERN_RES` precompiles the 52 fixed `PATTERN_PRICING` globs once
  (LazyLock) — per-call `matchPattern` still compiles (pattern is an arg).

## Bugs caught by parity/fuzz/diff

- `fn["__proto__"]` yields `Function.prototype` (recorded `{"$function":""}`),
  not `Object.prototype` — fixed in `fn_lookup`.
- `calculateCostFromTokens` pricing fields are raw reads (`undefined` → NaN),
  NOT `|| 0` — fixed (tokens keep their `|| 0` chains).
- `$date` in numeric position = epoch ms (ISO parse), not NaN/string.
- `ToNumber(object)` resolves through ToString-equivalent members
  (Buffer→UTF-8, Uint8Array→`"1,2,3"`, Map→`"[object Map]"`).
- Negative BigInt `> 0` is false (sign-aware `bigint_is_positive`).

## Documented divergences

- `$date` → `Date.prototype.toString`/`String(date)` is tz-bound
  (`GMT+0800 (Indochina Time)` needs ICU); the port emits the ISO payload /
  `"Invalid Date"` exactly — same class as gemini-web-mode-selection.
  `$date` IS valid in numeric positions (`formatCost`, `calculateCostFromTokens`
  via epoch-ms). Excluded from `inputs.jsonl` String/lookup-key positions.
- Lone-surrogate strings cross as `$utf16` markers; `units_to_string` is
  lossy (U+FFFD) — matches prior units' documented limit.

## Verification

- `rust-anything record`: **7120 cases** (1876 throws) — `diff` **7120/7120**.
- Curated parity: **4021/4021**; fuzz: **200,000/200,000**.
- Consumer suites: `provider-pricing-claude-fable`,
  `provider-pricing-minimax-m3`, `cached-token-usage`,
  `cline-free-tier-models` — **33/33**.
- `cargo fmt`/`clippy`/`test` clean.
