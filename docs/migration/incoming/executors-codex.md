# executors-codex — open-sse/executors/codex.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/codex.js` (`isCodexResponsesLiteModel`, `convertSystemToDeveloperRole`, `stripStoredItemReferences`, `normalizeCodexTools`, `findNestedMessage`, `extractSseErrorMessage`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 351 cases, diff 351/351, gate pass | RUST_PASS |

Notes: the executor file exports only `CodexExecutor` (class → js_only), so
the crate bridges a staged copy `oracle.mjs` of the module-scope helpers
(same pattern as `rust/executors-kiro/oracle.mjs`). The three mutating
helpers (`convertSystemToDeveloperRole`, `stripStoredItemReferences`,
`normalizeCodexTools`) return nothing in the original — the oracle wraps
them to deep-clone `body` via `JSON.parse(JSON.stringify(body))`, run the
verbatim helper on the clone, and return it, so the mutation is observable
through the bridge. `dbg` is stubbed to a no-op (dev-only console, no
effect on results). Deps imported, not inlined: `getProviderModels`,
`getThinkingLevels` path unused, `stripCodexUnsupportedPatterns`
(`utils/codexToolSchema.js` — already Rust-backed; the port calls
`codextoolschema-rs` directly via path dependency).

Ported LOC ≈ 150 JS → ~530 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`). Notable ports: `isCodexResponsesLiteModel` embeds the six
`cx` registry ids carrying `responsesLite: true` (generated from
`getProviderModels("cx")` — the catalog itself stays JS-side in
`provider-registry-data`); `normalizeCodexTools` reproduces the full
tool-flatten/filter pass incl. namespace sub-tools, hosted/passthrough
type sets, `tool_choice` pruning, UTF-16 `.slice(0,128)`/`.trim()`, and the
V8 `Cannot read properties of null/undefined (reading '…')` TypeErrors;
`findNestedMessage` ports the depth-6 recursion with JS `Object.values`
key order; `extractSseErrorMessage` ports the capacity-regex fast path,
the `data:` SSE line walk, `String(text || "")` coercion and the
`text?.match is not a function` TypeError.

js_only ≈ 410 LOC: `CodexExecutor` class (fetch/SSE/retry orchestration,
codex.js:210-562), `codexSseErrorResponse` (Response object),
`resolveCacheSessionId` (thin wrapper over the already-ported
`rust/session-manager`), `normalizeReasoningEffort` (depends on
`getThinkingLevels` caps resolution — already Rust-backed in
`rust/thinking-levels`; duplicating its tables here would violate the
no-duplicate-implementations rule), `RESPONSES_API_ALLOWLIST` /
`SERVER_ID_PATTERN`-adjacent request-body assembly inside `execute()`.
Coverage of the file's *portable* surface: ~100% of non-IO helpers;
overall file coverage ~27% by LOC. `enable`-safe: the JS file is
untouched; crate is additive.
