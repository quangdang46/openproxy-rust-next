# claude-settings — src/app/api/cli-tools/claude-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/claude-settings/` (`GET`,`POST`,`DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: All 3 route handlers do fs/os.homedir/child_process (`which claude`)
plus `NextResponse` — IO-bound, `js_only` per ADR-0003. Private helpers
(`readSettings` JSONC strip, `writeClaudeJsonMcp` merge) are pure-ish but
unexported and only reachable through the IO handlers — left in JS.
Fixed generated-lib `unused_mut` clippy warnings by hand (lib.rs `let mut after`).
