# executors-cursor — open-sse/executors/cursor.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/cursor.js` (`isAgentCapableRequest`, `encodeKvClientMessage`, `tailOnlyCursorMessages`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 239/239, gate pass | RUST_PASS |

Notes: Re-recorded (stale hash from mass-bridge CRLF): 239 cases
(encodeKvClientMessage 215, isAgentCapableRequest 12,
tailOnlyCursorMessages 12); `buildAgentRunFrame`'s 208 stale cases dropped
— it is `js_only` (`crypto.randomUUID()` per call + `encodeMcpTools`;
`CursorExecutor` http2/SSE also js_only). `encodeKvClientMessage`
reproduces `encodeField`/`encodeVarint` semantics from
`rust/cursor-protobuf` (`cursorProtobuf.js` delegates there) — varint,
LEN/VARINT tags, Connect-RPC 5-byte frame; verified against recorded
`$bytes` outputs. Port uses `?.`/`== null`/truthiness JS semantics
helpers. Small surface, `enable`-safe for the three exports.
