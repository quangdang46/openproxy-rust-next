# cli-hooks — cli/hooks/ (package `9router`, bridged as unit `hooks/` under root js/9router/cli)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/hooks/` (`summarizeNpmError` ported; `ensureSqliteRuntime`, `getRuntimeDir`, `getRuntimeNodeModules`, `runNpmInstall`, `ensureTrayRuntime`, `buildEnvWithRuntime`, `ensureArm64TrayBin` js_only) | n/a (CLI runtime warm-up hooks) | local | no (pending enable) | diff 211/211 + held-out 12 fresh/50 perturbed, gate pass | RUST_PASS |

Notes: Windows re-verify: diff 211/211, gate all-pass (recording was NOT
stale). Only `summarizeNpmError` (sqliteRuntime.js:85) is portable — pure
stderr→summary string mapping; ported with JS regex/trim/split/UTF-16-slice
semantics. All other exports are fs/child_process/network/env/console IO and
stay js_only. postinstall.js has no exports. IMPORTANT: `record` fails for
unit id `cli/hooks/` under root `js/9router` ("nothing to record") — the
`9router` package's units must be bridged with root `js/9router/cli` and unit
`hooks/`; crate rust-anything.json reflects that.
