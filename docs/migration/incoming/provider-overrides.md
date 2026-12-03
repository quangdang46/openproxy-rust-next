# provider-overrides — src/app/api/providers/[id]/overrides/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/[id]/overrides/` (`GET`,`PUT` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: GET/PUT read/write `providerOverrides` via getSettings/updateSettings (SQLite) and return NextResponse. The pure validator `normalizeOverride` (header allowlist, BLOCKED_HEADERS, MAX_HEADERS=20, MAX_HEADER_VALUE_LENGTH=8192, HEADER_NAME_RE) is module-internal — not exported, so it cannot be recorded/ported as a crate export. Candidate for a future pure-helper unit if the orchestrator wants it. Fixed generated lib.rs `unused_mut` clippy warnings.
