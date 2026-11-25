# `open-sse/services/cursorModels.js` — Cursor live model catalog parsing

Source: `js/9router/open-sse/services/cursorModels.js` (264 lines, 6 exports).
Port: `rust/cursor-models` (`cursormodels-rs` N-API crate).
Adapter: `cursorModels.js` delegates the 4 sync parse exports; the
fetch/cache/http2 half stays JS-side.

The module fetches Cursor's account-specific model picker via the AgentService
`GetUsableModels` Connect RPC (HTTP/2, `application/proto`) and decodes the
protobuf response. Only the decode/parse half is portable.

## Exports

| Export | Behavior |
|---|---|
| `parseCursorUsableModels(payload)` | `decodeMessage(payload)` → field 1 entries → per entry `decodeMessage(entry.value)` → `ModelDetails`: `id` = field 1 string `.trim()` (skip empty/dup via `seen`), `name` = first non-empty of field 4 (`displayName`), 5 (`displayNameShort`), 3 (`displayModelId`), else `id`, then `.trim()`. → `[{id, name}]`. |
| `parseCursorAvailableModels(payload)` | Same shape over response field 2 (`AvailableModels`): `id` = field 1, flags = `firstBool` on fields 2 (`defaultOn`), 4 (`isChatOnly`), 5 (`supportsAgent`), 35 (`isHidden`) → `[{id, defaultOn, isChatOnly, supportsAgent, isHidden}]`. |
| `mergeCursorModelFlags(models, payload)` | `available = parseCursorAvailableModels(payload)` FIRST (decode errors propagate even for non-array `models`). Empty available or non-array `models` → `models` unchanged. Else `models.map`: `flagsById.get(model.id)` hit → `{...model, ...flags}`; miss → same element. `model.id` on null/undefined throws V8 read error. |
| `resolveAutoModelSelection(models)` | Non-array/empty → `null`. `usable` = elements with truthy `supportsAgent` && falsy `isChatOnly` && falsy `isHidden` (`null`/`undefined` elements throw). Empty → `null`. `preferred` = first `defaultOn`-truthy else `usable[0]`. → `{modelId: preferred.id, matchedBy: "auto-default"}` (`modelId` keeps its own-prop slot even when undefined). |
| `resolveCursorModels` | **js_only** — async fetch + 5-min TTL `catalogCache` + http-call; calls the ported parse/merge. |
| `clearCursorModelCache` | **js_only** — clears the JS-side cache map. |

## Inlined dependency: protobuf decode trio

`decodeVarint` / `decodeField` / `decodeMessage` from
`open-sse/utils/cursorProtobuf.js` (~60 lines) are ported inside the crate —
they are this module's only cursorProtobuf dependency. `cursorProtobuf.js`
itself remains unported (its ~30 exports serve the chat executor path).

- `decodeVarint`: JS `|=`/`<<` **int32** semantics — the result is a signed
  32-bit value sign-extended to a JS number; `<<` masks the shift count & 31.
  Out-of-range/negative indices read as `undefined` → 0 in bitwise ops.
- `decodeField`: wire types VARINT(0)/FIXED64(1)/LEN(2)/FIXED32(5); LEN and
  FIXED slices use JS `TypedArray.prototype.slice` index semantics (negative
  indices count from end, clamped). Unknown wire types → `value=null`,
  `pos=pos1`.
- `decodeMessage`: `Map<fieldNum, [{wireType, value}]>`; loop
  `while pos < data.length`. **Known faithful hazard:** a LEN field whose
  length varint decodes negative makes `pos` non-monotonic (`pos = pos2 +
  length` can regress), so adversarial payloads can loop forever — identical
  in the JS original (latent upstream bug, preserved for parity; real
  GetUsableModels responses never contain such fields).
- `firstString`: `fields.get(n)?.[0]?.value`; `!value || typeof === "number"`
  → `""`; else `Buffer.from(value).toString("utf8")` (WTF-8 → U+FFFD).
- `firstBool`: `value === 1` strict.

## Payload input kinds

`decodeMessage(data)` only needs `.length`/`[i]`/`.slice`:

- `Uint8Array`/`Buffer` → `$bytes`/`$buffer` markers → byte semantics.
- String → UTF-16 units; `[i]` yields a 1-unit string whose `& 0x7f`/`& 0x80`
  ToInt32 is nonzero only for ASCII digits; LEN slices stay strings and
  `Buffer.from(str)` utf8-encodes them.
- Plain array → elements stored as ToInt32 (indexing and `Buffer.from`
  ToUint8 agree mod 256); arbitrary element values supported.
- `null`/`undefined` → `TypeError: Cannot read properties of null/undefined
  (reading 'length')`; numbers/booleans/plain objects/`$map`/`$set`/`$date`/
  `$bigint`/`$num` → `.length` undefined → empty decode → `[]`.

## Merge/spread fidelity

- `{...model, ...flags}`: model's own enumerable props in insertion order
  (plain objects; arrays → `"0".."n-1"` index keys; `$bytes`/`$buffer` →
  Uint8Array index keys; other markers/primitives → none), then flags'
  `{id, defaultOn, isChatOnly, supportsAgent, isHidden}` entries — existing
  keys overwritten in place, new keys appended.
- `flagsById` lookup compares `model.id` as a JS Map key (string equality;
  `$utf16` ids compare by UTF-16 units; non-strings miss).
- `resolveAutoModelSelection` prop reads use V8 null/undefined errors;
  `modelId: undefined` preserved as an own property via `$undefined`.

## Evidence

- `parity-manual.mjs`: **107/107** hand cases (real protobuf payloads built
  with the reference `encodeField`, Uint8Array + Buffer + string + array +
  non-bytes payloads, all merge/resolve edge cases).
- `fuzz-parity.mjs`: **13,500/13,500** — 2,500 structured random protobuf
  payloads × 3 exports + 3,000 random model lists × 2 exports. Fully random
  byte strings excluded (see decode hazard above).
- `cases.jsonl`: **211 recorded cases** → diff **211/211** through the
  adapter (stale-fingerprint warning expected — adapter is the new module
  surface; js_only-export cases dropped per model-utils precedent).
- Consumer tests `cursor-models.test.js` + `cursor-auto-model.test.js`:
  **12/12**.
- `gen-inputs.mjs` reproduces `inputs.jsonl` (87 authored cases; recorder
  expanded to 315 incl. js_only, filtered to 211).
- fmt / clippy `-D warnings` / `cargo test` clean.
