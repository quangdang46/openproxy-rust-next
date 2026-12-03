# executors-gemini_web — open-sse/executors/gemini-web.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/gemini-web.js` (`buildGeminiPrompt`, `buildGeminiToolPrompt`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 24/24, gate pass | RUST_PASS |

Notes: Re-recorded (stale hash): 24 cases (12+12); the 224
`buildGeminiToolResponse` cases dropped on re-record — that export is
`js_only` (`Response` + `buildToolModeResponse` + SSE replay;
`GeminiWebExecutor` Playwright also js_only) and is no longer in
`exports`. `port.rs` keeps an `Err("js_only: …")` stub for it; its napi
binding in lib.rs/index.cjs is now unreferenced by cases — orchestrator
should drop it or keep the JS wrapper at `enable` time. Both prompt
builders ported with UTF-16-unit fidelity (`trim`, `lastIndexOf("user")`,
`tool_calls`/`tool_call_id` rendering, `Tool result [id]:` empty-id
falsy edge). Small, `enable`-safe for the two exports.
