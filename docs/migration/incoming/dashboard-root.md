# dashboard-root — src/app/(dashboard)/ (route-group layout)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/(dashboard)/layout.js` (4 LOC, default-export React server component, 0 exports) | n/a | n/a | n/a | n/a | not-applicable |

Notes: Unassigned gap unit picked up for fragment coverage. The whole unit
is `src/app/(dashboard)/layout.js:1-4`, a Next.js route-group layout that
returns `<DashboardLayout>{children}</DashboardLayout>` from
`@/shared/components`. `rust-anything bridge` refuses it (0 exports — only
a default React component). It is frontend/UI glue with no backend business
logic; per AGENTS.md frontend/dashboard code is out of scope for the Rust
port. No crate created; nothing to enable. Orchestrator: unit can be
considered done for migration purposes (same disposition as `public/`).
