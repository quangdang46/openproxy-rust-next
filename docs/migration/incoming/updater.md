# updater — src/lib/updater/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/updater/` (no exports — CJS side-effect script) | behavioral-spec/01-cli-behavior | local | n/a (never wired — spawned detached process) | n/a | BLOCKED |

Notes: `rust-anything bridge` refuses: "unit exports no functions". The file is
a standalone detached updater process (spawns `npm i -g`, tiny HTTP status
server on :20129, fs status/log files, timers, process.exit) — zero exported
function API, all side effects at module load. Nothing portable exists; keep in
JS permanently unless the updater is redesigned behind a function API.
