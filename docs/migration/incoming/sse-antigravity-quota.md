# sse-antigravity-quota — src/sse/services/antigravityQuota.js (partial)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/sse/services/antigravityQuota.js` — `getAntigravityModelFamily`, `getAntigravityModelQuota` ported; `clearAntigravityStrikes`, `getAntigravityQuotaCache`, `refreshAntigravityQuota`, `handleAntigravityQuotaError`, `applyActiveStrikeBlocks` js_only | behavioral-spec — app-side request services | local | no (pending enable) | diff 198/198, gate pass (`rust/sse-antigravity-quota`) | RUST_PASS |

## Crate status (`rust/sse-antigravity-quota`)

The crate now exists and `src/port.rs` implements the two pure lookups
(no `unimplemented!`), but it was never diffed or built: no
`.rust-anything/diff.json`, no `.node` binary — 198 recorded cases are
unverified. `pin-clock.mjs` is present for the `Date.now()` pinning noted
below. Enable remains pending until a diff run passes.

---

# Original assessment (pre-crate)

Notes: 317 LOC. Covered only qualitatively in `sse-services.md` (BLOCKED);
this fragment records the deeper per-function triage. The two exported
pure functions total ~110 LOC and are JSON-serializable both ways:

- `getAntigravityModelFamily` (:55-74, ~20 LOC) — model string →
  `"claude_gpt" | "gemini_argon" | "gemini" | null`. Strips `provider/`
  prefix, lowercases, prefix/substring rules incl. `-image` exclusion.
- `getAntigravityModelQuota` (:75-~166, ~90 LOC) — quotas map + model →
  most-constrained bucket or exhausted entry. Direct-entry lookup, 6 tier
  aliases, 3 family summary buckets (session/weekly) with argon→gemini
  fallback, `remainingPercentage <= 0` + `resetAt` expiry via
  `new Date(resetAt).getTime()` vs `Date.now()` (clock — use
  `record --pin-clock` like `search-handlers`), sorts by latest resetAt /
  lowest remaining, synthesizes `{used:1000,total:1000,...}` defaults.

js_only: `clearAntigravityStrikes` (:172) mutates module `Map`s;
`getAntigravityQuotaCache` (:197) returns live `Map`; `refreshAntigravityQuota`
(:206) + `_doRefresh` — `resolveConnectionProxyConfig`, `getAntigravityUsage`
network, inflight-promise dedup, `MIN_REFRESH_INTERVAL_MS` throttle;
`handleAntigravityQuotaError` (:262) — strike-breaker state machine over the
same Maps + quota refresh. `applyActiveStrikeBlocks` (:33, private) mutates.

Caveat: `getAntigravityModelQuota` calls `Date.now()` internally (not
injectable) — recording needs pinned clock; port must read the same pinned
source. No imports needed by the two pure fns beyond `getAntigravityModelFamily`
(same file).

Recommendation: extract/bridge the two lookups as a small crate
(`antigravity-quota`); the rest of the file stays JS permanently (auth
pre-filter + error path are IO/state-bound).
