# api-cli-tools-grok-build-settings — src/app/api/cli-tools/grok-build-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/grok-build-settings/` (`GET`, `POST`, `DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: All three handlers do fs I/O on `~/.grok/config.toml`, `which`/`exec`
probes and `resolveCliApiKey`. normalizeContextWindow/normalizeSubagentModels
are module-internal (not exports) — no portable surface; all js_only. Gate
fails only on the non-empty-recording check.
