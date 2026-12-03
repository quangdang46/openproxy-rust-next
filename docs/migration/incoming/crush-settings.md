# crush-settings — src/app/api/cli-tools/crush-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/crush-settings/` (`GET`, `POST`, `DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: All three exports (route.js:55,79,134) are fs/child_process/env IO: `which`/`where crush` via exec, read/write `~/.config/crush/crush.json` (XDG_CONFIG_HOME), `resolveCliApiKey`, `request.json()`. `DELETE` mutates the user's real crush.json — must never be recorded. Private `has9RouterConfig` (route.js:44) is pure but unexported — stays JS. Record impossible (`next/server` unresolvable).
