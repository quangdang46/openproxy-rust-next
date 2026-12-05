# executors-kiro — open-sse/executors/kiro.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/kiro.js` (`concatChunks`, `appendRepairInstruction`, `normalizeStopReason`, `stopDisposition`, `mergeStopReason`, `isEllipsisOnly`, `isShortFutureAction`, `encodeSSEError`, `orderKiroBaseUrls`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 689 cases, diff 689/689, gate pass | RUST_PASS |

Notes: the executor file exports only `KiroExecutor` (class → js_only),
so the crate bridges a staged copy `oracle.mjs` of the nine pure
module-scope helpers (verbatim, same names/semantics — same pattern as
`rust/executors-devin_cli/oracle.mjs`). `orderKiroBaseUrls` is a *derived*
export replicating the pure half of `KiroExecutor.getOrderedBaseUrls`
(kiro.js:293-326): the `regionalize` closure + q-first ordering, with
`baseUrls`/`region` passed in instead of `this.getBaseUrls()`/
`credentials.providerSpecificData.region`.

Ported LOC ≈ 160 JS → ~320 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`, UTF-16 indexing in `src/utf16.rs`). Notable ports:
`concatChunks` models `new Uint8Array(totalBytes)` +
`TypedArray.prototype.set` incl. `$bytes`/`$buffer`/`$map`/`$set`/`$utf16`
wire markers, ToNumber/ToIndex/ToUint8 coercions and the
`"offset is out of bounds"` / `"chunks is not iterable"` errors;
`isShortFutureAction` ports all ten future-action/result-evidence regexes
(JS `iu`/`u` flags → `(?i)` + `(?-u:\b)` ASCII word boundaries, JS `.`
exclusions, UTF-16 `text.length <= 800`); `orderKiroBaseUrls` reproduces
the exact V8 TypeError strings for non-array `baseUrls`/non-string `region`.

js_only ≈ 1060 LOC: `KiroExecutor` class (EventStream decode, fetch,
retry/repair orchestration, kiro.js:224-1219), `envPositiveInt`
(process.env), `makeAbortError` (Error object), `readWithTimeout` /
`readResponsePrefix` (reader/stream IO), `inspectSSEChunk` (mutation-only
accumulator — unverifiable via return-value diff). Coverage of the file's
*portable* surface: ~100% of non-IO helpers; overall file coverage ~13% by
LOC — the EventStream/fetch orchestration stays JS permanently.
`enable`-safe: the JS file is untouched; crate is additive.
