# oauth-provider-action — src/app/api/oauth/[provider]/[action]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/[provider]/[action]/` (`GET`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 633-LOC dynamic OAuth route
(`src/app/api/oauth/[provider]/[action]/route.js`) — the largest
uncovered API unit in this batch. `GET` dispatches on `action`:
`authorize` (route.js:100-139; xiaomi-mimo ECDH keypair + callback
proxy special-case route.js:102-125, else `generateAuthData` with
meta-param passthrough and zed `nativeAppPort` derivation
route.js:129-137), `start-proxy` (141-182; trae/windsurf/zed/
xiaomi-mimo singletons, codex/xai port proxies, `register*Session`),
`poll-status` (184-218; per-provider session status with consume-on-done
semantics — xiaomi-mimo sessions deliberately survive for the later
/exchange call, route.js:200-209), `stop-proxy` (220-229), `ide-status`
(231-238; trae/windsurf `detectIdeInstalled`), `device-code`
(240-288; per-provider PKCE vs no-PKCE lists route.js:259-273,
kiro deviceOptions route.js:250-256), `lease-status` (290-306;
minimax-code/minimax-code-global `requestStatus` via
`open-sse/services/minimaxCodeLease.js`).

`POST` dispatches: `lease-connect` (327-361; mcode-lease connection
creation, idempotent per data-dir), `register-session` (363-375; zed
codeVerifier stays in body not URL), `exchange` (377-550; xiaomi-mimo
session-result path route.js:382-440, trae/windsurf raw-token path
444-472, raw-JWT `eyJ` detection + `extractCodexAccountInfo` +
directPayload fallback route.js:474-514, `exchangeTokens` +
`createProviderConnection` route.js:516-549), `poll` (552-617;
device-code polling with per-provider verifier/extraData rules and
kimi-coding→kimi provider remap route.js:586), `manual-code`
(619-626; xai-only via module-private `completeXaiManualCode`
route.js:49-86).

All exports js_only: Next.js params/request objects, DB writes via
`@/models`/`@/lib/localDb`, live OAuth `fetch` flows, local proxy
servers and in-process session singletons from
`@/lib/oauth/utils/server`, fs/env (`readDesktopPassToken`,
`resolveMcodeDataDir`). Embedded pure-ish data — the three no-PKCE
provider lists (route.js:259-273,517,560), `MCODE_LEASE_PROVIDERS`
(293,331), the xai manual-code helper — is module-private, not
exported; candidates for extraction into `src/lib/oauth/` units if ever
needed, not portable as-is.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node; import chain also pulls `open-sse` and `@/lib/oauth/utils/server`
(proxy/fs state). Scaffold not kept; no coverage faked. Orchestrator:
this is the dashboard OAuth control plane for ~15 providers — keep JS
permanently unless OAuth orchestration itself is reimplemented in Rust.
