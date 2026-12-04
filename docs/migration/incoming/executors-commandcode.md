# executors-commandcode — open-sse/executors/commandcode.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/commandcode.js` (`parseCommandCodeError`) | behavioral-spec/04-core-engine | local | yes | diff 29/29, gate hang (tooling bug — see Notes); consumer tests pass | PARTIAL |

Notes: Enabled in JS (delegation sweep): `parseCommandCodeError` now
delegates to `rust-runtime/executors-commandcode.js`; `CommandCodeExecutor`
and `inspectAndWrapCommandCodeResponse` stay JS. Only pure export `parseCommandCodeError` is ported (~627-line
port.rs covering NDJSON/error-envelope parsing with JS coercion helpers).
`CommandCodeExecutor` and `inspectAndWrapCommandCodeResponse` stay JS
(`js_only`: ReadableStream body + Response wrap). Cases live in
`curated-inputs.jsonl`/`record-hooks.mjs`/`record-register.mjs` (custom
recording path — commandcode error shapes are not reachable by the default
generator). `rust-anything gate` NEVER COMPLETES on this crate: it
infinite-loops inside `size_check` → `with_local_imports`
(reference/rust-anything/src/gate.rs:106-154). The resolver joins import
specifiers without normalizing `..`, so cycles through
`open-sse/translator/response/` (`./response/../formats.js`-style
specifiers) produce ever-growing `response\..\./response\..\./…`
path spellings — each a distinct `PathBuf`, so `seen.insert` always
succeeds and the walk never terminates. Verified by replicating the walk:
`..` depth grew past 1500 and counting; the gate process burns ~100% CPU
with no child processes for >50 min (killed twice). This unit's import
graph is the only one of the 11 assigned that reaches that cycle, which
is why the other crates' gates pass. Every gate check that runs BEFORE
size_check passes (fmt/clippy/cargo test/unsafe/ported verified
individually; build + `diff` 29/29 green standalone). Upstream fix:
canonicalize or `components()`-normalize resolved paths in
`with_local_imports` (pinned tool is rust-anything 2.1.0;
npm latest is 5.1.1 — re-run gate after any tool upgrade). Treat gate as
BLOCKED-by-tooling, not failed.
