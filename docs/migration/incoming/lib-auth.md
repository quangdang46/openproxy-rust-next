# lib-auth — src/lib/auth/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/auth/` (`isOidcConfigured`, `buildOidcAuthorizationUrl`, `pickOidcDisplayName`, `pickOidcEmail`, `formatX509Certificate`, `isSamlConfigured`, `pickSamlEmail`, `pickSamlDisplayName`) | behavioral-spec (none specific; auth module) | local | no (pending enable) | diff 503/503, gate pass | PARTIAL |

Notes: 8 pure helpers ported (503 recorded cases). 19 exports js_only: JWT sign/verify (jose), bcrypt password check, SAML instance/metadata (@node-saml), OIDC discovery/token exchange/JWKS verify (fetch+jose), settings DB reads, cookie-store mutation, `process.env` readers, loginLimiter module-state Map, trustedPeer env check, crypto random helpers. Port includes prototype-aware `v[key]` lookup (`"x".sub` → `String.prototype.sub` `$function` marker) and exact V8 error strings. `enable` is safe only together with the js_only JS wrappers.
