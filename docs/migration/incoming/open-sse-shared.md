# open-sse-shared — open-sse/shared/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/` (7 files, 31 exports) | behavioral-spec — shared area | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment. 6 of 7 files have crates; `machineId.js`
is uncovered and is IO-bound.

| File | Crate | Status |
|---|---|---|
| `awsCredentials.js` | `rust/aws-credentials` | ported |
| `clineAuth.js` | `rust/cline-auth` | ported |
| `clineEnvelope.js` | `rust/cline-envelope` | ported; crate converted to real API (`unwrap_cline_envelope(&Value,&Value) -> Value`, V8-exact `ToPropertyKey` via js-bridge, `quirks-data.json` opt-in snapshot kept) with `napi-compat` bridge; 298/338 recorded cases replayed (40 marker cases skipped), 3 unit tests |
| `commandCodeHeaders.js` | `rust/commandcode-headers` | ported |
| `mimoAccount.js` | `rust/mimo-account` | ported |
| `zedAuth.js` | `rust/zed-auth` | ported |
| `machineId.js` | — | js_only (IO/env) |

`machineId.js` (16+ lines): sole export `getConsistentMachineId(salt)`
(line 16) wraps `node-machine-id`'s `machineIdSync` + `node:crypto` —
host fingerprinting and env/OS IO. Cannot cross the bridge; stays JS
permanently (a Rust port would read a different machine-id source and
break parity by design).
