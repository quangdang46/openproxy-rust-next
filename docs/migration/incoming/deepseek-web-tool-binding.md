# deepseek-web-tool-binding — open-sse/translator/deepseekWebToolBinding.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/deepseekWebToolBinding.js` (`asRecord`, `hasMalformedDeepSeekToolMarkup`, `hasMalformedDeepSeekToolIntent` ported; `validateToolArguments`, `finalizeBoundCalls`, `finalizeParsedToolCalls` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 113 cases, diff 113/113, gate pass | RUST_PASS |

Notes: Windows verify, fresh scaffold. `hasMalformedDeepSeekToolIntent`
delegates to `webtools_rs::port` (`parse_loose_json_object`,
`get_requested_tool_names`, `resolve_requested_tool_name`) — the JS
`webTools.js` itself already delegates to that same crate, so parity is
structural. js_only reasons: `validateToolArguments` compiles schemas via
Ajv 2020 behind a `WeakMap` cache (no Rust equivalent); the two
`finalize*` functions call it plus `getToolNonce` (WeakMap+Math.random
nonce that stays JS-side in `web-tools`). `rust-anything build` needs an
absolute crate path on Windows (relative path fails manifest lookup).
