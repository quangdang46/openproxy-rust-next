# auth-login — src/app/api/auth/login/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/login/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 111-LOC route (`src/app/api/auth/login/route.js`). Sole export
`POST` (route.js:21) is a Next.js route handler doing: IP lockout via
`getClientIp`/`checkLock`/`recordFail`/`recordSuccess`
(`@/lib/auth/loginLimiter`, route.js:23-30,96-103), settings read via
`getSettings` (`@/lib/localDb`, route.js:33), tunnel-host check against
`settings.tunnelUrl`/`tailscaleUrl` (module-private `isTunnelRequest`,
route.js:14-19,36-38), SSO-mode gating via `isSamlConfigured`/
`isOidcConfigured` (route.js:43-51), `bcrypt.compare` password verify
(route.js:55) or `process.env.INITIAL_PASSWORD`/`"123456"` fallback
(route.js:58-59), and session issuance via `cookies()` +
`setDashboardAuthCookie` (`next/headers`, `@/lib/auth/dashboardSession`,
route.js:90-91). All exports are js_only — request/response objects,
DB, env, bcrypt, cookies; nothing pure is exported.

Security-relevant logic worth preserving verbatim if this route is ever
reimplemented: the `mustChangePassword` branch (route.js:62-88) deliberately
withholds the session JWT when the default password is still in use on a
non-local request (CVE-2026-56679 class, comment route.js:65-83), and the
429 lockout responses carry `retryAfter` + `RESET_HINT` (route.js:11-12,
26-29,99-102). Module-private `isTunnelRequest` is pure-ish but not
exported; `RESET_HINT`/`NO_STORE_HEADERS` are module consts.

Evidence: `import('next/server')` fails under plain Node —
`ERR_MODULE_NOT_FOUND` (Next 16 dropped the `next/server` export-map
entry); `@/` alias and `bcryptjs`/`next/headers` imports compound this.
Scaffold not kept; no coverage faked. Orchestrator: dashboard login is
inherently a Next.js+DB+env surface — recommend keeping JS permanently
unless the whole dashboard route layer moves.
