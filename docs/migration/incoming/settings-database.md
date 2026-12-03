# settings-database — src/app/api/settings/database/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/settings/database/` (`GET`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: `GET` (route.js:14) gates on `x-9r-cli-token`/`x-9r-password` via `verifyDashboardPassword` then `exportDb()` full SQLite dump; `POST` (route.js:26, bridge already js_only) does `importDb()` write + `applyOutboundProxyEnv`. Both IO/auth-bound → js_only. Private `isCliRequest` (route.js:11) needs a Headers object — not portable. Record impossible (`next/server` unresolvable).
