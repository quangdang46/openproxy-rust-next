# lib-auth — src/lib/auth/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/auth/` (`isOidcConfigured`, `buildOidcAuthorizationUrl`, `pickOidcDisplayName`, `pickOidcEmail`, `formatX509Certificate`, `isSamlConfigured`, `pickSamlEmail`, `pickSamlDisplayName`) | behavioral-spec | local | no (pending enable) | diff 503/503, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 503 cases, 30 threw. Recorder added regex
traps for `formatX509Certificate`. Pure helpers — `enable`-safe.
