# api-kiro-social-exchange — src/app/api/oauth/kiro/social-exchange/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/social-exchange/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `POST` is a Next.js route handler: `KiroService.exchangeSocialCode`
(OAuth network call to AWS SSO OIDC), `extractEmailFromJWT`, then
`createProviderConnection` DB write + `NextResponse`. Not bridgeable →
`js_only`. `exports: []`; port.rs holds `Err("js_only: POST stays in JS")`.
Gate: all checks pass except `recording`/`behavior` (expected — `record`
cannot import `next/server`). `enable` must NOT be run.
