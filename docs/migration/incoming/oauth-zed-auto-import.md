# oauth-zed-auto-import — src/app/api/oauth/zed/auto-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/zed/auto-import/` (`GET`) | n/a (Next.js route glue) | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. `bridge` scaffolded (1 export `GET`), `record` fails at
import on `next/server` (`ERR_MODULE_NOT_FOUND`). Handler is a thin wrapper
over `readZedIdeCredentials()` (OS keyring/keychain + kv_store IO) returning
`NextResponse.json` — unportable on both counts. Scaffold removed.
