# chatgpt-web-browser-session — open-sse/executors/chatgpt-web/browserSession.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/browserSession.js` (1 of 3 exports ported) | behavioral-spec (chatgpt-web area) | local | no (pending enable) | diff 12/12, gate pass | RUST_PASS |

Ported: `parseChatGptWebDirectConversation` — validates non-empty string SSE
body, runs `parseChatGptWebEncodedItem` + the `chatgpt-web-delta` decoder
state machine (`decoder_init`/`decoder_ingest`/`decoder_snapshot`, path dep
`chatgpt-web-delta-rs`), captures `conversation_id`/`turn_exchange_id` from
record `json` fields, rebuilds SSE text per event for `ingest` (delta_encoding
events reset decoder state), and reproduces `maybeTerminalResult` +
`terminalResult` including the `JSON.stringify` diagnostic summary and V8
property-access TypeErrors.

js_only (unchanged): `PlaywrightChatGptWebBrowserSession` (class: Playwright
page/session IO), `runChatGptWebBrowserTurn` (setTimeout/Promise.race timers +
Playwright IO).

Notes:
- Re-recorded: committed recording was stale (source fingerprint) — 12 cases,
  all throwing-path (`empty stream` / `incomplete` document variants).
  `cases.jsonl.bak` kept in crate dir.
- Port carries a small JS-semantics layer (typeof over `$` markers, UTF-16
  `join`, `JSON.stringify`, UTF-16 `trim`/`sort`) because terminalResult's
  error text embeds `JSON.stringify(...)` output.
- Gate all pass (fmt, clippy, test, unsafe, lockfile, ported, size 0.4x,
  error cases, panics, build, api, behavior).
