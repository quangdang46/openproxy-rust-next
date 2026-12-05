# cli-scripts — cli/scripts/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/scripts/` (3 files, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. All three are build-time Node scripts run via
npm lifecycle (`npm run build:*`), not runtime library code — top-level
side effects, child_process/fs IO, no exported function API.

| File | Purpose | Verdict |
|---|---|---|
| `build-cli.js` (part of 500 LOC) | bundles/builds the CLI package | js_only |
| `buildMitm.js` | builds MITM helper assets | js_only |
| `buildTrayArm64.js` | cross-builds tray binary | js_only |

Build scripts stay JS permanently — they run under Node at package
time, never inside the gateway runtime. (Same class as root `scripts/`.)
