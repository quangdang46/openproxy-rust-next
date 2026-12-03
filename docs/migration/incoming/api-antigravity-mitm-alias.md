# api-antigravity-mitm-alias — src/app/api/cli-tools/antigravity-mitm/alias/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/antigravity-mitm/alias/` (`GET`, `PUT` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Route handlers: `GET` reads MITM aliases via `@/models
getMitmAlias`; `PUT` validates `getMitmStatus().dnsStatus`, filters empty
mappings, then `setMitmAliasAll` (DB) + `writeAliasForTool` (fs cache) +
`NextResponse`. Not bridgeable → all `js_only`. `exports: []`; port.rs
holds `Err("js_only: …")` stubs. Gate: all checks pass except
`recording`/`behavior` (expected). `enable` must NOT be run.
