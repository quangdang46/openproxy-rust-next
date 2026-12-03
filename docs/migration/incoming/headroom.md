# headroom — src/lib/headroom/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/headroom/` (`isLoopbackHeadroomUrl` ported; 14 exports js_only) | behavioral-spec — headroom area (none found; closest: n/a) | local | no (pending enable) | diff 38/38, gate pass | RUST_PASS |

Notes: Windows re-verify: fingerprint refreshed via `record` + restored
curated cases.jsonl (38 kept). Removed the 14 js_only `unimplemented!`
stubs from port.rs and ran `rust-anything refresh` — lib.rs/index.cjs
now export only `isLoopbackHeadroomUrl` (js_only stay JS-side, matching
gemini-web convention). `detect.js`+`process.js`. Only `isLoopbackHeadroomUrl` is pure (WHATWG `new URL` + loopback host set); ported with the `url` crate + JS `ToString` coercion. Recorded 38 cases incl. 26 hand-written `--inputs` covering IPv4 oddities (`0x7f.1`, `0177.0.0.1`, `127.1`, trailing-dot `127.0.0.1.` → `127.0.0.1`), IPv6 `[::1]`, cannot-be-a-base `localhost:8787`, bad port, non-string coercions (array→join, object→`[object Object]`). js_only: `findHeadroomBinary`, `findPython310`, `probeProxyRunning`, `getHeadroomStatus`, `getInstalledHeadroomExtras`, `isPidAlive`, `getManagedPid`, `startHeadroomProxy`, `stopHeadroomProxy`, `restartHeadroomProxy`, `getHeadroomLogTail`, `installHeadroomExtras`, `uninstallHeadroomExtras`, `getInstallLogTail` — all need execSync/spawn/fetch/process.kill/fs/timers. Module-private consts `HEADROOM_COMPRESSION_EXTRAS`/`EXTRA_MARKERS` stay JS data. `record`/`diff`/`gate` all pass; `enable` is safe later (js_only exports keep JS wrappers).
