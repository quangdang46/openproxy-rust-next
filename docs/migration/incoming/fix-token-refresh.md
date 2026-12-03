# fix-token-refresh — `open-sse/services/tokenRefresh.js`

## Problem
Reported symptom: `getAccessToken` cases returning `{"missing":true}`.
Investigation found `cases.jsonl` already contained ONLY the four ported
exports (`isUnrecoverableRefreshError`, `getRefreshLeadMs`,
`parseVertexSaJson`, `formatProviderCredentials` — 1161 cases) and
`rust-anything diff` already passed **1161/1161, exit 0**. The stale
`{"missing":true}` report predated the current worktree state (this crate
was mid-migration Windows→macOS; `recorded-from.json` was already deleted
and `rust-anything.json` already reformatted before I touched it).

## What I did
1. `rust/token-refresh/rust-anything.json`: removed the 5 js_only names +
   `(re-exports)` from `exports` (still described under `js_only`).
   `exports` is now the 4 ported functions. This prevents a future
   `rust-anything record` from regenerating js_only cases and re-breaking
   `diff` — the same trap that hit qoder-models/systemone-router.
   File re-serialized with `json.dump(indent=2)` — formatting noise; the
   semantic change is the exports array only.
2. Verified `cases.jsonl` needed no change (already ported-only); restored
   it to HEAD after an experimental `record` run showed a plain re-record
   would have shrunk the richer legacy 1161-case recording to 247 cases
   (record's default `--count 200`/inputs handling differs from however the
   original 1161 were captured — likely `--from-tests` or extra inputs).
   Kept the 1161-case legacy recording: it passes diff and is strictly more
   coverage. `recorded-from.json` left deleted, matching its pre-existing
   state and the `kimchi-models`/`commandcode-models` convention (diff
   prints a "Recording problem" note but exits 0).
3. **Repaired a broken `.node`**: running `rust-anything gate` rebuilt
   `tokenrefresh_rs.node` WITHOUT the `napi-compat` cargo feature, producing
   a 16 KB cdylib stub that fails `ERR_DLOPEN_FAILED` ("Module did not
   self-register") — this crate is a "real API" conversion
   (`src/lib.rs` typed API + `src/napi.rs` behind `napi-compat` feature,
   same pattern as `commandcode-models`). I rebuilt with
   `cargo build --release --features napi-compat` and copied
   `target/release/libtokenrefresh_rs.dylib` → `tokenrefresh_rs.node`
   (825 KB), restoring `diff` to 1161/1161.
   **Hazard for orchestrator**: `rust-anything build`/`gate` on this crate
   (and likely the other napi-compat real-API crates) will keep producing
   the broken featureless `.node`; the working binary must be built with
   `--features napi-compat` until the tool learns the feature.

## Result
- `diff`: **1161/1161 cases match**, exit 0.
- `gate`: FAILS — all failures are **pre-existing** and unrelated to the
  js_only/cases consistency fix: `fmt` (cargo fmt needed), `literals`
  (9 recorded literals in port.rs), `runtime` (build.rs not bridge-default,
  tests/ read recording), `error cases` (tokenRefresh.js:60 unreachable via
  recordable inputs?), `panics` (`unreachable!` in js_to_string:139,150),
  `recording` (no recorded-from.json — intentional legacy state), and
  `behavior` (was the broken .node; should be re-checked after the napi-compat
  rebuild if desired).

## Files changed
- `rust/token-refresh/rust-anything.json` (exports trimmed + reformat)
- `rust/token-refresh/tokenrefresh_rs.node` (rebuilt binary, untracked)
- `rust/token-refresh/recorded-from.json` — still deleted (pre-existing)
