# copilot-settings — src/app/api/cli-tools/copilot-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/copilot-settings/` (`GET`,`POST`,`DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Route handlers do fs I/O on VS Code `chatLanguageModels.json`
(os.homedir/platform/APPDATA paths) + `resolveCliApiKey` + `NextResponse` —
`js_only` per ADR-0003. Private `has9RouterConfig`/`get9RouterEntry` are pure
array scans but unexported and only used inside IO handlers — stay JS.
Depends on unit `src/app/api/cli-tools/` (`resolveApiKey.js`).
