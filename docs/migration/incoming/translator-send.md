# translator-send — src/app/api/translator/send/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/send/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 94-LOC route (`route.js`). Sole export `POST` (:35) is a
translator-debug proxy: `getProviderConnections` (SQLite via
`@/lib/localDb.js` :1), `getExecutor(provider)` (`open-sse/index.js` :2),
`executor.execute` stream passthrough (:65-89), and a 401/403
credential-refresh + retry path via module-private
`persistRefreshedCredentials` (:4-33, DB writes via
`updateProviderConnection`). Verified unimportable under plain Node:
`Cannot find package '@/lib'` (the `@/*` alias is bundler-only) — the
bare `open-sse` specifier fails the same way. Everything is DB /
executor / fetch / Response IO → js_only; `persistRefreshedCredentials`
is not exported. Scaffold `rust/translator-send` exists unmodified.
Keep JS.
