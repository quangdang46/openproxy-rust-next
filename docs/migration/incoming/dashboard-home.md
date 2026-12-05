# dashboard-home — src/app/(dashboard)/dashboard/ (index page)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/(dashboard)/dashboard/page.js` (6 LOC, default-export async React server component, 0 exports) | n/a | n/a | n/a | n/a | not-applicable |

Notes: Unassigned gap unit picked up for fragment coverage. The whole unit
is `src/app/(dashboard)/dashboard/page.js:1-6`: an async server component
that awaits `getMachineId()` from `@/shared/utils/machine` and renders
`<EndpointPageClient machineId={machineId} />`. `rust-anything bridge`
refuses it (0 exports — only a default React component). The only logic is
a pass-through prop fetch for a client component; all real behavior lives
in `./endpoint/EndpointPageClient` (unit
`src/app/(dashboard)/dashboard/endpoint/`, a separate gap) and
`src/shared/utils/machine`. Frontend page — no portable backend logic, no
crate created, nothing to enable.
