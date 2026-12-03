# headroom-status — src/app/api/headroom/status/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/status/` (`GET` js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases; gate 16 pass / FAIL recording+behavior (empty cases) | BLOCKED |

Notes: GET does getSettings + getHeadroomStatus (HTTP probe to headroom URL) + getManagedPid + NextResponse — IO stays JS. Note: `src/lib/headroom/` itself is covered by the separate `headroom` crate (another unit). Gate fails only on empty recording — inherent. `enable` no-op — safe.
