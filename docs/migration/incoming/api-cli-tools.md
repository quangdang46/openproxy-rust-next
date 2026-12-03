# api-cli-tools — src/app/api/cli-tools/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/` (`resolveCliApiKey` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Unit = `resolveApiKey.js` only (the many `cli-tools/<tool>-settings/`
subdirs are separate plan units owned by other agents). Sole export
`resolveCliApiKey` (`resolveApiKey.js:25`) is async and falls back to
`getApiKeys()` — a SQLite read of the apiKeys table — when the caller sends
no usable key. DB IO cannot cross the bridge → js_only. `exports: []`;
Err stub keeps bindings compiling. Gate fails only on
`recording`/`behavior` (0 portable exports).
