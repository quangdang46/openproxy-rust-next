# open-sse-executors-chatgpt-web — open-sse/executors/chatgpt-web/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/` (10 files, 38 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment. 8 of 10 files have crates; the 2
uncovered files are browser/network IO.

| File | Crate | Status |
|---|---|---|
| `adapter.js` | `rust/chatgpt-web-adapter` | ported |
| `attachments.js` | `rust/chatgpt-web-attachments` | ported |
| `browserSession.js` | `rust/chatgpt-web-browser-session` | ported |
| `deltaV1.js` | `rust/chatgpt-web-delta` | ported |
| `firstParty.js` | `rust/chatgpt-web-first-party` | ported |
| `imageGenHttp.js` | `rust/chatgpt-web-imagegen-http` | ported |
| `imageSniff.js` | `rust/image-sniff` | ported |
| `sentinel.js` | `rust/chatgpt-web-sentinel` | ported |
| `chatHttp.js` | — | js_only |
| `imageGen.js` | — | js_only |

- `chatHttp.js`: sole export `runChatGptWebHttpTurn` (line 163) — async
  HTTP turn runner (fetch/SSE/AbortSignal). IO-bound.
- `imageGen.js`: sole export `generateChatGptWebImage(page, …)` (line
  388) — drives a browser `page` object (Playwright-style). IO-bound.

Parent file `open-sse/executors/chatgpt-web.js` (the executor class) is
in the `open-sse/executors/` unit → `open-sse-executors.md`.
