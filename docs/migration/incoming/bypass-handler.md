# bypass-handler — open-sse/utils/bypassHandler.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/bypassHandler.js` (`handleBypassRequest` js_only — 0 exports ported) | n/a (returns `Response`/SSE pipeline) | local | no (pending enable) | record 0 cases (js_only skipped), diff n/a, gate fails "no recorded cases" — inherent | js_only |

Notes: Sole export `handleBypassRequest` (bypassHandler.js:11). Pattern-detection
prefix is pure, but every non-null return is a `Response` object (OpenAI JSON or
translated SSE via `translateResponse`/`initState`/`formatSSE` cross-unit deps +
`Date.now`) — cannot cross the JSON bridge; stays JS per ADR-0003. Crate scaffold
builds clean; `port.rs` returns `Err("js_only: …")` sentinel.
