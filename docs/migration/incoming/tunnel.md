# tunnel — src/lib/tunnel/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/tunnel/index.js` (0 own exports — pure re-export barrel) | n/a | n/a | n/a | n/a | not-applicable |

Notes: Agent-05. The entire 53-line file re-exports symbols from
`./cloudflare/*`, `./tailscale/*`, `./shared/*` — `rust-anything bridge`
refuses it ("exports no functions"). No crate created; nothing to port.
Orchestrator: the real logic lives in the `src/lib/tunnel/cloudflare/`,
`src/lib/tunnel/shared/`, `src/lib/tunnel/tailscale/` sub-units (separate
plan units — check other agents' assignments for coverage).
