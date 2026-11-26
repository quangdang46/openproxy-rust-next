# `open-sse/executors/gemini-web/capabilities.js` — gemini-web request-contract guards

Source: `js/9router/open-sse/executors/gemini-web/capabilities.js` (94 lines,
3 function exports + 1 const export).
Port: `rust/gemini-web-capabilities` (`gemini-web-capabilities-rs` N-API crate).
Adapter: `capabilities.js` delegates all three functions;
`GEMINI_WEB_UNSUPPORTED_CONTROL_CODE` (`"unsupported_control_for_provider"`)
stays a JS literal.

Consumer: `open-sse/executors/gemini-web.js` (rejects requests the
Playwright-driven web UI cannot honor before launching the browser).

Context: gemini-web types ONE flat prompt into the gemini.google.com
`.ql-editor` — no JSON request body on the wire — so `reasoning_effort`
(thinking budget) and forced `tool_choice` are structurally unsatisfiable.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `isForcingToolChoice(toolChoice)` | `normalizeString` (string→`trim().toLowerCase()` or null) in `{"required","any"}` → true; else non-null non-array object → member `type` normalized in `{"function","tool","any"}` → true; else false. `auto`/`none`/unrecognized → false. | **Ported** |
| `requestsThinkingBudget(reasoningEffort)` | normalized effort not in `{"none","minimal"}` → true; null/unrecognized-type → false. | **Ported** |
| `checkGeminiWebUnsupportedControls(body)` | non-object body → null; else first violation: `reasoning_effort` (effort check) then `tool_choice` (forcing check) → `{param,message}` with the exact literal messages, else null. | **Ported** |

## Bridge conventions

- `normalizeString` replicated: JS `trim()` whitespace set (TAB..CR, SPACE,
  NBSP, 1680, 2000-200A, 2028/9, 202F, 205F, 3000, FEFF) on UTF-16 units,
  then `String::to_lowercase`.
- `member_get` honors `$utf16obj` keys; arrays are `typeof "object"` so
  `checkGeminiWebUnsupportedControls([])` proceeds (members → undefined →
  null result).
- Violation objects emit keys in literal order `param`, `message`.

## Bugs caught by parity/fuzz

- Boxed `new String('required')` serializes as a plain string over the JSON
  wire — `typeof` diverges (`"object"` vs `"string"`). Not representable in
  recorded args; excluded from the curated corpus and documented.

## Verification

- `rust-anything diff`: **468/468** recorded cases (0 throws).
- `parity-manual.mjs`: **297/297** — tool_choice/effort/body pools incl.
  whitespace/unicode/case variants and nested object shapes.
- `fuzz-parity.mjs`: **90,000/90,000** seeded random values.
- `gemini-web.js` (sole consumer) imports cleanly; no dedicated unit suite
  exists for this browser-driven executor.
- Crate: fmt/clippy/test clean.

## Known divergences

- Boxed primitives (`new String`, `new Number`, `new Boolean`) collapse to
  primitives over the JSON wire — unreachable from recorded args.
- Unicode case mappings beyond ASCII follow Rust `to_lowercase` (≈ JS
  `toLowerCase`; full case-folding edge cases like `İ` may differ in
  length, never in Set membership outcome for the ASCII vocabulary used).
