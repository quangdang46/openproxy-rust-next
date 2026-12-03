# executors-commandcode — open-sse/executors/commandcode.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/commandcode.js` (`parseCommandCodeError`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 29/29, gate pending | PARTIAL |

Notes: Only pure export `parseCommandCodeError` is ported (~627-line
port.rs covering NDJSON/error-envelope parsing with JS coercion helpers).
`CommandCodeExecutor` and `inspectAndWrapCommandCodeResponse` stay JS
(`js_only`: ReadableStream body + Response wrap). Cases live in
`curated-inputs.jsonl`/`record-hooks.mjs`/`record-register.mjs` (custom
recording path — commandcode error shapes are not reachable by the default
generator). `gate` hangs in the coverage/behavior phase on this machine
(rust-anything.exe spins for >1h; killed and re-run once, still running at
fragment time) — diff is green; treat gate as unverified, not failed.
