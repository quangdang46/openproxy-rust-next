# translator-console-logs — src/app/api/translator/console-logs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/console-logs/` (`GET`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 24-LOC route
(`src/app/api/translator/console-logs/route.js`). `GET` (route.js:6)
returns `{success, logs}` from `getConsoleLogs()`;
`DELETE` (route.js:16) calls `clearConsoleLogs()` — both over
`@/lib/consoleLogBuffer`. Module top-level side effect:
`initConsoleLogCapture()` runs at import time (route.js:4), monkey-
patching console capture — mutable module state + import side effect,
disqualifying on its own.

Sibling `console-logs/stream/` is a separate unit already assessed
(`console-logs-stream.md`, BLOCKED). All exports js_only: in-process
log buffer state + Next request/response. Nothing portable.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
