# mcp-plugin-sse — src/app/api/mcp/[plugin]/sse/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/mcp/[plugin]/sse/` (`GET`) | n/a (Next.js route + streams) | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. `bridge` scaffolded (1 export `GET`), `record` fails at
import: the route imports `@/lib/mcp/stdioSseBridge`, whose CJS
`require("@/shared/constants/coworkPlugins")` is unresolvable in plain
Node (`MODULE_NOT_FOUND`) — same infra gap as `mcp-stdio-sse-bridge`.
The handler is also stream/process bound (`ReadableStream`,
`registerSession`/`unregisterSession` child-process bridge). Scaffold
removed; stays JS.
