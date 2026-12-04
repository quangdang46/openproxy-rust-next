# lib-auth — src/lib/auth/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/auth/` (`isOidcConfigured`, `buildOidcAuthorizationUrl`, `pickOidcDisplayName`, `pickOidcEmail`, `formatX509Certificate`, `isSamlConfigured`, `pickSamlEmail`, `pickSamlDisplayName`) | behavioral-spec | local | yes | diff 503/503, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 503 cases, 30 threw. Recorder added regex
traps for `formatX509Certificate`. Pure helpers — `enable`-safe.

Enable notes: `src/lib/auth/oidc.js` and `src/lib/auth/saml.js` import the
crate via `import rustLibAuth from "../../../rust-runtime/lib-auth.js"`
(default import — CJS shim) and delegate the 8 portable helpers listed
above. IO/network/crypto exports (`fetchOidcDiscovery`, `exchangeOidcCode`,
`probeOidcClientSecret`, `verifyOidcIdToken`, `getOidcRuntimeConfig`,
`createSamlInstance`, `generateSamlMetadata`, `getSamlRuntimeConfig`,
dashboard-session/login-limiter helpers in `dashboardSession.js` /
`loginLimiter.js`) stay JS. Dead `createRequire` leftovers removed.
Verified: `rust-runtime/lib-auth.js` loads `lib_auth.node`; vitest
`unit/saml.test.js` + `auth/saml.test.js` pass.
