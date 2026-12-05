# usage-claude-reset — src/app/api/usage/[connectionId]/claude-reset/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/[connectionId]/claude-reset/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 40-LOC route (`route.js`). Sole export `POST` (:10) spends one
irreversible Claude "limit reset" grant: `params.connectionId` →
`getProviderConnectionById` (SQLite :4), provider/authType gate
(:17-19), `resolveConnectionProxyConfig` (`@/lib/network/connectionProxy`
:6), `refreshAndUpdateCredentials` re-imported from the parent
`usage/[connectionId]/route.js` (:7 — already assessed BLOCKED, see
`usage-connection-id.md`), then `consumeClaudeResetGrant`
(`open-sse/services/usage.js` :5 — live upstream call). Side-effect
import `"open-sse/index.js"` (:2) patches `globalThis.fetch`. Verified
unimportable under plain Node (`Cannot find package 'open-sse'`).
Response/DB/network IO → js_only; zero portable exports. Scaffold
`rust/usage-claude-reset` exists unmodified. Keep JS.
