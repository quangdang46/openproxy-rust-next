# pi-settings — src/app/api/cli-tools/pi-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/pi-settings/` (`GET`,`POST`,`DELETE` js_only) | n/a (Next.js route) | local | no (pending enable) | record impossible; gate fails only on `behavior` (no cases) | PARTIAL |

Notes: Next.js route handlers for `~/.pi/agent/models.json` / `~/.pi/models.json`: `child_process.exec` (`which/where pi`), `fs` IO, `resolveCliApiKey` (`../resolveApiKey.js`), `NextResponse`. Pure helpers (`has9RouterConfig`, `cap`, `withDefaults`, `resolveModelsJsonPath` partially) are module-private — not exports. All 3 exports `js_only`. `record` impossible: `next/server` unresolvable by plain Node (Next 16). Gate: all pass except `behavior`. Enable safe later.
