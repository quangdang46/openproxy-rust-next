# api-oauth-cursor-import — src/app/api/oauth/cursor/import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/cursor/import/` (`POST`, `GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `POST` (`route.js:13`) — `request.json()`, `CursorService.validateImportToken`
/`extractUserInfo`, `createProviderConnection` DB write, `NextResponse.json`.
`GET` (`route.js:77`) — `CursorService.getTokenStorageInstructions()` wrapped
in `NextResponse.json`. Both are framework IO → js_only. The pure-ish core
(`validateImportToken` format checks, `extractUserInfo` JWT decode,
`getTokenStorageInstructions` text) lives in
`src/lib/oauth/services/cursor.js` — a different plan unit
(`src/lib/oauth/`), not this one. `exports: []`; Err stubs keep bindings
compiling. Gate fails only on `recording`/`behavior` (0 portable exports).
