# debug-log — open-sse/utils/debugLog.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/debugLog.js` (sole export `dbg` js_only) | behavioral-spec (open-sse utils) | local | no (pending enable) | n/a | PARTIAL |

Notes: `dbg` is a console side effect (`console.log`) gated on NODE_ENV module
state — correctly js_only per `rust-anything.json`. `port.rs` keeps the
stub; `cases.jsonl` exists (1 case recorded before classification). Crate
`rust/debug-log`.
