# `open-sse/services/systemoneRouter.js` — System One router utilities

Source: `js/9router/open-sse/services/systemoneRouter.js` (259 lines, 9 exports).
Port: `rust/systemone-router` (`systemonerouter-rs` N-API crate).
Adapter: `systemoneRouter.js` delegates the 4 pure sync exports via `callRust`;
the 5 sticky-session store fns and the 6 tuning consts stay JS-side.

Consumers: `open-sse/services/combo.js` (smart strategy), `src/sse/handlers/chat.js`.

## Exports

| Export | Behavior |
|---|---|
| `extractPromptState(body, maxChars=2000)` | Latest user-ish message text, trimmed + UTF-16 `slice(0,maxChars)`; falls back to last message of any role, then string `body.prompt`/`body.input`. Returns `""` for falsy/non-object body. **Ported.** |
| `buildChoiceCriteria(models)` | `{trimmedModelId: null}` map; dedups by UTF-16 units, skips `__proto__` (prototype mutation unobservable over JSON). Non-array → `{}`. **Ported.** |
| `parseSystemOneRouteAnswer(json)` | `{choice, confidence, probabilities}` or `null`. **Ported.** |
| `orderModelsByChoice(models, choiceResult)` | Choice first, remaining models sorted by `probabilities` desc (`pB - pA`, NaN→0, V8 TimSort via `js::sort`). Non-array or ≤1 → `models \|\| []`. **Ported.** |
| `getStickyComboModel` / `setStickyComboModel` / `clearStickyComboSession` / `pruneStickyComboSessions` / `resetStickyComboStore` | **js_only** — read/write the JS-side `comboSessionModelStore` Map with `Date.now()` TTL (2h, 5000-session cap). Stateful; stays JS. |

## `extractPromptState` semantics (V8-faithful)

- `body.messages` array preferred, else `body.input` array — `find_map` order
  (messages first); a non-array `messages` falls through to `input`.
- User-ish predicate scanned **from the end**: `role === "user"` OR
  `type === "message"` OR (`!role` falsy AND truthy `content`). First match
  with non-empty trimmed `extractTextFromContent` wins.
- `extractTextFromContent`: string passthrough; array joins
  `string`/`{type:"text",text}` parts with `" "` filtering falsy; else `""`.
- `content ?? text` coalesce on the message.
- Fallback: last message of any role (`content ?? text` again), then
  `typeof body.prompt === "string" && trim` then `input` — returns
  `prompt.trim().slice(0,maxChars)` (trim BEFORE slice; units, not chars).
- `maxChars` goes through `ToIntegerOrInfinity`-ish `to_integer` — BigInt
  throws (`Cannot convert a BigInt value to a number`-class error preserved
  via `TypeError:` prefix), `NaN`/negative/`Infinity` follow JS `slice`
  rules (negative → `len+n`, `NaN`/`0` → `""`, `Infinity` → whole).

## `buildChoiceCriteria` semantics

- Non-array `models` → `{}`.
- Each element: `typeof m === "string"`, `m.trim()` non-empty → key.
  Trim is JS `trim` on UTF-16 units (WhiteSpace + LineTerminator set).
- Dedup by unit equality, first-insertion order; output object keys use
  **JS own-key order** (canonical integer indices ascending first, then
  insertion) via `js_ordered_unit_keys`.
- Lone-surrogate keys cannot cross serde_json: when every key round-trips
  `String::from_utf16` the result is a plain object; otherwise the port
  emits `{"$utf16obj": [[units, null], …]}` and `index.cjs` revives real JS
  keys with `Object.fromEntries`. Lone-surrogate keys as *inputs* cannot be
  recorded (serde_json rejects `\ud800` escapes) — documented limitation,
  same class as all crates.

## `parseSystemOneRouteAnswer` semantics

- `!json || typeof json !== "object"` → `null` (JS-falsy or non-object).
- `json.answers?.route` must be truthy object else `null`.
- `route.choice`: `typeof === "string" ? .trim() : ""`; empty → `null`.
- `confidence`: `typeof === "number" && Number.isFinite` else `null`.
- `probabilities`: truthy non-array object → `Object.entries` filtered to
  finite `Number(v)` values; `__proto__` keys skipped; output key order is
  JS own-key order. TypedArray/Buffer markers enumerate as index keys;
  Map/Set/Date markers have no own enumerable props → `{}`.
- Result shape `{choice, confidence, probabilities}` — `confidence`/
  `probabilities` are `null` (not `undefined`) when absent.

## `orderModelsByChoice` semantics

- `!Array.isArray(models) || models.length <= 1` → `models || []` (returns
  the SAME array for arrays; non-array truthy returned as-is).
- `!choiceResult?.choice` (falsy) or `!models.includes(choice)` (SameValueZero)
  → `[...models]` shallow copy.
- Otherwise `[choice, ...others]` where `others = models.filter(m => m !== choice)`
  (strict !==) optionally TimSorted by `Number(probabilities[m] ?? 0)` desc —
  `probabilities` may be any object incl. arrays (typeof "object" passes);
  `member_get` resolves string keys, `$bytes`/`$buffer`/`$aliasproto`
  prototypes, and non-finite/NaN diffs compare as 0 (V8 TimSort).

## Wire/codec notes

- `index.cjs` adds a `$utf16obj` marker (besides the standard set) for
  lone-surrogate object keys; `buildChoiceCriteria` emits it only when
  needed.
- Errors propagate as `Err("TypeError: <v8 message>")`; the JS adapter's
  `callRust` strips the prefix and rethrows a real `TypeError`. V8 message
  forms preserved: `for..of` non-iterables, BigInt→number coercion, strict
  primitive property assignment.

## Verification

- Recorded diff: **479/479** cases (`cases.jsonl` filtered to the 4 ported
  exports; sticky-store exports excluded — js_only).
- Manual parity: **262/262** curated + **15000/15000** fuzz
  (`parity-manual.mjs`, `fuzz-parity.mjs` — `index.cjs` vs preserved
  `.systemoneRouter.orig.js`), including lone-surrogate values, `$utf16obj`
  keys, NaN/±0 probabilities, TypedArray/Map/Set probability lookups.
- Adapter parity: **262/262** recorded inputs through the live
  `systemoneRouter.js` adapter vs original (errors compared by name+text).
- Consumer tests: `tests/unit/combo-smart-router.test.js` **19/19**.
- `cargo fmt` / `clippy --all-targets` / `cargo test` clean.
