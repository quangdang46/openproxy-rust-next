# cli-utils — src/cli/utils/ (cli/src/cli/utils/*.js)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/utils/` (`comboModelId`, `showBox`, `showMenu`, `showTable`, `showStatus`, `showHeader`, `truncate`, `maskKey`, `formatDate`, `formatNumber`, `formatBytes`, `getRelativeTime`, `getPidFilePath`) | behavioral-spec (cli) | local | no (pending enable) | diff 2056/2056, gate pass | RUST_PASS |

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
