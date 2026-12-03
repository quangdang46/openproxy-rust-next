# api-oauth-codex-bulk-import — src/app/api/oauth/codex/bulk-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/codex/bulk-import/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `POST` — request.json + serial `createProviderConnection`
DB writes + JWT backfill via `extractCodexAccountInfo`. All IO-bound, js_only.
Gate fails only on the non-empty-recording check; nothing portable exists.
