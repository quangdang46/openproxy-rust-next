# open-sse-utils — open-sse/utils/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/` (34 files, 138 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment. 30 of 34 files have crates; the 4
uncovered files have no portable function surface.

Update (aws-event-stream): `parseEventFrame` is now ported too — the
`instanceof Uint8Array` guard is expressible on the wire (`{"$bytes":…}`
/`{"$buffer":…}` markers) and the payload `JSON.parse` is reproduced
V8-faithfully in `rust/aws-event-stream/src/port.rs` (error message
templates + UTF-16 positions, JS doubles with `{"$num":…}` for
±Infinity, `{"$utf16":…}` lone-surrogate strings, JS own-property key
order). diff 285/285. Shim still carries the JS body pending delegation.

Covered files → crates:

| File | Crate |
|---|---|
| `awsEventStream.js` | `rust/aws-event-stream` |
| `awsSigv4.js` | `rust/aws-sigv4` |
| `bypassHandler.js` | `rust/bypass-handler` |
| `claudeCliVersion.js` | `rust/claude-cli-version` |
| `claudeCloaking.js` | `rust/claude-cloaking` |
| `claudeSignature.js` | `rust/claude-signature` |
| `clientDetector.js` | `rust/client-detector` |
| `codexToolSchema.js` | `rust/codex-tool-schema` |
| `cursorChecksum.js` | `rust/cursor-checksum` |
| `cursorProtobuf.js` | `rust/cursor-protobuf` |
| `debugLog.js` | `rust/debug-log` |
| `error.js` | `rust/error-utils` |
| `geminiCookies.js` | `rust/gemini-cookies` |
| `kiroSessionReplay.js` | `rust/kiro-session-replay` |
| `modelMarkers.js` | `rust/model-markers` |
| `ollamaTransform.js` | `rust/ollama-transform` |
| `opencodeFingerprint.js` | `rust/opencode-fingerprint` |
| `proxyFetch.js` | `rust/proxy-fetch` |
| `reasoningContentInjector.js` | `rust/reasoning-content-injector` |
| `requestLogger.js` | `rust/request-logger` |
| `responsesStreamHelpers.js` | `rust/responses-stream-helpers` |
| `sessionManager.js` | `rust/session-manager` |
| `sse.js` | `rust/sse` |
| `stream.js` | `rust/stream` |
| `streamHandler.js` | `rust/stream-handler` |
| `streamHelpers.js` | `rust/stream-helpers` |
| `tagBlocks.js` | `rust/tag-blocks` |
| `toolDeduper.js` | `rust/tool-deduper` |
| `upstreamHeaders.js` | `rust/upstream-headers` |
| `usageTracking.js` | `rust/usage-tracking` |
| `webCookieAuth.js` | `rust/web-cookie-auth` |

Uncovered files:

| File | Verdict |
|---|---|
| `sseConstants.js` (23 lines) | constants only (`SSE_DONE`, `SSE_HEADERS*`) — no functions, bridge refuses; inline values or leave JS |
| `writableDataDir.js` (30 lines) | `getWritableDataDir` — env/fs probe, js_only |
| `zstdCompat.js` (8 lines) | `ACCEPT_ENCODING` const gated on `zlib.createZstdDecompress` — feature-detect const, no function |
| `claudeToolTypeSelfCheck.mjs` (117 lines) | self-check SCRIPT (node assert runner, no exports) — dev tooling, not runtime logic |

Nothing portable remains in this unit.
