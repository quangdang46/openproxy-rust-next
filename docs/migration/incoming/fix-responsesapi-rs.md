# fix-responsesapi-rs — rust/responsesapi-rs

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/formats/responsesApi.js` (all 5 exports) | behavioral-spec (translator formats) | local | no (already enabled — `responsesApi.js` delegates to `index.cjs`, wire-unsafe args fall back to `.responsesApi.orig.js`) | diff 339/339, gate pass | RUST_PASS |

## What was wrong

`clampResponsesCallId` emits `` `call_${Date.now()}_${seq}` `` for falsy /
overlong ids. The port's `entropy_now` fell back to `SystemTime::now()`, so
all 91 fallback-id cases mismatched the recorded timestamps (248/339 match).

## Fix (pin-clock, the designed mechanism)

- Added `src/port/pinned.rs` (tool-generated template, copied from
  `rust/account-fallback/src/port/pinned.rs`) + `mod pinned;` in `port.rs`,
  plus `pinned.json` (`now_ms: 1700000000000`, `seed: 1`) written by
  `rust-anything record --pin-clock`.
- `entropy_now()` fallback `SystemTime::now()` → `pinned::now_ms()`
  (explicit `entropy.now` still wins; real clock in production).
- The per-process `RESPONSES_CALL_ID_SEQ` (`AtomicU64`) already mirrors the
  original's `responsesCallIdSeq`; verified no wire-unsafe `clampResponsesCallId`
  cases exist that would have desynced the counter between record (through
  the shim → Rust) and diff (direct to port).
- Gate fix (pre-existing): `.unwrap()` in `marker()` → `let`-chain (panics
  check).

## Commands run

```
rust-anything build rust/responsesapi-rs
rust-anything record rust/responsesapi-rs --pin-clock   # 339 cases
rust-anything diff rust/responsesapi-rs                  # 339/339
rust-anything gate rust/responsesapi-rs                  # pass
```

## Caveats for the orchestrator

- The recorded oracle is the enabled shim (`responsesApi.js`), which routes
  wire-safe args to this crate and wire-unsafe args (bigint/Date/Map/cyclic)
  to `.responsesApi.orig.js` — coverage confirms both files ran. For
  `clampResponsesCallId` all 103 recorded cases are wire-safe, so the Rust
  seq counter and the orig JS counter never interleave; safe.
- `--pin-clock` is sticky; keep `pinned.json` and do not run
  `record --no-pin-clock`.
- `oracle.mjs`/`parity-manual.mjs`/`fuzz-parity.mjs` in the crate dir are
  pre-existing custom harnesses, untouched.
