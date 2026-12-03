# fix: cursor-checksum — open-sse/utils/cursorChecksum.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/cursorChecksum.js` (`generateHashed64Hex`, `generateSessionId`, `generateCursorChecksum` ported; `buildCursorHeaders` js_only) | — | local | no (pending enable) | diff 655/889, gate fail | PARTIAL |

## Root cause

`generateCursorChecksum` embeds `Math.floor(Date.now() / 1e6)` in the Jyh
cipher (`js/9router/open-sse/utils/cursorChecksum.js:43-92` calls the port
with `Date.now()` injected via `rust/cursor-checksum/index.cjs:64,75`). The
recording was made unpinned, so every replay produced a different 8-char
base64 prefix (`zVBSTCiv…` recorded vs `zUpMWja3…` replayed). All 211
checksum cases share one prefix — a single timestamp quotient.

## Fix applied

- Added `rust/cursor-checksum/pinned.json` = `{"now_ms": 1796226500000,
  "seed": 0}` — the `record --pin-clock` artifact format (`Pin{now_ms,seed}`),
  hand-written because **re-recording is not an option**: the JS module was
  already rewired to call the Rust port (`cursorChecksum.js:8-33`), so
  `record` would capture the port's own output as the oracle (circular).
- `now_ms` was recovered by inverting the Jyh cipher on the recorded prefix
  `zVBSTCiv`: base64url-decode → undo `(b ^ t) + i` chain → 6 timestamp bytes
  → `t32 = 1796226` → `now ∈ [1796226000000, 1796227000000)` ms
  (2026-12-02T15:40Z–15:56Z, matching `cases.jsonl` mtime Dec 2 22:54 +07).
  Any value in that window yields the identical quotient and checksum.
- `diff`/`gate` pin `Date.now()`/`Math.random` from `pinned.json` via
  `RUST_ANYTHING_NOW_MS`/`RUST_ANYTHING_SEED` (verified in
  `.rust-anything/diff.mjs:102-127`). The port needs no `pinned.rs`: `now`
  arrives as an injected argument (`index.cjs` `needsNow` spec).

## Result

- `diff`: **655/889** — every ported-export case matches (was 444/889).
- Remaining 234 failures are all `buildCursorHeaders` → `{"missing":true}`:
  js_only by design (crypto.randomUUID ×4, `Intl` timezone,
  `process.platform/arch` — `rust-anything.json` js_only reason) **and**
  irreducibly nondeterministic (fresh UUIDs per call can never equal the
  recorded ones). No port change can match them; they need either removal
  from `cases.jsonl` at next legitimate re-record or `known-diffs.jsonl`
  entries (234 > 10% cap → gate rejects anyway).

## Gate status (fail, all pre-existing/irreducible)

- `api`/`behavior`: the 234 js_only cases above.
- `size`: 595 Rust lines vs 156 JS (3.8x) — uuid@13 v5 edge-case semantics
  (lone surrogates, array-likes, `{length}` objects) legitimately inflate
  the port; helpers live in shared `js-bridge`.
- `error cases`: zero recorded error cases exist; wire-representable inputs
  cannot make the original throw (no Symbol/BigInt-throw paths reachable
  through JSON markers). Unsatisfiable without new `--inputs` + re-record.
- `recording`/`coverage`: pass.

## Notes for orchestrator

- `pinned.json` is load-bearing: deleting it reintroduces all 211 checksum
  mismatches. Keep it committed with the crate.
- If a future legitimate re-record happens (original JS restored), record
  with `--pin-clock` so `pinned.json` is regenerated canonically.
