# grok-cli-bulk-import — src/app/api/oauth/grok-cli/bulk-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/grok-cli/bulk-import/` (`POST` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Next.js route handler: request.json() + per-account createProviderConnection DB writes + Date.now() expiresIn — all IO per ADR-0003. Pure per-account normalization (snake/camel fields, id/access-token email decode via oauth-provider-helpers which is already RUST_PASS) is embedded in POST and not separately exported, so nothing portable crosses the bridge. exports:[], POST in js_only; gate fails only on empty recording (inherent for 0-export units, same as auth-status/api-health precedents). Do NOT enable.
