# Migration Roadmap

Ordered phases for porting the 9Router backend to Rust. Per `GOAL.md`,
request translation and SSE/streaming are prioritized for thoroughness
early, before complex routing.

| Phase | Module | Status |
|-------|--------|--------|
| 0 | Contracts (request/response schemas) | Pending |
| 1 | Config & Storage | Pending |
| 2 | Provider Registry | Pending |
| 3 | Authentication | Pending |
| 4 | Request Translation | Pending |
| 5 | Streaming / SSE | Pending |
| 6 | Routing Engine | Pending |
| 7 | Fallback | Pending |
| 8 | Usage / Quota | Pending |
| 9 | Dashboard API | Pending |
| 10 | OAuth Providers | Pending |

Status values: `Pending` → `In Progress` → `RUST_PASS`.

See also `rust-anything-plan.md` — the machine-generated unit map
(302 units, port order, readiness scores) produced by
`rust-anything analyze --whole-app`.
