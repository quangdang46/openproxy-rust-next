# chatgpt-web-adapter — open-sse/executors/chatgpt-web/adapter.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/adapter.js` (5 of 9 exports ported) | behavioral-spec (chatgpt-web area) | local | no (pending enable) | diff 137/137, gate pass | RUST_PASS |

Ported: `normalizeChatGptWebStorageState` (cookie/origin validation,
`__Host-` domain/path/secure fixups on a structuredClone),
`chatGptWebStorageStateFromCookieHeader` (trim + `Cookie:` prefix strip,
bare-token path, `;\s*` split, session-token regex — the `cookies.splice`
fallback is provably dead code since `header.includes("=")` is guaranteed),
`prepareChatGptWebBrowserRequest` (buildPrompt → plain-turn vs
prepareToolMessages+flattenMessages, model selection, attachments),
`resolveChatGptWebPluginHints`, `readStorageState`.

js_only (unchanged): `resolveChatGptWebChromeExecutable` (process.env +
existsSync), `createDefaultSession` (browserPool Playwright IO),
`buildChatGptWebOpenAiResponse` (Response object + randomUUID/Date.now),
`executeChatGptWebCleanRoom` (orchestrates browser session + attachments +
tool-mode IO).

Cross-module deps (path): `webtools-rs` (`prepare_tool_messages`,
`default-features = false`) and `chatgpt-web-attachments`
(`extract_chat_gpt_web_attachment_sources`,
`is_chat_gpt_web_attachment_content_part`, `default-features = false`).

Notes:
- Re-recorded: committed recording was stale — 373 cases incl. js_only
  exports dropped; bound exports now have 137 cases. `cases.jsonl.bak` kept.
- **Infra fix**: `chatgpt-web-attachments` gained the same `napi` feature +
  `napi_api` module split `web-tools` already had. Without it, the dep's
  `#[napi]` exports (incl. `rustAnythingWireInit`) collided inside this
  cdylib — the dep's registration won, leaving this crate's `WIRE`
  thread-local empty ("wire buffers are not registered"). Attachments'
  own `.node` is unchanged (default feature keeps napi on); gate re-verified.
- `prepareToolMessages` entropy gap: JS passes `{nonce: getToolNonce(tools),
  now: Date.now()}` from the webTools.js wrapper; the nonce is
  WeakMap+Math.random keyed on tools[] identity and cannot cross the JSON
  wire, so the port passes `None`. No recorded case carries `tools`; a
  tool-bearing request would serialize an empty tool prompt until the
  integration layer threads entropy (same pattern as webTools.js).
- `new URL` approximated for the origin check; IDN/punycode diverges.
  `JSON.parse` via serde_json. UTF-16 unit ops throughout (trim, lowercase,
  split, regex-ASCII checks, `String()`/`JSON.stringify` helpers).
- Gate all pass (fmt, clippy, test, unsafe, lockfile, ported, size 0.3x,
  error cases, panics, build, api, behavior).
