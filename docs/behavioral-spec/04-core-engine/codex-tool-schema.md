# Codex tool-schema pattern stripping (`open-sse/utils/codexToolSchema.js`)

Status: **RUST_PASS** — `rust/codex-tool-schema` crate, N-API.

## Contract

- `hasUnicodePropertyEscape(pattern)` → bool. Only string primitives are
  tested; the JS regex `/(^|[^\])(\\)*\[pP]\{/` detects an unescaped
  `\p{`/`\P{` (odd backslash count). Ported with the `regex` crate.
- `stripCodexUnsupportedPatterns(schema, stats = {removed:0})` → schema with
  every `pattern` string containing a property escape removed, recursively.
  `properties` keys are treated as property *names*, never schema keywords.
  Copy-on-write: JS returned the same reference when unchanged; the bridge
  returns an equal-by-value copy (callers assign unconditionally — verified
  in `open-sse/executors/codex.js:93,117`).
- `stats.removed` cannot cross the bridge: a second export
  `stripCodexUnsupportedPatternsCount` returns `{schema, removed}` and the
  JS wrapper performs `stats.removed = Number(stats.removed) + removed`,
  preserving `++` numeric semantics (`"2"`→3, `undefined`→NaN) and the
  strict-mode TypeErrors (`null` read error; `number`/`string`/`boolean`
  "Cannot create property 'removed' on …").

## Verification

- Recorded diff: **116/116** vs pre-integration corpus.
- Manual parity: 29 schema/regex cases + 11 stats edge cases (null, primitives,
  NaN/Infinity/-0, marker objects) — all match, including throw messages.
- `cargo fmt`/`clippy -D warnings`/`cargo test` clean (3/3).
- Codex consumer tests (`codex-auto-review-routing`,
  `codex-current-provider-base-url`) 7/7 pass.
