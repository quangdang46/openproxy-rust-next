# api-settings — src/app/api/settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/settings/` (`GET`, `PATCH`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 118-LOC route (`src/app/api/settings/route.js`); the
`database/`, `proxy-test/`, `require-login/` subdirs are separate
units (already assessed). Route exports `dynamic="force-dynamic"` /
`revalidate=0` (route.js:7-8) and `PROTECTED_SETTING_KEYS =
["password","mitmSudoEncrypted"]` (route.js:15) — mass-assignment
protection (CWE-915).

`GET` (route.js:17) returns settings minus `password`/
`oidcClientSecret`, adds derived `oidcConfigured`,
`enableRequestLogs`/`enableTranslator` from env
(`ENABLE_REQUEST_LOGS`/`ENABLE_TRANSLATOR`, route.js:23-24) and
`hasPassword`, with `Cache-Control: no-store`
(`SETTINGS_RESPONSE_HEADERS`, route.js:10-12).

`PATCH` (route.js:38) strips protected keys (route.js:43), handles
password change: requires `currentPassword` verified via
`bcrypt.compare` against stored hash — first-time set allows empty or
literal `"123456"` (route.js:51-65) — then `bcrypt.genSalt(10)` +
`bcrypt.hash` (route.js:67-68); drops empty `oidcClientSecret`
(route.js:73-77); `updateSettings` (route.js:79); side effects:
`applyOutboundProxyEnv` when proxy keys change (route.js:82-88),
`resetComboRotation` when combo strategy keys change (route.js:91-97),
dynamic `import("@/shared/services/quotaAutoPing")` →
`configureQuotaAutoPing` when auto-ping keys change (route.js:99-109).

DB + bcrypt + env mutation + module-state side effects + Next
request/response — js_only. Security-sensitive: this is the
settings-write surface; the protected-keys strip and password-change
verification must be preserved verbatim if ever reimplemented.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS —
core dashboard settings surface.
