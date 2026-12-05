# tailscale — src/lib/tunnel/tailscale/{manager,tailscale,healthCheck}.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/tunnel/tailscale/` (all 21 exports js_only) | behavioral-spec (tunnel area) | local | no (pending enable) | n/a | PARTIAL |

Notes: every export is process/system IO — `exec`/`execSync`/`spawn`
tailscale CLI probes, `fs.existsSync`, `fetch`+`resolveDns`+`AbortSignal`
health probes, `setTimeout` loops, SQLite `getSettings`/`updateSettings`,
console output, mutable module-level `svc` state, `Date.now` cache TTLs,
`Math.random`/sudo password flows. All correctly js_only per
`rust-anything.json` (21 entries). `port.rs` keeps `unimplemented!` stubs.
`cases.jsonl` exists (recorded pre-classification). Crate `rust/tailscale`.
Distinct from `rust/tailscale-check` (see tailscale-check.md).
