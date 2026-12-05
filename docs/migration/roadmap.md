# Migration Roadmap

Ordered phases for porting the 9Router backend to Rust. Per `GOAL.md`,
request translation and SSE/streaming are prioritized for thoroughness
early, before complex routing.

| Phase | Module | Status |
|-------|--------|--------|
| 0 | Contracts (request/response schemas) | In Progress |
| 1 | Config & Storage | In Progress |
| 2 | Provider Registry | Pending |
| 3 | Authentication | Pending |
| 4 | Request Translation | In Progress |
| 5 | Streaming / SSE | In Progress |
| 6 | Routing Engine | Pending |
| 7 | Fallback | Pending |
| 8 | Usage / Quota | Pending |
| 9 | Dashboard API | Pending |
| 10 | OAuth Providers | Pending |

Status values: `Pending` → `In Progress` → `RUST_PASS`.

Progress (2026-12-06): 105 module rows in `module-status.md` are `RUST_PASS`;
151/335 `rust/*` crates expose a real typed API with the JS-semantics
scaffold behind `napi-compat`. Phase values above reflect migrated
*sub-modules*; full-phase `RUST_PASS` requires the remaining units plus
OpenProxy runtime integration (GOAL.md directive 2).

See also `rust-anything-plan.md` — the machine-generated unit map
(302 units, port order, readiness scores) produced by
`rust-anything analyze --whole-app`.
