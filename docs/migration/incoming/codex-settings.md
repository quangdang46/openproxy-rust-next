# codex-settings — src/app/api/cli-tools/codex-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/codex-settings/` (`GET`,`POST`,`DELETE` js_only) | n/a (Next.js route) | local | no (pending enable) | record impossible; gate fails only on `behavior` (no cases) | PARTIAL |

Notes: Next.js route handlers for `~/.codex/config.toml` + `auth.json`: `child_process.exec` (`which/where codex`), `fs` IO, `confbox` TOML parse/stringify, `NextResponse`. Pure helpers (`setNestedSection`, `deleteNestedSection`, `has9RouterConfig`, `parsedToWritable`) are module-private — not exports, so nothing portable. All 3 exports `js_only`. `record` impossible: `next/server` unresolvable by plain Node (Next 16). Gate: all pass except `behavior`; fixed a generated-lib.rs `unused_mut` clippy warning by hand. Enable safe later.
