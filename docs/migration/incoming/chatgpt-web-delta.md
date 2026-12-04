# chatgpt-web-delta — open-sse/executors/chatgpt-web/deltaV1.js (real-API conversion)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/chatgpt-web/deltaV1.js` (`parseChatGptWebEncodedItem` + `ChatGptWebDeltaV1Decoder`) | behavioral-spec/04-core-engine/chatgpt-web-delta | local | yes (already enabled) | unit 14/14, recorded 1/12 replayed 0 mismatches, `napi-compat` build + `.node` verified | RUST_PASS (typed surface; class boundary stays JS) |

## What was converted (real-crate-migration.md §2/§6/§6a)

- JS `ChatGptWebDeltaV1Decoder` **class → explicit-state struct** per the
  plan note: state `{document, lastPath, lastOperation, streamDone}` with
  `decoder_init` / `decoder_snapshot` / `decoder_ingest`; the JS wrapper
  `deltaV1.js` threads `{state}` across the wire.
- `parse_chat_gpt_web_encoded_item` — the SSE line parser.
- JSON-Pointer ops: `p`/`o` inherit `lastPath`/`lastOperation` **only when
  the key is absent** (JSON `null` does NOT inherit); unsafe keys
  (`__proto__`, `constructor`, `prototype`) rejected.
- Partial-mutation-on-throw preserved via the `{state, error}` result
  channel — a failed `ingest` returns the mutated state plus the error,
  matching the JS class.

## Recorded corpus

`cases.jsonl` has only **12 cases**, of which 11 are recorded JS
`TypeError` throws (the typed API is infallible → skipped) — **1 replayed,
0 mismatches**. Coverage rests on the 14 typed unit tests
(lifecycle, patch root, unsafe keys, partial mutation, unsupported
encoding, missing-`v` → `$undefined` marker, done flag, SSE edge cases).

## Divergences (documented in `src/lib.rs`)

- Typed API is infallible where JS throws TypeError on malformed wire
  input; the error channel carries decoder-level failures only.
- `napi-compat` scaffold (`src/{js,utf16,port,napi}.rs`) preserved
  verbatim; `chatgpt_web_delta_rs.node` rebuilt under the feature and
  verified via `index.cjs`.
