# reset-password — src/app/api/auth/reset-password/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/reset-password/` (`POST` — 0 ported, 1 js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases, diff n/a, gate fail (recording+behavior only) | js_only |

Notes: `POST` (route.js:6) awaits `updateSettings({ password: null })` — a
SQLite write via `@/lib/localDb` — and returns `NextResponse.json`. Purely
IO-bound; no portable surface. Crate `rust/reset-password` scaffolded, all
gate checks pass except `recording`/`behavior`, which cannot pass with zero
recordable cases (same structural limit as other all-js_only route crates).
Do NOT `enable` — the .node stub returns Err; the JS original must stay.
