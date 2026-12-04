# usage-codex-reset-credits — src/app/api/usage/[connectionId]/codex-reset-credits/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/[connectionId]/codex-reset-credits/` (`GET`, `POST` — both js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 156-LOC route (`route.js`). `GET` (:88) lists Codex reset
credits; `POST` (:121) redeems one with a server-generated
`crypto.randomUUID()` `redeemRequestId` (:137 — anti-replay, comment
:136). Shared private helpers: `isAuthExpiredResult`/`isAuthExpiredError`
(:11-20, substring match against `AUTH_EXPIRED_PATTERNS` :9 — pure but
NOT exported → not bridge-recordable), `getResponseForConsumeResult`
(:22-48, builds `Response.json` → not JSON-bridgeable anyway),
`getCodexConnection`/`refreshCodexConnection` (:50-86, DB + proxy +
token refresh). All exports do DB reads, credential refresh
(`refreshAndUpdateCredentials` from parent route :7) and live upstream
calls (`getCodexRateLimitResetCredits`/`consumeCodexRateLimitResetCredit`
`open-sse/services/usage.js` :5). Verified unimportable under plain
Node (`Cannot find package 'open-sse'`). → js_only. Scaffold
`rust/usage-codex-reset-credits` exists unmodified. Keep JS.
