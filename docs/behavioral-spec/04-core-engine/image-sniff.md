# `open-sse/executors/chatgpt-web/imageSniff.js` — image format/dimension sniffing

Source: `js/9router/open-sse/executors/chatgpt-web/imageSniff.js` (80 lines,
2 function exports + 2 const exports).
Port: `rust/image-sniff` (`image-sniff-rs` N-API crate).
Adapter: `imageSniff.js` delegates both functions; `MAX_IMAGE_DECODE_EDGE`
(11264) and `MAX_IMAGE_PIXELS` (40_000_000) stay JS literals.

Consumer: `open-sse/executors/chatgpt-web/attachments.js` (attachment
validation before upload).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `sniffImageFormat(bytes)` | `"png"` if `length>=8 && readUInt32BE(0)===0x89504e47`; `"jpeg"` if `length>=3 && bytes[0]===0xff && bytes[1]===0xd8`; `"gif"` if `length>=3 && toString("ascii",0,3)==="GIF"`; `"webp"` if `length>=12 && toString("ascii",0,4)==="RIFF" && toString("ascii",8,12)==="WEBP"`; else `null`. | **Ported** |
| `sniffImageDimensions(bytes)` | `pngDimensions ?? jpegDimensions ?? gifDimensions ?? webpDimensions`. PNG: `length>=24`, sig check, `{width:readUInt32BE(16),height:readUInt32BE(20)}`. JPEG: SOF marker scan from offset 2 (`0xff` sync, SOF ranges c0-c3/c5-c7/c9-cb/cd-cf, skip d8/01/d0-d7, else `offset += 2+readUInt16BE(offset+2)`), `{height:readUInt16BE(offset+5),width:readUInt16BE(offset+7)}`. GIF: `length>=10`, ascii `"GIF"`, `{width:readUInt16LE(6),height:readUInt16LE(8)}`. WebP: `length>=30`, `RIFF`/`WEBP`, chunk `VP8X` (24-bit LE packed dims +1), `VP8 ` (`readUInt16LE & 0x3fff`), `VP8L` (`readUInt32LE(21)` bit fields +1), else null. | **Ported** |

## Bridge conventions

- **Generic byte-view model** (`b_len`/`idx_eq`/`idx_num`/`idx_or`/
  `b_read`/`b_to_string`): the originals mix generic JS `.length`/`[i]`
  access with Buffer-only methods on the same value, so the port models
  each receiver kind separately:
  - `$buffer` (real Buffer): full `readUInt16/32(BE|LE)` + ascii
    `toString("ascii",s,e)` (`& 0x7f` per byte, JS slice clamping).
  - `$bytes` (Uint8Array): `.length`/`[i]` work; `readUInt*` → TypeError
    `bytes.readUInt32BE is not a function`; `.toString()` → TypedArray
    join(",") of ALL elements (args ignored).
  - Plain arrays: `.length`/`[i]`/join(",") toString.
  - Strings: `.length`/char indexing; `toString()` returns the WHOLE
    string (args ignored).
  - `{length:n}` objects: member reads for length/index; `toString` own
    member (non-callable via JSON) → TypeError shadowing
    `Object.prototype.toString`.
  - `null`/`undefined` → `Cannot read properties of null/undefined
    (reading 'length'|'toString')`; numbers/booleans → `length` is
    `undefined`→NaN (format → `null`, dimensions → TypeError when a
    method is reached).
- **Key order preserved**: jpegDimensions' literal is `{height,width}`
  vs `{width,height}` elsewhere — caught by `rust-anything diff`.
- Buffer `readUInt*` out-of-bounds → `RangeError: The value of "offset"
  is out of range...` (unreachable via the length guards in practice).

## Bugs caught by parity/fuzz

- `{toString: undefined}` own-member shadowing → TypeError (first fuzz
  find class; fixed in `b_to_string`).
- `Uint8Array.toString("ascii",s,e)` ignores args → "," join — the real
  reason `sniffImageFormat(uint8)` throws on `readUInt32BE` while
  `sniffImageDimensions` diverges per-format.

## Verification

- `rust-anything diff`: **1064/1064** recorded cases (49 throws) —
  includes truncations of every corpus header and the exotic arg pool.
- `parity-manual.mjs`: **74/74** — real PNG/GIF/WebP(VP8X/VP8 /VP8L)/JPEG
  headers plus Uint8Array/array/string/null/object edge cases.
- `fuzz-parity.mjs`: **80,000/80,000** — mutated buffers + exotic args.
- `attachments.js` (sole consumer) imports cleanly; no dedicated unit
  suite exists for this browser-driven executor.
- Crate: fmt/clippy/test clean.

## Known divergences

- Own-property `toString`/`readUInt*` that ARE callable can't be
  expressed over the JSON wire — JSON args never carry functions, so any
  present member is treated as non-callable (TypeError), matching every
  recordable input.
- `Symbol.toStringTag` / Proxy receivers are not modeled (not
  JSON-representable).
