# oauth-codex-import-token — src/app/api/oauth/codex/import-token/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/codex/import-token/` (`POST`) | n/a (Next.js route glue) | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. `bridge` scaffolded (1 export `POST`), but `record` fails
at import: `import { NextResponse } from "next/server"` →
`ERR_MODULE_NOT_FOUND …/node_modules/next/server` (same class of failure as
`api-locale`). The handler is also pure IO glue regardless: `request.json()`,
JWT base64 decode, `extractCodexAccountInfo`, `createProviderConnection`
(DB write), `NextResponse.json`. Scaffold removed; no coverage faked.
Stays JS permanently unless the Next route layer is replaced.
