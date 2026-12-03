# api-saml-acs — src/app/api/auth/saml/acs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/saml/acs/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 57-LOC route
(`src/app/api/auth/saml/acs/route.js`). Single export `POST`
(route.js:14): `getSettings()` DB read, `getSamlBaseUrl(request,
settings)`, login-limiter `checkLock`/`recordFail`/`recordSuccess`
with `getClientIp(request)`, `next/headers` `cookies()` for
`saml_state`, `request.formData()` SAMLResponse parsing,
`isSamlConfigured`/`validateSamlResponse`/`pickSamlEmail`/
`pickSamlDisplayName` from `@/lib/auth/saml.js`,
`setDashboardAuthCookie`, and `NextResponse.redirect` to
`/login?error=...` or `/dashboard` — all framework/session IO,
js_only; nothing pure is exported.

The pure SAML helpers live in `src/lib/auth/saml.js` — a different
plan surface, not this unit.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server` (also
imports `next/headers`). Scaffold crate removed; no coverage faked.
Orchestrator: auth flow glue; keep JS.
