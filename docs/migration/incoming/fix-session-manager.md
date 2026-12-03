# fix-session-manager — rust/session-manager

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/sessionManager.js` (all 8 exports) | behavioral-spec/04-core-engine/session-manager.md | local | no (already enabled — `sessionManager.js` delegates to `index.cjs`) | diff 487/487, gate pass | RUST_PASS |

## What was wrong

`deriveSessionId`/`generateBinaryStyleId`/`resolveContinuationId`/
`resolveSessionIdentity`/`resolveSessionId`/`captureSessionId` emit
`crypto.randomUUID()` + `Date.now()` ids. The port used `rand::random()` +
`SystemTime::now()`, so every recorded case mismatched (16/487 match).

## Fix (pin-clock, the designed mechanism)

- Added `src/port/pinned.rs` (tool-generated template, copied from
  `rust/account-fallback/src/port/pinned.rs`) + `mod pinned;` in `port.rs`,
  plus `pinned.json` (`now_ms: 1700000000000`, `seed: 1`) written by
  `rust-anything record --pin-clock`.
- `now_ms()` → `pinned::now_ms() as i64` (real clock in production).
- `uuid_v4()` → when `RUST_ANYTHING_SEED`/`RUST_ANYTHING_NOW_MS` is set
  (record/diff/gate/fuzz drivers), the 16 bytes come from
  `pinned::next_u32()` (mulberry32, resets per case); otherwise
  `rand::random()` — production keeps CSPRNG semantics. `crypto.randomUUID`
  is NOT covered by `--pin-clock` (it only pins `Date.now`/`new Date()`/
  `Math.random`), so the env-gated substitution is the only way to make the
  recorded ids reproducible; it does not change production behavior.
- Gate fixes (pre-existing, surfaced once diff was clean):
  `chunks_exact_mut(4)` → `as_chunks_mut::<4>().0` (clippy);
  two `.unwrap()` in `accumulate_assistant_text` → `match` (panics check).

## Commands run

```
rust-anything build rust/session-manager
rust-anything record rust/session-manager --pin-clock   # 487 cases
rust-anything diff rust/session-manager                  # 487/487
rust-anything gate rust/session-manager                  # pass
```

## Caveats for the orchestrator

- **Circular oracle**: the unit is already enabled, so `record` executes the
  shim (`sessionManager.js` → `index.cjs` → this crate's `.node`). There is
  no `.sessionManager.orig.js`; the "original" recorded is the port itself.
  Deterministic logic (stores, hashing, extraction) was verified against the
  real JS at port time (commit d482bc7); pin-clock makes the random-id cases
  self-consistent. If a pure-JS oracle is ever needed, restore the pre-port
  `sessionManager.js` (git cedb059) as a `.orig.js` and re-record with
  `--module`.
- `--pin-clock` is sticky ("kept for later runs until `--no-pin-clock`"), so
  future `record`/`diff`/`gate` runs stay pinned as long as `pinned.json`
  exists. Do NOT run `record --no-pin-clock` or delete `pinned.json` — the
  uuid/clock paths would go nondeterministic again.
- Module-level `STORES`/`Mutex` state persists across cases in one process;
  record and diff both replay cases in file order in a single process, so
  store-hit cases stay consistent (verified by held-out check: 68 fresh +
  100 perturbed inputs match).
