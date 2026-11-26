# `open-sse/executors/gemini-web/modeSelection.js` — Gemini Web UI mode selection

Source: `js/9router/open-sse/executors/gemini-web/modeSelection.js` (140 lines,
7 exports + 2 const tables).
Port: `rust/gemini-web-mode-selection` (`gemini-web-mode-selection-rs` N-API
crate). Adapter: `modeSelection.js` delegates the two pure exports; the
Playwright-bound selectors stay JS.

Consumer: `open-sse/executors/gemini-web.js` (`selectGeminiModel`,
`selectGeminiExtendedThinking`, `describeModeSelectionFailure` on the
`unsupported_control_for_provider` 400 path). No dedicated unit suite — the
executor is browser-driven; module-load verified.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `resolveGeminiModelMode(modelId)` | `GEMINI_WEB_MODEL_MODES[modelId] ?? null` — a plain bracket lookup on an object literal, so it walks `Object.prototype`: `"toString"`, `"constructor"`, `"__proto__"`, `"hasOwnProperty"`, etc. resolve to real prototype members (functions / `Object.prototype`), NOT `null`. Non-string keys go through ToPropertyKey (number→string, object→hint-string ToPrimitive, `TypeError: Cannot convert object to primitive value` when no callable `toString`/`valueOf`). | **Ported** |
| `describeModeSelectionFailure(controlLabel, reason)` | `(reason && REASON_DETAIL[reason]) \|\| "the switch could not be verified"` — same prototype-chain lookup on `REASON_DETAIL`; proto members stringify as `function name() { [native code] }` / `[object Object]`. Returns the fixed client-facing message with `${controlLabel}` (full ToString) and `${detail}` interpolated. | **Ported** |
| `selectGeminiUiMode(page, descriptor, timeoutMs)` | `page.waitForSelector` + click + indicator read-back; `{confirmed, reason, descriptor}`. | js_only (Playwright) |
| `selectGeminiModel(page, modelId, timeoutMs)` | resolve → selectGeminiUiMode; `unknown_model` when no descriptor. | js_only |
| `selectGeminiExtendedThinking(page, timeoutMs)` | selectGeminiUiMode with the thinking descriptor. | js_only |
| `GEMINI_WEB_MODEL_MODES` / `GEMINI_WEB_EXTENDED_THINKING_MODE` | Selector/regex descriptor tables — JS data (the port embeds its own copy for `resolveGeminiModelMode`). | JS const |

## Bridge conventions

- Descriptor `expectedIndicatorPattern` (JS `RegExp`) crosses as a
  `$regexp` marker revived to a real `RegExp` by `index.cjs` — `selectGeminiUiMode`
  calls `.test()` on it. `JSON.stringify(RegExp)` is `{}`, matching recorded
  original output.
- Prototype members cross as `{"$aliasproto": name}` (existing marker:
  `Object.prototype[name]`, `"__proto__"` → `Object.prototype` itself).
- `describeModeSelectionFailure` result is assembled as UTF-16 units →
  `utf16_string` marker, so lone-surrogate labels survive exactly.
- `to_primitive_string` replicates OrdinaryToPrimitive(hint string): own
  `toString`/`valueOf` data members (incl. the `$undefined` marker, which the
  codec preserves) are non-callable and skipped; with no own `toString`,
  inherited `Object.prototype.toString` yields `"[object Object]"`; otherwise
  inherited `valueOf` returns the object → `TypeError: Cannot convert object
  to primitive value`.

## Bugs caught by parity/fuzz/diff

- `$date` in the `controlLabel` position: `Date.prototype.toString` is
  tz-bound (`"Thu Jan 01 1970 08:00:00 GMT+0800 (Indochina Time)"`). Port
  emits `"Invalid Date"` exactly and approximates valid dates with the ISO
  payload — **documented divergence**, unreachable in production
  (`controlLabel` is always a model-id string). `$date` args remain valid in
  every other position (lookup keys never match either way).
- Lone-surrogate label: `from_utf16_lossy` destroyed `\uD800`; fixed by
  carrying UTF-16 units end-to-end (fuzz-found via nested arrays).
- `{toString: undefined}` own-member shadowing → TypeError (parity-found).

## Verification

- `rust-anything diff`: **1089/1089** recorded cases (throws included).
- `parity-manual.mjs`: **1256/1256**.
- `fuzz-parity.mjs`: **80,000/80,000** seeded random values (Dates stripped
  from the label slot only — see divergence above).
- `gemini-web.js` consumer module loads cleanly; no dedicated suite exists.
- Crate: fmt/clippy/test clean.

## Known divergences

- Valid `$date` → `Date.prototype.toString` approximated as ISO (tz-bound;
  see above). `"Invalid"` dates are exact.
- Callable `toString`/`valueOf` members cannot cross the JSON wire (functions
  are dropped by the codec) — a JS `{toString: () => "x"}` arg arrives as
  `{}`. Same limitation class as prior units.
