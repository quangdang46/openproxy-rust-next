# usage-connection-id — src/app/api/usage/[connectionId]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/[connectionId]/` (`GET`, `refreshAndUpdateCredentials` — both js_only) | n/a (Next.js route + DB/executor IO) | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. No `next/server` import, but `record` fails at import:
side-effect `import "open-sse/index.js"` pulls `open-sse/shared/machineId.js`
→ `node-machine-id` has no `machineIdSync` export under plain Node
(`SyntaxError`). Even if importable, both exports are IO-bound:
`GET` does DB reads (`getProviderConnectionById`), proxy resolution,
executor refresh (`refreshAndUpdateCredentials` →
`executor.refreshCredentials`) and `getUsageForProvider` network calls,
then returns `Response.json`; `refreshAndUpdateCredentials` itself does
DB + token-refresh IO. Only module-private `isAuthExpiredMessage`
(`route.js:15-19`) and the `AUTH_EXPIRED_PATTERNS` const are pure.
Scaffold removed; no coverage faked.
