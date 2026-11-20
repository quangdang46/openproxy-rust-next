# awsEventStream — AWS EventStream binary framing

Source: `js/9router/open-sse/utils/awsEventStream.js` (9Router `open-sse/utils/awsEventStream.js`).
Crate: `rust/aws-event-stream` (N-API).

## Ported (RUST_PASS)

- `crc32(bytes)` — standard CRC32 (poly 0xEDB88320, init/xorout 0xFFFFFFFF).
  `for (const byte of bytes)` semantics replicated: iterables = Uint8Array
  (`$bytes` marker), Array, string (code points), Map (`$map` → `[k,v]` pairs),
  Set (`$set`); each element `ToInt32(ToNumber(x))` — strings via JS `Number()`
  (hex literals, whitespace, Infinity), arrays via join(","). Non-iterables
  throw `TypeError: bytes is not iterable`.
- `encodeEventFrame(headers = {}, payload = null)` — frame layout
  `[totalLen u32][headersLen u32][preludeCrc u32][headers][payload][msgCrc u32]`,
  big-endian. Headers via `Object.entries` (UTF-16-unit string indexing,
  canonical array-index key ordering), type-7 string headers,
  `String(value)` coercion, name-len byte wraps mod 256, value-len wraps mod
  65536. Payload `JSON.stringify` with JS semantics (non-finite → `null`,
  undefined members skipped, Uint8Array → `{"0":b,…}`). Returns `Uint8Array`
  via `{"$bytes": […]}` marker revived in `index.cjs` (`rDynV`).

## JavaScript-only (`js_only`)

- `parseEventFrame(data, limits)` — `data instanceof Uint8Array` class
  identity cannot cross the N-API bridge. Its internal `crc32` calls now hit
  the Rust implementation (no duplicate logic).

## Bridge notes

- `index.cjs` carries the `rDynV` marker-revival + `Object.defineProperty`
  decode fixes; `rust-anything refresh` regenerates the file and wipes them —
  reapply after any refresh.
- `rust-anything build` fails in this environment (`manifest path … does not
  exist`); `.node` is produced via `cargo build --release` + copy of
  `target/release/<name>.dll` → `<name>.node`.

## Verification

- `rust-anything diff`: 123/123 recorded cases (19 throw paths).
- Smoke: `crc32(TextEncoder.encode("123456789")) === 0xCBF43926`;
  `encodeEventFrame` → `parseEventFrame` round-trips headers+payload;
  `encodeEventFrame()` → 16-byte empty frame; `encodeEventFrame(null)` throws
  `Cannot convert undefined or null to object`.
- `cargo fmt` / `clippy -D warnings` / `cargo test`: clean.
