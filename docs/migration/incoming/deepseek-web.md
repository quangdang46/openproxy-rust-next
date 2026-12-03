# deepseek-web — open-sse/executors/deepseek-web/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/deepseek-web/` (0 exports ported in this crate — all 6 js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases (nothing portable); delegation variant diffed 226/226 before js_only decision | RUST_PASS |

Notes: stream-format.js is a pure re-export of the `deepseek-stream-format` native crate — already RUST_PASS (module-status: diff 1387/1387); the JS wrapper adds zero logic, so enable keeps calling the same .node. A delegation port via `deepseek-stream-format-rs` path dep was built and verified (226/226 diff) but gate `runtime` rejects path deps with build.rs — reverted to js_only. pow.js `requestDeepSeekPowChallenge` does fetch() to chat.deepseek.com — network, stays JS. Crate is a decision scaffold only; safe for `enable` (no-op).
