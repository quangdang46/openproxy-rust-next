# oauth-provider-helpers — src/lib/oauth/providerHelpers.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/oauth/providerHelpers.js` (5 of 6 exports; `fetchKiroProfileArn` js_only) | behavioral-spec — oauth area | local | yes (already enabled) | diff 136/136 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md; `src-lib-oauth.md` already records coverage).
`fetchKiroProfileArn` stays js_only (live HTTPS fetch to AWS).
Converted real-API crate (`napi-compat` feature) — existing `.node`
still loads. Re-recorded 136 cases (88 threw — `validateXaiOAuthEndpoint`
URL-validation throws dominate), diff 136/136.
