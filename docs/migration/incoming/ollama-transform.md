# ollama-transform — open-sse/utils/ollamaTransform.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/ollamaTransform.js` (`transformToOllama` js_only — 0 exports ported) | n/a (web `TransformStream`/`Response` pipeline) | local | no (pending enable) | record 0 cases (js_only skipped), diff n/a, gate fails "no recorded cases" — inherent | js_only |

Notes: Sole export `transformToOllama` (ollamaTransform.js:2) returns
`response.body.pipeThrough(new TransformStream(...))` wrapped in a `Response`
with `application/x-ndjson` — streams cannot cross the bridge; stays JS.
Internal per-line logic (data:-line parse, tool_call accumulation,
`[DONE]`/finish_reason flush) is only reachable inside the stream callbacks.
Crate scaffold builds clean; `port.rs` returns `Err("js_only: …")` sentinel.
