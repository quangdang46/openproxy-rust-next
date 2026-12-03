# oauth-services — src/lib/oauth/services/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/oauth/services/` (`buildKimchiAuthUrl`, `validateOAuthEndpoint`, `decodeIdTokenEmail` ported; `generateState`, `getResolvedSession`, `discoverEndpoints` + all 13 service classes js_only) | behavioral-spec (oauth; no dedicated spec file) | local | no (pending enable) | diff 220/220 (messages compared), gate pass | PARTIAL |

Notes: 220 recorded cases (144 generated + 76 hand `--inputs`: real JWTs for
`decodeIdTokenEmail`, x.ai host edge cases for `validateOAuthEndpoint`,
URLSearchParams-encoding cases for `buildKimchiAuthUrl`). js_only: `generateState`
(crypto.randomBytes CSPRNG — same rule as claude-cloaking), `getResolvedSession`
(module `sessions` Map owned by JS-only KimchiService), `discoverEndpoints`
(fetch + module cache). All classes stay JS — methods are async fetch/open/
spinner flows; pure class methods (`buildAuthUrl`, `buildSocialLoginUrl`,
`extractEmailFromJWT`, cursor `validateImportToken`/`extractUserInfo`,
`QoderService.parseExpiry`) are unreachable because the bridge keeps whole
classes JS. Duplicates of `providerHelpers` ports (`validateXaiOAuthEndpoint`,
`decodeXaiIdTokenEmail`) — kept for parity with this unit's own exports.
`KIMCHI_CONFIG.webAppUrl` inlined as `https://app.kimchi.dev`
(`open-sse/providers/registry/kimchi.js:43`).
