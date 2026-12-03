# api-forge-settings — src/app/api/cli-tools/forge-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/forge-settings/` (`GET`, `POST`, `DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Route handlers do fs I/O on `~/.forge/config.toml`, `os.platform`,
`child_process` (`which/where forge`), `confbox` TOML parse/stringify,
`resolveCliApiKey`, `NextResponse` — all js_only. The pure-looking helpers
(`has9RouterConfig`, `readConfig`) are module-private and only reachable
through the IO handlers; nothing bridgeable was exported. `exports: []`;
port.rs holds `Err("js_only: …")` stubs. Gate: all checks pass except
`recording`/`behavior` (expected). `enable` must NOT be run.
