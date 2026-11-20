# RTK output filters (`open-sse/rtk/filters/`)

Status: **RUST_PASS** — `rust/rtk-filters` crate, N-API via `index.cjs`.

Source of truth: `js/9router/open-sse/rtk/filters/*.js` (JS ports of
`rtk/src/cmds/**` Rust reference behavior) @ 9Router baseline.

## Contract

12 pure string-in/string-out compressors used by the RTK token-saver to
shrink `tool_result` payloads before upstream submission:

`buildOutput`, `dedupLog`, `find`, `gitDiff`, `gitLog`, `gitStatus`,
`grep`, `ls`, `readNumbered`, `searchList`, `smartTruncate`, `tree`.

All are deterministic, side-effect free, and operate on `\n`-separated
text. Caps come from `open-sse/rtk/constants.js` (mirrored in Rust).

Stays JS: `READ_NUMBERED_LINE_RE`, `SEARCH_LIST_HEADER_RE` (RegExp
objects can't cross the bridge), each function's `.filterName` property,
and all RTK orchestration (`rtk/index.js`, `autodetect.js`, etc.).

## JS semantics replicated

- `input.split("\n")` TypeErrors, including V8's
  `"... or its return value is not iterable"` suffix for `grep`/`ls`
  (they iterate the call result directly).
- UTF-16 code-unit `.length`/`.slice`/`.indexOf`/`.lastIndexOf`.
- `String()`/`ToNumber()` coercion for `gitLog` input and `maxLines`
  params; default params apply only for `undefined` (null → 0).
- `Number.isInteger && String(n) === token` canonical-int check in `ls`.
- Stable sort ordering for `byExt` count-desc ties (JS `Map` order).

## Verification

- Recorded diff: 414/414 cases.
- Manual parity: 34/34 realistic vectors (git diff/status/log, ls -la,
  grep/find/searchList outputs, build logs, non-string/null/undefined).
- `cargo fmt`, `clippy -D warnings`, `cargo test`: clean.
- Regression: `buildOutputFilter{,Adversarial}`, `rtk`, `rtkFindWindows`,
  `rtk.e2e`, `rtk.multi-provider.e2e`, `rtk-cursor-pretranslate`,
  `rtkKiro` — 104 pass, 13 env-skipped, 0 fail.
