# stream-handler — open-sse/utils/streamHandler.js
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/streamHandler.js` (all exports js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases, gate fail (behavior — no recorded cases, expected) | PARTIAL |

Notes: `exports: []`; `pipeWithDisconnect`, `createStreamController`,
`createDisconnectAwareStream` all wire `ReadableStream` controllers,
`pipeThrough`/`tee` and abort/disconnect callbacks — streams cannot cross
the JSON wire → `js_only`. `port.rs` holds `Err` stubs (lib.rs `mut`
clippy fix applied earlier). Builds clean, fmt+clippy pass; `record`
re-run writes 0 cases. `enable` must keep the JS originals.
