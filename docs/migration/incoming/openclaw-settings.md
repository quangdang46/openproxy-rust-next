# openclaw-settings — src/app/api/cli-tools/openclaw-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/openclaw-settings/` (`GET`, `POST`, `DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: All three exports (route.js:79,138,238) are fs/child_process IO on `~/.openclaw/openclaw.json` + per-agent `models.json`: `which openclaw`, JSONC-tolerant reads, writes, `request.json()`. `DELETE` rewrites the user's real openclaw.json — never record. Private pure helpers `resolveAgentModel` (route.js:17) and `has9RouterConfig` (route.js:55) are unexported — stay JS. Record impossible (`next/server` unresolvable).
