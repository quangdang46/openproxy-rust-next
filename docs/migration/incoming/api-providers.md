# api-providers — src/app/api/providers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/` (`GET`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: `GET` (route.js:51) does `getProviderConnections`/`getProviderNodes` DB reads; `POST` (route.js:84) does `request.json()` + `createProviderConnection` DB write + proxy-pool validation. Private `normalizeProxyConfig` (route.js:15) is pure but unexported and only reachable through the IO handler — stays JS (same convention as copilot-settings). Record impossible (`next/server` unresolvable).
