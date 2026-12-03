# chatgpt-web-first-party — open-sse/executors/chatgpt-web/firstParty.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/firstParty.js` (5 of 9 exports ported) | behavioral-spec (chatgpt-web area) | local | no (pending enable) | diff 212/212, gate pass | RUST_PASS |

Ported: `parseChatGptWebFirstPartyModuleContract` (4 semantic-marker regexes
+ `exportedName` scan; `\w` expanded to ASCII `[A-Za-z0-9_$]`),
`collectChatGptWebFirstPartyAssetCandidates` (`[...a,...b]` iterable spread
incl. string code-point iteration + SameValueZero dedupe + `new URL`
origin/path filter), `extractChatGptWebFirstPartyAssetReferences`
`["']\./([A-Za-z0-9_-]+\.js)["']` scan + `new URL("./x", parent)` resolution),
`describeBridgeLoadFailure`, `directModel`.

js_only (unchanged): `collectBridgeFailureSignals`, `ensureFirstPartyBridge`,
`abortChatGptWebFirstPartyTurn`, `executeChatGptWebFirstPartyTurn` —
page.evaluate/fetch/WeakMap/browser IO cannot cross the JSON wire.

Notes:
- Re-recorded: committed recording was stale (CRLF fingerprint) — 419 cases
  incl. js_only `executeChatGptWebFirstPartyTurn` were dropped on re-record;
  bound exports now have 212 cases. `cases.jsonl.bak` kept in crate dir.
- `regex = "1"` dep added; WHATWG-lite `new URL` approximation inside port.rs
  (absolute http(s) URLs, authority, default ports, `./x` dot-segments).
  Divergences documented in port.rs header: IDN/punycode, userinfo in
  toString, opaque non-special hosts.
- Gate all pass (fmt, clippy, test, unsafe, lockfile, ported, size 0.9x,
  error cases, panics, build, api, behavior).
