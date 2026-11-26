# `open-sse/executors/chatgpt-web/deltaV1.js` — ChatGPT Web `delta_encoding: v1` codec

Source: `js/9router/open-sse/executors/chatgpt-web/deltaV1.js` (252 lines, 2
exports).
Port: `rust/chatgpt-web-delta` (`chatgpt-web-delta-rs` N-API crate).
Adapter: `deltaV1.js` delegates both exports; the decoder class wraps a
serializable Rust state object.

Consumer: `open-sse/executors/chatgpt-web/browserSession.js` (SSE document
reconstruction from ChatGPT's compact delta stream).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `parseChatGptWebEncodedItem(encodedItem)` | Parses one SSE `encoded_item` into `[{event, data, json?, done}]`. CRLF/CR→LF normalization, `:`-comment skip, first-colon field split with one optional leading space stripped, multi-`data:` lines joined `\n`, `[DONE]` → `done:true` + no `json`, unparseable data → no `json` key, trailing flush always dispatches. Non-string → TypeError (`.replace`). | **Ported** |
| `ChatGptWebDeltaV1Decoder` | Stateful decoder: `document`/`lastPath`/`lastOperation`/`streamDone`; `ingest` applies `delta_encoding` (must be `"v1"`, resets state, `continue`s past the done-check) and `delta` events (inherits absent `p`/`o` — JSON `null` does NOT inherit); `snapshot()` deep-clones document. JSON-Pointer paths (`~1`/`~0` unescape, unsafe segments rejected), array indices (`-` append-only, safe-integer + bounds), ops add/append/patch/replace, root patch fan-out, `appendValue` (null/undef→clone, string concat, array push/spread, object merge, else TypeError-ish Error). | **Ported as state machine** (`decoderInit`/`decoderSnapshot`/`decoderIngest`) |

## Bridge conventions

- **Decoder state crosses the wire.** The class becomes three functions:
  `decoderInit()` → `{document,lastPath,lastOperation,streamDone}`,
  `decoderSnapshot(state)` → cloned document, `decoderIngest(state,item)` →
  `{state, events, changed, done}` — the adapter class stores `_state`.
- **Partial mutation on throw.** JS `ingest` keeps mutations applied before
  a delta throws; `decoderIngest` therefore ALWAYS returns the post-ingest
  state plus an `error` field on failure (`{state, error}`), and the adapter
  rethrows (`TypeError:` prefix → `TypeError`, else `Error`). Parse failures
  return the unchanged state.
- **JSON.parse engine** inlined from claude-cloaking (`$utf16`/`$utf16obj`/
  `$num` markers); `structuredClone` ≈ `Value::clone` (all values are
  JSON.parse-derived).
- Pointer segments and object keys stay UTF-16 units; lone-surrogate
  segments never match plain keys (`hasOwn` → false → "does not exist").

## Bugs caught by parity/fuzz

- `$utf16obj` revive produced `""` keys — parser emits key as
  `{"$utf16":[units]}` marker; fixed `index.cjs` revive (same latent fix
  applied to claude-cloaking + cursor-protobuf adapters).
- Intermediate array segments must propagate `arrayIndex` errors
  (`Invalid ChatGPT Web array index: x`), not "path does not exist".

## Verification

- `rust-anything diff`: **12/12** recorded cases (`parseChatGptWebEncodedItem`
  only — the class is js_only; decoder covered by harnesses below).
- `parity-manual.mjs`: **103/103** — 40 parse cases (incl. non-string args)
  + 25 decoder sequences × per-step ingest/snapshot comparison.
- `fuzz-parity.mjs`: **30,000/30,000** seeded random SSE items + delta
  sequences (stateful, compares ingest result AND snapshot each step,
  error name+message normalized for lone surrogates).
- `browserSession.js` (sole consumer) imports cleanly; no dedicated unit
  suite exists for this browser-driven executor.
- Crate: fmt/clippy/test clean.

## Known divergences

- Lone-surrogate pointer segments used with `add`/`replace` on objects
  create keys via `from_utf16_lossy` (U+FFFD) — JS would create the raw
  surrogate key; unreachable from real ChatGPT streams.
- `Date`/exotic objects can't appear (all values are JSON.parse-derived).
