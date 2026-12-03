# executors-deepseek_web — open-sse/executors/deepseek-web.js (partial exports)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/deepseek-web.js` (`extractUserToken`, `messagesToPrompt`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 202/202, gate pass | RUST_PASS |

Notes: re-recorded (stale hash from mass-bridge); 202 cases, 122 threw.
Only the two pure exports are ported — the executor's IO parts stay JS.
Fixed clippy collapsible_if ×7 via `cargo clippy --fix` + fmt. Small,
`enable`-safe for these exports.
