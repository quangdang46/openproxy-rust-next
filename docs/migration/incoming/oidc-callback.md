# oidc-callback — src/app/api/auth/oidc/callback/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/oidc/callback/` (`GET` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Next.js route handler: cookies() state/nonce/verifier, OIDC discovery + token exchange + JWKS verify fetches, setDashboardAuthCookie — all IO per ADR-0003. exports:[], GET js_only; gate fails only on empty recording. Do NOT enable.
