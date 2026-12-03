# api-cli-tools-codewhale-settings — src/app/api/cli-tools/codewhale-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/codewhale-settings/` (`GET`,`POST`,`DELETE` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: fs (`~/.codewhale/config.toml`), child_process (`which/where codewhale`), confbox parseTOML/stringifyTOML, resolveCliApiKey, NextResponse. All IO; nothing portable.
