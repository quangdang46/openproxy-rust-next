# src-lib-pxpipe — src/lib/pxpipe/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/pxpipe/` (4 files, 0 exports at dir level) | behavioral-spec/02-api-behavior | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only; all four files are fs/process/dynamic-import IO.
The API routes that call them already have js_only crates
(`pxpipe-health`, `pxpipe-status`, `pxpipe-restart`, `pxpipe-start`,
`api-pxpipe-*`).

| File | Contents | Verdict |
|---|---|---|
| `events.js` (125) | `appendPxpipeEvent`, `readPxpxpipeEvents`→`readPxpipeEvents`, `getPxpipeStats` — append/read JSONL event log under DATA_DIR | js_only (fs) |
| `install.js` (123) | `PXPIPE_DIR`/`PXPIPE_PACKAGE` consts, `packageRoot`, `libraryEntry`, `findNpm`, `getInstallInfo`, `isInstalling`, `installPxpipe` — npm install orchestration | js_only (fs/child_process) |
| `loader.js` (70) | `getLoadedInfo`, `loadPxpipe` (dynamic `import()`), `unloadPxpipe`, `getTransform`, `selfTest` — module loading + mutable loaded-state | js_only |
| `service.js` (49) | `getPxpipeStatus`, `runHealthCheck` — service probes | js_only |

Nothing portable; the dir stays JS as the pxpipe service layer.
