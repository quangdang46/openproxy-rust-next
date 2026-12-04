# cli-utils — src/cli/utils/ (cli/src/cli/utils/*.js)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/utils/` (`comboModelId`, `showBox`, `showMenu`, `showTable`, `showStatus`, `showHeader`, `truncate`, `maskKey`, `formatDate`, `formatNumber`, `formatBytes`, `getRelativeTime`, `getPidFilePath`) | behavioral-spec (cli) | local | yes | diff 2056/2056, gate pass | RUST_PASS |

Notes: re-recorded twice on this machine — original cases were ~3y stale
(wall-clock `getRelativeTime`) and recorded on macOS/POSIX+UTC. Record run
with `TZ=UTC`; `rust-anything.json` unit/file paths fixed to
`cli/src/cli/utils/`. Port fixes: `js_repeat(NaN)`→`""`; `showTable` rewritten
to take `rows: Value` (JS `.length`/`.map` semantics, TypeErrors);
`maskKey` returns UTF-16 units (lone surrogates via wire tag 4);
`toFixed(-0)`→`"0.00"`; V8 legacy `Date.parse` fallback narrowed to
trailing `[-, ]N` month form (other legacy forms UNKNOWN); `path.join` now
platform-aware (`cfg!(windows)` → `\`). js_only: prompt/select/confirm/
pause/selectMenu (readline/TTY), clipboard/endpoint/input/modelSelector
(IO), launcherProcess IO helpers.

Enable notes: wired via `cli/src/rust.js` `loadRust("cli-utils")` (resolves
`<repo>/rust/cli-utils` in dev, `cli/vendor/rust/cli-utils` in the tarball —
`cli/scripts/vendor-rust.js` already lists the crate). Delegating files:
`cli/src/cli/utils/format.js` (truncate, maskKey, formatDate, formatNumber,
formatBytes, getRelativeTime), `comboModelId.js`, `display.js` (showBox,
showMenu, showTable, showStatus, showHeader; `clearScreen` stays JS),
`launcherProcess.js` (`getPidFilePath` only — all other helpers are
fs/process/net IO and stay JS). `connect.js` keeps its own local `maskKey`
(distinct `****` short-key contract, exported via `__test__`). Verified:
`loadRust("cli-utils")` loads `cli_utils.node`; vitest `tui-combo-model-id`
(2/2), `cli-connect` (30/30) pass. `cli-launcher-process` 26/27 — the one
failure (`processMatchesExe` exe-name probe) is a pure-JS `tasklist` path
unrelated to the port and times out (~2s) under vitest on this machine;
passes standalone.
