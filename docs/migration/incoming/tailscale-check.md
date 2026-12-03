# tailscale-check — src/app/api/tunnel/tailscale-check/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-check/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `GET` probes the OS: `child_process` (`which brew`, tailscaled status,
`pgrep`), `os.platform`, `@/lib/tunnel`, `@/mitm/manager` password store +
`NextResponse` — entirely IO-bound, `js_only` per ADR-0003. Module-level
`EXTENDED_PATH` embeds `process.env.PATH` at load — env-bound regardless.
