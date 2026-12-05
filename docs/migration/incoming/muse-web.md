# muse-web — open-sse/executors/muse-web/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/muse-web/` (`fillInputScript`, `attachFileScript`, `fetchAsBase64Script`, `parseCookiePairs`, `cookieHeaderOf`, `missingSessionCookies`, `toMuseCookies`) | behavioral-spec/04-core-engine | local | yes | diff 281/281, gate pass; crate converted to real API (7 typed fns over `&Value`/`String`, script builders embed JSON payloads, cookie helpers pure) with `napi-compat` bridge; 281/281 recorded cases replayed, 4 unit tests | RUST_PASS |

Notes: re-recorded (stale hash); 281 cases, 18 threw. Script/cookie helpers —
`enable`-safe for these exports.
