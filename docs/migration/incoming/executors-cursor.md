# executors-cursor — open-sse/executors/cursor.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/cursor.js` (`isAgentCapableRequest`, `encodeKvClientMessage`, `tailOnlyCursorMessages`) | behavioral-spec/04-core-engine | local | yes | diff 239/239, gate pass; crate converted to real API (`is_agent_capable_request(&Value)->bool`, `encode_kv_client_message(...)->Vec<u8>` protobuf+connect-RPC frame, `tail_only_cursor_messages(&Value)->Value`, `bytes_to_value` for the recorded `$bytes` shape) with `napi-compat` bridge; 239/239 recorded cases replayed ($bytes markers decoded, not skipped), 9 unit tests | RUST_PASS |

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
