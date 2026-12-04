# executors-devin_cli — open-sse/executors/devin-cli.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/devin-cli.js` (`rpc`, `toMcpToolName`, `fromMcpToolName`, `extractClientToolResults`, `buildPromptText`, `extractResultText`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 271 cases, diff 271/271, gate pass | RUST_PASS |

Notes: the executor file exports only `DevinCliExecutor` (class → js_only),
so the crate bridges a staged copy `oracle.mjs` of the six pure
module-scope helpers (verbatim, same names/semantics — same pattern as
`rust/antigravity-to-openai-request/oracle.mjs`).

Ported LOC ≈ 120 JS → ~370 Rust (helpers live in `src/js.rs`).
js_only ≈ 725 LOC: `DevinCliExecutor` class (spawn/stdio/NDJSON/SSE
orchestration, devin-cli.js:305-823), `resolveDevinBin` (env/fs probe,
:30), `ensureClientToolsScript` + `CLIENT_TOOLS_MCP_SCRIPT` (fs write,
:83-112), `buildClientToolsMcp` (fs write + `process.execPath`, :126),
`resolveWorkspaceCwd` (`fs.existsSync`/`statSync`, :197). Coverage of the
file's *portable* surface: ~100% of non-IO helpers; overall file coverage
~15% by LOC — the ACP subprocess orchestration stays JS permanently.
`enable`-safe: the JS file is untouched; crate is additive.
