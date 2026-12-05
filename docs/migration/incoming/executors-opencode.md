# executors-opencode — open-sse/executors/opencode.js
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/opencode.js` (all exports js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases, gate fail (behavior — no recorded cases, expected) | PARTIAL |

Notes: `exports: []`; every export is `js_only`:
`generateSessionId`/`stableSessionId` read `crypto.randomBytes` +
`Date.now` + module counters/Maps, `translateSessionId`/
`forgetOpencodeSession` hold `translatedOpencodeSessions`/
`stableOpencodeSessions` Maps + `setInterval` cleanup
(opencode.js:116-222 — unlike opencode-zen's deterministic digest
variant, this file's translator is stateful and time-based), and
`OpenCodeExecutor` does upstream fetch/stream IO. `port.rs` holds four
`Err` stubs; builds clean, fmt+clippy pass. `record` re-run writes 0
cases. `enable` must keep all JS originals.
