# usage-services — open-sse/services/usage/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/usage/` (14 exports: parseWeeklyQuotaSummary, parseClaudeResetGrants, parseGlmQuotaResponse, parseGrokCliBilling, probeFrameHeader, decodeGrokCreditsFrame, formatKimiUsageError, U, toFiniteNumber, normalizeCloudCodeProjectId, formatZedPlanLabel, parseZedUsageLimit, isZedTokenBillingModelRequestsLimit, parseZedAuthenticatedUserUsage) | behavioral-spec — usage area | local | no (pending enable) | record 685 cases, diff 685/685, gate pass | RUST_PASS |

Notes: Re-recorded on Windows (original recording stale — CRLF checkout).
Exports trimmed 45→14 pure parsers/formatters; the other 31 network-fetch
exports (getXUsage family, fetchWithTimeout, etc.) are `js_only` — they do
HTTP and stay in JS. port.rs ~2300 lines with JS-semantics helpers
(UTF-16 units, markers, truthiness). No mismatches remain.
