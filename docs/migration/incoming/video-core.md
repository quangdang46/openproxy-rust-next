# video-core — open-sse/handlers/videoCore.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/videoCore.js` (`getVideoConfig`, `sanitizeSecrets` ported; `handleVideoProxyCore` + `VIDEO_ACTIONS` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 115/115 | RUST_PASS |

Notes: `rust-anything.json` unit is the real file
`open-sse/handlers/videoCore.js`. Two exports ported:
`getVideoConfig(provider)` (:17) — per-provider video config resolution,
and `sanitizeSecrets(text, credentials)` (:96) — scrubs credential material
from text. js_only: `handleVideoProxyCore` (:151) — async proxy handler
(fetch/stream IO), and the `VIDEO_ACTIONS` const (:15, `Set` of
`["generations","edits","extensions"]` — data, stays JS). The JS file does
not yet delegate to `rust-runtime/` — enable pending. `src/port.rs` has no
`unimplemented!`; `video_core.node` built. Distinct from
`open-sse/handlers/videoProviders/` (`getVideoAdapter`, already RUST_PASS)
and the `src/app/api/v1/videos/*` routes (js_only).
