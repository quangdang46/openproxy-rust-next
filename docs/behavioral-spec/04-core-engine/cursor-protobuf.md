# `open-sse/utils/cursorProtobuf.js` — Cursor ConnectRPC protobuf codec

Source: `js/9router/open-sse/utils/cursorProtobuf.js` (~1100 lines, 29 named
exports).
Port: `rust/cursor-protobuf` (`cursor-protobuf-rs` N-API crate).
Adapter: `cursorProtobuf.js` delegates the 22 pure codec exports; the
uuidv4/zlib/env-bound request builders stay JS-side.

Consumers: `open-sse/executors/cursor.js` (chat + agent tool-call loops).

The module is a hand-rolled protobuf wire codec for Cursor's ConnectRPC API:
varint/field/message encode+decode, agent-value (struct/list/bytes) codec,
MCP tool-definition/args/result codec, and response-text/tool-call
extraction. No protobuf library — every function reproduces JS semantics
exactly (int32 `|`/`<<`/`>>`, `ToNumber`/`ToInt32` coercions, `Buffer` vs
`Uint8Array` slice types, `TextDecoder` errors).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `encodeVarint(value)` | LEB128 varint; BigInt mixed with `&`/`<<`/compare throws `TypeError: Cannot mix BigInt and other types`; negative int32 wraps via `>>> 0`. | **Ported** |
| `encodeField(fieldNum, wireType, value)` | Tag + payload per wire type (0/1/2/5); fixed32/64 use DataView LE. | **Ported** |
| `encodeToolResult(toolResult)` | Nested message: tool_call_id, tool_name, result content, is_error. | **Ported** |
| `encodeMessage(content, role, messageId, chatModeEnum?, isLast?, hasTools?, toolResults?, serverBubbleId?)` | Chat message message; `toolResults:null` + `hasTools` throws `.length` TypeError (undefined → `[]`). | **Ported** |
| `encodeInstruction(text)` / `encodeModel(modelName)` / `encodeCursorSetting()` | Fixed sub-messages. | **Ported** |
| `encodeMetadata()` | Machine/session/env headers + `new Date()`. | **js_only** — env/time-bound |
| `encodeMessageId(messageId, role, summaryId?)` | ID sub-message. | **Ported** |
| `encodeMcpTool(tool)` / `encodeMcpToolDefinition(tool)` / `encodeMcpTools(tools?)` | MCP tool defs; empty tools → empty bytes. | **Ported** |
| `encodeRequest(messages, modelName, tools?, reasoningEffort?, forceAgentMode?)` | Full chat request incl. uuidv4 request id + metadata. | **js_only** — uuidv4/env |
| `buildChatRequest(...)` | encodeRequest alias path. | **js_only** — calls encodeRequest |
| `buildToolResultRequest(toolResult)` | Deterministic tool-result request body. | **Ported** |
| `wrapConnectRPCFrame(payload, compress?)` | 5-byte ConnectRPC envelope + optional gzip. | **js_only** — zlib byte-parity |
| `generateCursorBody(...)` / `generateToolResultBody(toolResult)` | uuidv4 + frame wrap. | **js_only** — uuidv4/zlib |
| `decodeVarint(buffer, offset)` | → `[result, pos]`; **generic JS indexing** — null/undefined `.length` throws, strings iterate UTF-16 units, plain objects/booleans yield `[0, offset]`. | **Ported** |
| `decodeField(buffer, offset)` | → `[fieldNum, wireType, value, pos]`; same generic indexing; LEN slices return `Buffer`/`Uint8Array`/string/array per input type. | **Ported** |
| `decodeMessage(data)` | → `Map` fieldNum → `[{wireType, value}]`; repeated fields append. Same generic indexing; **non-terminates on pos-regressing malformed input exactly like the original** (documented; harnesses feed only encoder-produced/truncated buffers). | **Ported** |
| `parseConnectRPCFrame(buffer)` | Envelope parse + optional gunzip. | **js_only** — zlib |
| `extractTextFromResponse(payload)` | → `{text, error, toolCall, thinking}`; nested decodeMessage on field values. | **Ported** |
| `encodeAgentValue(value)` / `decodeAgentValue(bytes)` | Agent struct/list/string/bytes codec. | **Ported** |
| `decodeMcpArgs(bytes)` | MCP args map from pair entries. | **Ported** |
| `encodeMcpResultSuccess(opts?)` / `encodeMcpResultError(message)` / `encodeMcpResultToolNotFound(name)` | MCP result envelopes. | **Ported** |

## Bridge conventions

- **Generic indexing for decoders.** `decodeVarint`/`decodeField`/
  `decodeMessage` read `buffer.length`, `buffer[pos]` (`& 0x7f`/`& 0x80`),
  `buffer.slice(a,b)` and `pos + length` directly — *not* `Buffer.from`
  coercion. `Indexable` models the five JS cases: bytes (Buffer/Uint8Array
  markers), UTF-16 strings, arrays, `{length}`-bearing objects (element reads
  via own-property lookup), and index-less values (loops never run →
  `[0, offset]` / empty Map). `pos` stays a raw JS value through `+`
  (string concat possible) and relational compares (NaN → false).
- **`DVal::Str`/`DVal::Arr`** carry non-byte slice results; nested
  `decodeMessage` re-interprets them as pseudo-bytes (per-char/per-element
  `ToInt32 & 0xff`) matching the original's char-by-char iteration.
- **`$num` markers** preserve NaN/±Infinity/-0 across the JSON wire;
  `restoreError` rethrows TypeError/RangeError/URIError.

## Verification

- `rust-anything diff`: **1688/1688** recorded cases (js_only cases filtered
  out of `cases.jsonl` — 2365 recorded, 1688 kept).
- `parity-manual.mjs`: **315/315** curated cases across all 22 exports.
- `fuzz-parity.mjs`: **420,000/420,000** deterministic seeded cases —
  decoders fed only encoder-produced buffers (whole or truncated) plus
  `terminates()` pos-monotonicity guard, because the original non-terminates
  on malformed input (int32-wrapped LEN lengths regress `pos`).
- Consumer tests: cursor suite 97/97 (`oauth-cursor-auto-import` 8 fails are
  catalogued known-fails, unrelated OAuth path).
- Crate: fmt/clippy/test clean.

## Known divergences (documented, unreachable in practice)

- `Date` objects and exotic `valueOf`/`Symbol.toPrimitive` objects in
  decoder/index positions approximate via `[object Object]`/NaN paths.
- The non-termination behavior on malformed wire input is faithfully
  reproduced — callers never feed untrusted bytes (executor validates
  upstream frames first via the JS-side `parseConnectRPCFrame`).
