# Fix: rust/account-fallback — timestamp divergences → pinned clock

Unit: `open-sse/services/accountFallback.js` (crate `rust/account-fallback`,
N-API). Date of fix: 2026-12-02.

## Symptom

`rust-anything diff rust/account-fallback` reported **1474/1862** cases match.
All 388 mismatching cases (91 distinct signatures) were pure wall-clock
divergence: functions that embed `Date.now()` in ISO-8601 outputs
(`getUnavailableUntil`, `buildModelLockUpdate`, `applyErrorState`,
`isAccountUnavailable`, `formatRetryAfter`, `isModelLockActive`,
`getEarliestRateLimitedUntil`, `getEarliestModelLockUntil`,
`filterAvailableAccounts`) recorded one timestamp and replayed another.
Verified: every `- expected/got` line in the diff log differed only inside an
ISO timestamp (`/tmp` log pattern `20NN-NN-NNT..:..:..`); zero non-timestamp
mismatches existed, so there were **no real behavioral bugs** to fix.

## Root cause

`js/9router/open-sse/services/accountFallback.js` is already rewired to the
Rust port (`callRust(rustAF…, Date.now())` — see lines 5, 59, 66, 75, 84, 103,
111, 118, 132, 153). The 9 time-dependent exports take a trailing `now`
(epoch ms) argument; `index.cjs`'s `prepare()` appends `Date.now()` when the
caller omits it. During `record` and `diff` that `Date.now()` was the real
wall clock, so recorded ISO strings could never equal replayed ones.

## What changed

1. **`rust-anything record rust/account-fallback --pin-clock`** — re-recorded
   all cases with the clock pinned at `now_ms = 1700000000000`
   (2023-11-14T22:13:20Z, UTC) and `Math.random` seeded deterministically.
   The tool wrote `pinned.json` (`{"now_ms":1700000000000,"seed":1}`) and
   scaffolded `src/port/pinned.rs`.
2. **`src/port.rs`**:
   - added `mod pinned;` (the scaffolded `src/port/pinned.rs`);
   - `resolve_now()`'s omitted-`now` fallback now calls
     `pinned::now_ms()` instead of `SystemTime::now()` — under
     record/diff/gate this returns the pinned clock; in production it falls
     back to the real system clock, so runtime behavior is unchanged;
   - `own_pairs()`: replaced `canonical_index_str(k).unwrap()` in
     `sort_by_key` with the `Option<usize>` key itself (all keys in that vec
     are `Some`, so ordering is identical; removes the panic path gate
     flagged);
   - `cargo fmt` clean; two `// recorded-literal:` annotations on the
     `"Infinity"`/`"-Infinity"` ToNumber input spellings (input vocabulary,
     not hardcoded oracle output).
3. **cases.jsonl**: 1862 → **1863** cases. One extra input case was added via
   `record --inputs` (`{"fn":"getQuotaCooldown","args":[{"$bigint":"5"}]}`) so
   the gate's "error cases" check has a recorded failing case for the only
   throwing export path (`js_sub_num` BigInt mix → TypeError). NOTE: this
   case only persists if future `record` runs also pass `--inputs` with an
   equivalent file — plain `record` regenerates 1862 cases and the gate's
   error-case check will flag again. The extra-inputs file used was
   `/tmp/afix/extra-inputs.jsonl` (one line); recreate it if needed.
4. `rust-anything.json` was rewritten by `record` (prettier-expanded exports,
   `root` now the macOS absolute path — was a stale Windows path).

## Verification

- `rust-anything build rust/account-fallback` — ok (`account_fallback_rs.node` rebuilt).
- `rust-anything record rust/account-fallback --pin-clock --inputs <extra>` — 1863 cases, 255 threw, 0 dropped.
- `rust-anything diff rust/account-fallback` — **1863/1863 cases match** (was 1474/1862).
- `rust-anything gate rust/account-fallback` — all checks pass **except `size`**:
  - FAIL `size`: 2027 lines of Rust vs 156 lines of JS (13.0x > 3x). This is
    inherent and pre-existing: the recorded "original" is now the thin Rust
    adapter (`accountFallback.js` delegates via `callRust`), while `port.rs`
    legitimately contains the JS-semantics layer (ISO/legacy `Date.parse`,
    `ToNumber`, UTF-16 helpers, own-key ordering) that the old inline JS
    logic used to provide for free. Not fixable without extracting a shared
    js-semantics crate; flagged for orchestrator awareness.
  - All other gate checks pass: fmt, clippy, cargo test, unsafe, lockfile,
    ported, literals, runtime, spawns, error cases, panics, build,
    recording, coverage (226/236 lines, 95%), api, behavior (1863/1863),
    held-out (236 fresh + 436 perturbed inputs match).

## Remaining issues / notes for orchestrator

- **No irreducibly nondeterministic cases remain.** `--pin-clock` is kept in
  the crate config (`pinned.json`); future `diff`/`gate` runs pin automatically.
- The crate never reads `Math.random`, so only the clock pin mattered.
- `pinned.rs`'s `now_ms()` is only reached when the `now` arg is `undefined`;
  `index.cjs` always appends `Date.now()` (itself pinned under the harness),
  so both paths agree.
- Coverage misses (`accountFallback.js:17-20`, `index.cjs:56-57,85-87,100`)
  are error-restoration/marker-revival branches — pre-existing, unchanged.
- Re-recording requires `--pin-clock` (already persisted) **and** the extra
  `--inputs` file if the 1863rd case should be kept; otherwise diff still
  passes at 1862/1862 but gate's `error cases` check fails again.
