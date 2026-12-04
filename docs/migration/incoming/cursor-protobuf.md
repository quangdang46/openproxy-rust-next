# cursor-protobuf — open-sse/utils/cursorProtobuf.js (real-API conversion, codec half)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/cursorProtobuf.js` (11 codec exports converted; 11 tool/MCP builders + 7 request builders stay JS) | behavioral-spec/04-core-engine/cursor-protobuf | local | yes (already enabled) | unit 9/9, recorded 203/1881 replayed 0 mismatches, `napi-compat` build + `.node` verified | RUST_PASS (codec surface) |

## What was converted (real-crate-migration.md §2/§6/§6a)

Pure typed codec — bytes in, typed structs out, no `serde_json::Value`:

- `encode_varint(u64) -> Vec<u8>`, `encode_field(u32, WireType, &FieldValue) -> Vec<u8>`
  (preserves the JS FIXED32-returns-`[]` quirk).
- `decode_varint(&[u8], usize) -> (i32, usize)` — preserves the JS
  int32 accumulator wrap (`0xFFFFFFFF` → `-1`).
- `decode_field -> DecodedField`, `decode_message -> MessageFields`
  (insertion-ordered field map; LEN values → `WireValue::Bytes`,
  FIXED32/64 → raw byte slices, unknown/group wires → `Null`).
- `extract_text_from_response -> ExtractedResponse` (`text` /
  `tool_call{id,name,arguments,is_last}` / `thinking` / `decode_error` /
  base64 `raw`).
- Builders: `encode_instruction`, `encode_model`, `encode_cursor_setting`,
  `encode_message_id`.

## Documented remainder (stays scaffold/JS)

- 11 arbitrary-JSON exports (`encodeMessage`, `encodeMcpTool`,
  `encodeToolResult`, `buildToolResultRequest`, agent-value + MCP
  tool/args/result builders) — entangled with V8-exact `JSON.stringify`
  and JS coercion of arbitrary payloads.
- 7 request builders (`encodeMetadata`, `encodeRequest`,
  `buildChatRequest`, `generateCursorBody`, `generateToolResultBody`,
  `wrapConnectRPCFrame`, `parseConnectRPCFrame`) — `uuidv4`/`zlib`/env.

## Recorded corpus

1 881 cases; **203 replayed, 0 mismatches, 1 678 skipped** — the skips
are the js_only builders (~900 cases) plus fuzz args with no typed
representation (≥ 2³² varints, non-integer/fractional or `-0` offsets,
non-byte buffers, non-UTF-8 LEN payloads, truthy non-string summaries).
Two replay-harness fixes were needed to reach 0 mismatches: FIXED-wire
decode results serialize as plain arrays (not `$bytes`), and JS `-0`
positions are unrepresentable as `usize` (skipped).

## Divergences (documented in `src/lib.rs`)

- u64 LEB128 vs JS f64/int32 truncation: identical for all values
  < 2³²; ≥ 2³² JS emits a truncated-u32 prefix plus tail bytes — typed
  API encodes the true u64 value instead.
- `usize` offsets vs JS f64 positions (`-0`/fractional unrepresentable).
- String/bytes coercion is the caller's job; JS `ToString`/`ToNumber`
  on exotic receivers is unrepresentable.

`cursor_protobuf_rs.node` rebuilt under `napi-compat` and verified via
`index.cjs` (`encodeVarint(300)` → `[0xAC,0x02]`). See also
`fix-cursor-protobuf.md` for the pre-conversion scaffold diff notes.
