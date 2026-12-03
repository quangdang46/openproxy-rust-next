# api-keys — src/app/api/keys/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/keys/` (`GET`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: Both exports are Next.js route handlers (route.js:8,19): `GET` awaits `getApiKeys()` (SQLite read of API keys — recording would also pull real secrets through the handler) and `POST` does `request.json()` + `getConsistentMachineId()` + `createApiKey()` DB write. All IO/Response-bound → js_only. No pure helpers in file. Crate builds clean; record impossible (`next/server` unresolvable).
