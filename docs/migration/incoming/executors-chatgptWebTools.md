# executors-chatgptWebTools — open-sse/executors/chatgptWebTools.js
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgptWebTools.js` (`buildToolModeResponse` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases, gate fail (behavior — no recorded cases, expected) | PARTIAL |

Notes: Sole export `buildToolModeResponse` takes/returns fetch `Response`
objects and `ReadableStream`s (`applyToolCallsToJsonResponse`,
`toolCompletionToSseStream`) and delegates to
`translator/webTools.js buildToolAwareResult` (already ported in
`rust/web-tools`, no path-dep allowed) — streams/Response cannot cross the
JSON wire → `js_only`, `exports: []`. `port.rs` holds one `Err` stub;
crate builds clean, fmt+clippy pass after `#![allow(non_snake_case)]` for
the camelCase crate name. `record` re-run writes 0 cases (fingerprint
refreshed). `enable` must keep the JS original.
