# chatgpt-web-attachments — open-sse/executors/chatgpt-web/attachments.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/attachments.js` (`isChatGptWebAttachmentContentPart`, `extractChatGptWebAttachmentSources`) | behavioral-spec (chatgpt-web area) | local | no (pending enable) | diff 24/24, gate pass | RUST_PASS |

Notes: Windows rebuild done; committed macOS recording was stale (JS changed since record) so `rust-anything record` was re-run — now 24 cases/2 exports. Fixes: clippy collapsible-if → let-chain, cargo fmt. Gate all checks pass (fmt, clippy, test, unsafe, lockfile, ported, size, error cases, panics, build, api, behavior).
