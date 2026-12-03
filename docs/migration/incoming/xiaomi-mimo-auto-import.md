# xiaomi-mimo-auto-import — src/app/api/oauth/xiaomi-mimo/auto-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/xiaomi-mimo/auto-import/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: Sole export `GET` (route.js:52) probes candidate auth.json paths via `fs.access`/`readFile`, reads Desktop passToken via `readDesktopPassToken` (open-sse cookie-store IO), returns `NextResponse.json`. Private `getCandidatePaths` (route.js:33) is env-dependent (os.homedir/process.platform/APPDATA) — not pure. All js_only. Record impossible (`next/server` unresolvable; also fs/env-bound).
