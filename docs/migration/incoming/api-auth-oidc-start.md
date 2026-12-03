# api-auth-oidc-start — src/app/api/auth/oidc/start/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/oidc/start/` (`GET` js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: Single GET: getOidcRuntimeConfig (env/db), fetchOidcDiscovery (network), createOidcState/Nonce/PkcePair, next/headers cookies, secure-cookie check, redirects. All IO; nothing portable.
