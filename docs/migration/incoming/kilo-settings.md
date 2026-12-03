# kilo-settings — src/app/api/cli-tools/kilo-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/kilo-settings/` (`GET`,`POST`,`DELETE` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: All 3 exports are IO-bound Next.js route handlers (`which kilo`/`where kilo` via child_process, `~/.local/share/kilo/auth.json` + VS Code `settings.json` via fs/promises, `request.json()`, NextResponse). Internal helpers `checkInstalled`/`readJson`/`has9RouterConfig` are module-private — not exported, nothing portable. Crate is a js_only marker; `enable` is a safe no-op (exports list is empty).
