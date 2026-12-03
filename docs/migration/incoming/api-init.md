# api-init — src/app/api/init/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/init/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Sole export `GET` is a Next.js route handler returning
`new Response("Initialized", {status:200})` — Response not bridgeable →
`js_only` per ADR-0003 / auth-status convention. `exports: []`; port.rs
holds a compiling `Err("js_only: …")` stub. Gate passes every check
except `recording`/`behavior` (impossible with zero portable exports).
`enable` must NOT be run — nothing to switch on.
