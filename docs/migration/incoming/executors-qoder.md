# executors-qoder — open-sse/executors/qoder.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/qoder.js` (`normalizeMessages`, `normalizeContent`, `extractText`, `lastUserText`, `stableHash`, `stableChatRecordId`, `truncate`, `isBillingBlock`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 567 cases, diff 567/567, gate pass | RUST_PASS |

Notes: the executor file exports only `QoderExecutor` + `__test__` (class →
js_only), so the crate bridges a staged copy `oracle.mjs` of the eight
pure module-scope helpers (verbatim, same names/semantics — same pattern
as `rust/executors-kiro/oracle.mjs`). The oracle inlines the pure deps it
needs: `OPENAI_BLOCK`/`CLAUDE_BLOCK` consts from
`translator/schema/blocks.js` and `encodeDataUri` from
`translator/concerns/image.js`; hashing uses `node:crypto` sha256.

Ported LOC ≈ 150 JS → ~715 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`, UTF-16 indexing in `src/utf16.rs`). Notable ports:
`normalizeMessages`/`normalizeContent`/`extractText` reproduce the full
content-shape walk (string, OpenAI parts, Claude blocks, tool_result
flattening, image-block preservation) incl. the `"parts[0].text"`
TypeError paths; `stableHash` reproduces V8's `sha256.update()`
TypeError (`"The \"data\" argument must be of type string or an instance
of Buffer, TypedArray, or DataView. Received an instance of Object"`) for
non-iterable/object `parts` values and returns the first 16 hex chars of
`prefix\0`-joined fields; `truncate` models JS `.slice(0, n)` incl. NaN
`n`; `isBillingBlock` ports the nested `inner.billing`/`type` checks.

js_only ≈ 900 LOC: `buildQoderRequestBody` (network: model-config fetch,
attachment rewrite, uuidv4/Date.now), `peekFirstQoderFrame` /
`wrapQoderSSE` (stream IO), `sleep` (timers), `QoderExecutor` class.
Coverage of the file's *portable* surface: ~100% of non-IO helpers;
overall file coverage ~14% by LOC — the request-build/stream paths stay
JS permanently. `enable`-safe: the JS file is untouched; crate is
additive.
