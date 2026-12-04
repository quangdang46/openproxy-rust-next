# translator-load — src/app/api/translator/load/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/load/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 45-LOC route (`src/app/api/translator/load/route.js`). Sole
export `GET` (route.js:5) reads `?file=` from the request URL, enforces
a hard allowlist of 8 translator-debug filenames
(`allowedFiles`, route.js:15-24 — path-traversal guard), resolves under
`path.join(process.cwd(), "logs", "translator")` (route.js:30-31),
`fs.existsSync`/`readFileSync` (route.js:34-38), returns
`{success, content}` or 400/404/500 JSON. fs + `process.cwd()` +
request URL — js_only. The allowlist is pure data embedded in the
handler, not exported.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: dev-debug
file viewer — keep JS.
