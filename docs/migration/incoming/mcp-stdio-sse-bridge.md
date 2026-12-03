# mcp-stdio-sse-bridge — src/lib/mcp/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/mcp/stdioSseBridge.js` (7 exports, all js_only) | n/a | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. `bridge` scaffolded fine: auto-js_only'd `getOrSpawn`
(`process.env`), `unregisterSession`/`sendToChild`/`killAllBridges`
(void returns); I additionally marked `registerSession` (spawns child via
`getOrSpawn`, globalThis `Map` store) and `isRunning` (reads that store)
js_only — all need `child_process`/mutable module state. Only `findPlugin`
(`stdioSseBridge.js:105`) is pure (`LOCAL_STDIO_PLUGINS.find(p=>p.name===name)
|| null`), and I ported it — but `rust-anything record` cannot even import
the module: it is CJS and its top-level
`require("@/shared/constants/coworkPlugins")` (`stdioSseBridge.js:6`)
fails with `MODULE_NOT_FOUND` — the record ESM resolve hook does not cover
CJS `require` aliases. Scaffold removed; no coverage faked.

Orchestrator: infra gap, not a logic gap — CJS units using `require("@/…")`
cannot be recorded. Either teach the record loader CJS alias resolution
(or convert this file to ESM) and `findPlugin` becomes an easy port;
`smartFilterText`/`collapseRepeated`/`filterFrame` (`stdioSseBridge.js:17-103`)
are also pure but module-private.
