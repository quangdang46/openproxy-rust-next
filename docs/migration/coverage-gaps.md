# Coverage gaps: js/9router units without a Rust port

Generated from `docs/migration/rust-anything-plan.json` (302 units) cross-checked
against `rust/*/rust-anything.json` (unit -> crate mapping), `rust/*/src/port.rs`
(stub vs implemented), `rust/PORT_MAP.md`, and `docs/migration/incoming/*.md`
(per-unit assessment fragments). No code was modified.

## Summary

| Category | Units |
|---|---:|
| Total plan units | 302 |
| Crate exists, `port.rs` implemented (incl. partial `js_only` stubs) | 63 |
| Assessed `js_only` (fragment exists, nothing portable) | 90 |
| **Gaps (no crate, or `js_only`-only crate with no assessment)** | **149** |

Notes:
- "Crate" column = `rust/<name>` directory if one exists for the unit, else `-`.
- Readiness/LOC/exports come from the plan unit record.
- `src/lib/tunnel/shared/` is the only gap whose crate exists (`rust/shared`) but has no incoming assessment fragment - it is `js_only`-only per its `rust-anything.json` and still needs an assessment fragment to be marked done.
- Shared infra crates `rust/js-bridge` and `rust/openai-types` are not unit ports and are excluded.
- `rust/muse-web-prompt` is an extra real port (of `open-sse/executors/muse-web/prompt.js`) on top of the scaffold crate `rust/muse-web`.
- Of the 63 implemented crates, only 4 are diff-verified per `rust/PORT_MAP.md` (`claude-to-kiro-request`, `openai-to-gemini-request`, `openai-to-kiro-request`, `openai-to-vertex`); the rest are scaffolded/in-progress ports whose parent plan units still appear as gaps above (e.g. `open-sse/translator/request/`).

## API routes (`src/app/api/**`, excl. cli-tools)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/app/api/mcp/[plugin]/sse/` | 30 | 1 | 100 | - |
| `src/app/api/v1/` | 1 | 0 | 100 | - |
| `src/app/api/v1/audio/speech/` | 14 | 2 | 99 | - |
| `src/app/api/v1/embeddings/` | 19 | 2 | 99 | - |
| `src/app/api/v1/images/generations/` | 14 | 2 | 99 | - |
| `src/app/api/v1/web/fetch/` | 19 | 2 | 99 | - |
| `src/app/api/oauth/commandcode/auto-import/` | 72 | 1 | 98 | - |
| `src/app/api/pxpipe/stats/` | 12 | 1 | 97 | - |
| `src/app/api/shutdown/` | 17 | 1 | 97 | - |
| `src/app/api/translator/load/` | 37 | 1 | 96 | - |
| `src/app/api/tunnel/disable/` | 16 | 1 | 96 | - |
| `src/app/api/tunnel/tailscale-disable/` | 16 | 1 | 96 | - |
| `src/app/api/tunnel/tailscale-enable/` | 16 | 1 | 96 | - |
| `src/app/api/usage/history/` | 11 | 1 | 96 | - |
| `src/app/api/usage/logs/` | 11 | 1 | 96 | - |
| `src/app/api/usage/request-logs/` | 12 | 1 | 96 | - |
| `src/app/api/version/update/` | 17 | 1 | 96 | - |
| `src/app/api/oauth/zed/auto-import/` | 37 | 1 | 95 | - |
| `src/app/api/translator/console-logs/` | 21 | 2 | 95 | - |
| `src/app/api/translator/save/` | 36 | 1 | 95 | - |
| `src/app/api/tunnel/status/` | 22 | 1 | 95 | - |
| `src/app/api/locale/` | 26 | 1 | 94 | - |
| `src/app/api/providers/kilo/free-models/` | 44 | 1 | 94 | - |
| `src/app/api/pxpipe/start/` | 24 | 1 | 94 | - |
| `src/app/api/tunnel/enable/` | 19 | 1 | 94 | - |
| `src/app/api/tunnel/tailscale-install/` | 61 | 1 | 94 | - |
| `src/app/api/usage/chart/` | 17 | 1 | 94 | - |
| `src/app/api/usage/providers/` | 37 | 1 | 94 | - |
| `src/app/api/usage/request-details/` | 65 | 1 | 93 | - |
| `src/app/api/usage/stats/` | 18 | 1 | 93 | - |
| `src/app/api/v1/chat/completions/` | 29 | 2 | 93 | - |
| `src/app/api/auth/saml/acs/` | 57 | 1 | 92 | - |
| `src/app/api/oauth/codex/import-token/` | 84 | 1 | 92 | - |
| `src/app/api/oauth/gitlab/pat/` | 53 | 1 | 92 | - |
| `src/app/api/providers/[id]/test-models/` | 57 | 1 | 92 | - |
| `src/app/api/usage/[connectionId]/claude-reset/` | 34 | 1 | 92 | - |
| `src/app/api/usage/[connectionId]/codex-reset-credits/` | 134 | 2 | 92 | - |
| `src/app/api/media-providers/tts/inworld/voices/` | 54 | 1 | 90 | - |
| `src/app/api/proxy-pools/` | 73 | 2 | 89 | - |
| `src/app/api/oauth/kiro/auto-import/` | 122 | 1 | 88 | - |
| `src/app/api/proxy-pools/[id]/` | 101 | 3 | 88 | - |
| `src/app/api/proxy-pools/cloudflare-deploy/` | 126 | 1 | 88 | - |
| `src/app/api/translator/translate/` | 75 | 1 | 88 | - |
| `src/app/api/auth/login/` | 97 | 1 | 87 | - |
| `src/app/api/providers/[id]/` | 159 | 3 | 87 | - |
| `src/app/api/usage/[connectionId]/` | 176 | 2 | 87 | - |
| `src/app/api/proxy-pools/deno-deploy/` | 153 | 1 | 86 | - |
| `src/app/api/combos/presets/` | 100 | 2 | 84 | - |
| `src/app/api/models/availability/` | 92 | 2 | 84 | - |
| `src/app/api/oauth/iflow/cookie/` | 122 | 1 | 84 | - |
| `src/app/api/headroom/proxy/[...path]/` | 91 | 0 | 83 | - |
| `src/app/api/translator/send/` | 81 | 1 | 83 | - |
| `src/app/api/settings/` | 101 | 2 | 81 | - |
| `src/app/api/pricing/` | 123 | 4 | 80 | - |
| `src/app/api/provider-nodes/validate/` | 191 | 1 | 78 | - |
| `src/app/api/oauth/[provider]/[action]/` | 584 | 2 | 70 | - |
| `src/app/api/providers/validate/` | 647 | 1 | 56 | - |

## CLI-tools routes (`src/app/api/cli-tools/**`)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/app/api/cli-tools/hermes-profiles/` | 15 | 1 | 96 | - |
| `src/app/api/cli-tools/codex-profiles/` | 105 | 3 | 83 | - |
| `src/app/api/cli-tools/smelt-settings/` | 123 | 3 | 80 | - |
| `src/app/api/cli-tools/droid-settings/` | 185 | 3 | 75 | - |
| `src/app/api/cli-tools/jcode-settings/` | 174 | 3 | 65 | - |
| `src/app/api/cli-tools/opencode-settings/` | 249 | 4 | 64 | - |
| `src/app/api/cli-tools/cowork-settings/` | 348 | 3 | 62 | - |
| `src/app/api/cli-tools/hermes-settings/` | 676 | 32 | 49 | - |

## App pages / dashboard UI (`src/app/**` non-API)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/app/(dashboard)/` | 4 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/` | 6 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/cli-tools/` | 65 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/console-log/` | 90 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/endpoint/components/` | 165 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/mitm/` | 108 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/quota/` | 10 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/skills/` | 104 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/usage/` | 68 | 0 | 100 | - |
| `src/app/callback/` | 135 | 0 | 100 | - |
| `src/app/dashboard/settings/pricing/` | 160 | 0 | 100 | - |
| `src/app/landing/` | 96 | 0 | 100 | - |
| `src/app/(dashboard)/dashboard/cli-tools/[toolId]/` | 204 | 0 | 99 | - |
| `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/` | 202 | 0 | 99 | - |
| `src/app/(dashboard)/dashboard/media-providers/web/` | 192 | 0 | 99 | - |
| `src/app/(dashboard)/dashboard/providers/new/` | 199 | 0 | 99 | - |
| `src/app/` | 88 | 0 | 98 | - |
| `src/app/login/` | 246 | 0 | 98 | - |
| `src/app/(dashboard)/dashboard/media-providers/[kind]/` | 266 | 0 | 97 | - |
| `src/app/(dashboard)/dashboard/pxpipe/` | 271 | 0 | 97 | - |
| `src/app/(dashboard)/dashboard/translator/` | 279 | 0 | 97 | - |
| `src/app/(dashboard)/dashboard/media-providers/combo/[id]/` | 383 | 0 | 94 | - |
| `src/app/landing/components/` | 653 | 0 | 88 | - |
| `src/app/(dashboard)/dashboard/basic-chat/` | 866 | 0 | 82 | - |
| `src/app/(dashboard)/dashboard/providers/` | 1011 | 2 | 79 | - |
| `src/app/(dashboard)/dashboard/token-saver/` | 1041 | 0 | 78 | - |
| `src/app/(dashboard)/dashboard/proxy-pools/` | 1129 | 0 | 76 | - |
| `src/app/(dashboard)/dashboard/combos/` | 1290 | 0 | 72 | - |
| `src/app/(dashboard)/dashboard/providers/components/` | 1440 | 0 | 68 | - |
| `src/app/(dashboard)/dashboard/endpoint/` | 1316 | 2 | 66 | - |
| `src/app/(dashboard)/dashboard/usage/components/` | 1525 | 4 | 66 | - |
| `src/app/(dashboard)/dashboard/profile/` | 1576 | 0 | 65 | - |
| `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/components/` | 1968 | 0 | 55 | - |
| `src/app/(dashboard)/dashboard/usage/components/ProviderLimits/` | 3019 | 28 | 4 | - |
| `src/app/(dashboard)/dashboard/cli-tools/components/` | 7972 | 8 | 0 | - |
| `src/app/(dashboard)/dashboard/providers/[id]/` | 4335 | 0 | 0 | - |

## `src/models/`

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/models/` | 38 | 0 | 100 | - |

## `src/lib/` subdirs

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/lib/qoder/` | 6 | 0 | 100 | - |
| `src/lib/tunnel/` | 51 | 0 | 100 | - |
| `src/lib/oauth/` | 216 | 11 | 89 | - |
| `src/lib/mcp/` | 163 | 0 | 84 | - |
| `src/lib/updater/` | 210 | 0 | 82 | - |
| `src/lib/tunnel/shared/` | 78 | 7 | 77 | `rust/shared` (js_only-only, unassessed) |
| `src/lib/pxpipe/` | 323 | 0 | 63 | - |
| `src/lib/db/adapters/` | 280 | 4 | 50 | - |
| `src/lib/db/repos/` | 1893 | 66 | 1 | - |

## Other `src/` (sse, mitm, shared, store, i18n, top-level files)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `src/shared/components/layouts/` | 140 | 0 | 99 | - |
| `src/instrumentation.js` | 12 | 1 | 94 | - |
| `src/proxy.js` | 69 | 0 | 86 | - |
| `src/store/` | 205 | 0 | 86 | - |
| `src/shared/hooks/` | 172 | 0 | 80 | - |
| `src/shared/services/` | 745 | 15 | 52 | - |
| `src/mitm/handlers/` | 781 | 0 | 46 | - |
| `src/sse/handlers/` | 1693 | 10 | 27 | - |
| `src/sse/services/` | 1461 | 46 | 24 | - |
| `src/shared/components/` | 8715 | 0 | 0 | - |

## `open-sse/` subdirs

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `open-sse/` | 68 | 0 | 100 | - |
| `open-sse/translator/schema/` | 153 | 0 | 89 | - |
| `open-sse/handlers/fetch/` | 328 | 1 | 78 | - |
| `open-sse/transformer/` | 471 | 3 | 72 | - |
| `open-sse/translator/formats/` | 1519 | 24 | 29 | - |
| `open-sse/shared/qoder/` | 1294 | 33 | 28 | - |
| `open-sse/translator/response/` | 2005 | 13 | 24 | - |
| `open-sse/shared/` | 1108 | 31 | 21 | - |
| `open-sse/handlers/` | 2121 | 18 | 13 | - |
| `open-sse/executors/` | 15701 | 92 | 0 | - |
| `open-sse/executors/chatgpt-web/` | 3239 | 38 | 0 | - |
| `open-sse/services/` | 6655 | 0 | 0 | - |
| `open-sse/translator/` | 1911 | 26 | 0 | - |
| `open-sse/translator/request/` | 3249 | 16 | 0 | - |
| `open-sse/utils/` | 5969 | 138 | 0 | - |

## `cli/` (launcher package)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `cli/scripts/` | 500 | 0 | 72 | - |
| `cli/hooks/` | 411 | 0 | 64 | - |
| `cli/src/cli/tray/` | 713 | 0 | 56 | - |
| `cli/cli.js` | 847 | 0 | 45 | - |
| `cli/src/cli/commands/` | 1257 | 0 | 13 | - |

## `gitbook/`

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `gitbook/app/` | 43 | 0 | 99 | - |
| `gitbook/app/[lang]/` | 21 | 0 | 99 | - |
| `gitbook/app/[lang]/[...slug]/` | 30 | 0 | 99 | - |
| `gitbook/utils/` | 200 | 0 | 95 | - |
| `gitbook/components/` | 358 | 0 | 91 | - |

## Root / misc (`public/`, `scripts/`, top-level files)

| Unit (`js/9router/...`) | LOC | Exports | Readiness | Crate |
|---|---:|---:|---:|---|
| `public/` | 21 | 0 | 100 | - |
| `custom-server.js` | 132 | 0 | 91 | - |
| `scripts/` | 692 | 0 | 39 | - |

## Assessed `js_only` units (DONE - not gaps)

These 90 units have a scaffold crate whose `rust-anything.json` marks every export
`js_only` (Next.js route handlers / IO-bound code that cannot cross the bridge) AND a
corresponding `docs/migration/incoming/<crate>.md` assessment fragment. Listed for
completeness; they require no port work, only module-status bookkeeping.

| Unit | Crate | LOC | Exports | Readiness |
|---|---|---:|---:|---:|
| `cli/src/cli/` | `cli-terminal-ui` | 111 | 0 | 82 |
| `cli/src/cli/menus/` | `cli-menus` | 2203 | 0 | 4 |
| `gitbook/lib/` | `gitbook-content` | 36 | 2 | 99 |
| `src/app/api/auth/logout/` | `auth-logout` | 11 | 1 | 96 |
| `src/app/api/auth/oidc/callback/` | `oidc-callback` | 76 | 1 | 91 |
| `src/app/api/auth/oidc/start/` | `api-auth-oidc-start` | 48 | 1 | 93 |
| `src/app/api/auth/reset-password/` | `reset-password` | 12 | 1 | 96 |
| `src/app/api/auth/saml/metadata/` | `metadata` | 23 | 1 | 99 |
| `src/app/api/auth/saml/start/` | `saml-start` | 28 | 1 | 94 |
| `src/app/api/cli-tools/` | `api-cli-tools` | 34 | 1 | 84 |
| `src/app/api/cli-tools/all-statuses/` | `api-cli-all-statuses` | 57 | 1 | 89 |
| `src/app/api/cli-tools/antigravity-mitm/alias/` | `api-antigravity-mitm-alias` | 46 | 2 | 90 |
| `src/app/api/cli-tools/claude-settings/` | `claude-settings` | 230 | 3 | 74 |
| `src/app/api/cli-tools/cline-settings/` | `cline-settings` | 118 | 3 | 79 |
| `src/app/api/cli-tools/codewhale-settings/` | `api-cli-tools-codewhale-settings` | 121 | 3 | 78 |
| `src/app/api/cli-tools/codex-settings/` | `codex-settings` | 194 | 3 | 75 |
| `src/app/api/cli-tools/copilot-settings/` | `copilot-settings` | 131 | 3 | 85 |
| `src/app/api/cli-tools/cowork-mcp-tools/` | `cowork-mcp-tools` | 98 | 1 | 93 |
| `src/app/api/cli-tools/crush-settings/` | `crush-settings` | 133 | 3 | 79 |
| `src/app/api/cli-tools/deepseek-tui-settings/` | `deepseek-tui-settings` | 142 | 3 | 84 |
| `src/app/api/cli-tools/devin-settings/` | `devin-settings` | 82 | 1 | 88 |
| `src/app/api/cli-tools/forge-settings/` | `api-forge-settings` | 121 | 3 | 78 |
| `src/app/api/cli-tools/grok-build-settings/` | `api-cli-tools-grok-build-settings` | 138 | 3 | 72 |
| `src/app/api/cli-tools/kilo-settings/` | `kilo-settings` | 117 | 3 | 80 |
| `src/app/api/cli-tools/openclaw-settings/` | `openclaw-settings` | 254 | 3 | 71 |
| `src/app/api/cli-tools/pi-settings/` | `pi-settings` | 183 | 3 | 76 |
| `src/app/api/combos/` | `api-combos` | 39 | 2 | 92 |
| `src/app/api/combos/[id]/` | `combos-id` | 66 | 3 | 85 |
| `src/app/api/headroom/extras/` | `headroom-extras` | 42 | 3 | 91 |
| `src/app/api/headroom/restart/` | `restart` | 32 | 1 | 93 |
| `src/app/api/headroom/start/` | `api-headroom-start` | 32 | 1 | 93 |
| `src/app/api/headroom/status/` | `headroom-status` | 16 | 1 | 95 |
| `src/app/api/headroom/stop/` | `headroom-stop` | 12 | 1 | 97 |
| `src/app/api/health/` | `api-health` | 12 | 2 | 96 |
| `src/app/api/init/` | `api-init` | 4 | 1 | 100 |
| `src/app/api/keys/` | `api-keys` | 36 | 2 | 92 |
| `src/app/api/keys/[id]/` | `api-keys-id` | 55 | 3 | 90 |
| `src/app/api/mcp/[plugin]/message/` | `api-mcp-plugin-message` | 17 | 1 | 95 |
| `src/app/api/media-providers/tts/voices/` | `tts-voices` | 16 | 1 | 96 |
| `src/app/api/models/` | `api-models` | 103 | 2 | 82 |
| `src/app/api/models/alias/` | `api-models-alias` | 43 | 3 | 91 |
| `src/app/api/models/custom/` | `models-custom` | 65 | 3 | 87 |
| `src/app/api/models/disabled/` | `api-models-disabled` | 46 | 3 | 91 |
| `src/app/api/oauth/codex/bulk-import/` | `api-oauth-codex-bulk-import` | 107 | 1 | 89 |
| `src/app/api/oauth/cursor/auto-import/` | `cursor-auto-import` | 233 | 1 | 85 |
| `src/app/api/oauth/cursor/import/` | `api-oauth-cursor-import` | 90 | 2 | 92 |
| `src/app/api/oauth/grok-cli/bulk-import/` | `grok-cli-bulk-import` | 103 | 1 | 92 |
| `src/app/api/oauth/kiro/api-key/` | `kiro-api-key` | 60 | 1 | 93 |
| `src/app/api/oauth/kiro/import-cli-proxy/` | `kiro-import-cli-proxy` | 37 | 1 | 100 |
| `src/app/api/oauth/kiro/import/` | `kiro-oauth-import` | 58 | 1 | 93 |
| `src/app/api/oauth/kiro/social-authorize/` | `social-authorize` | 38 | 1 | 96 |
| `src/app/api/oauth/kiro/social-exchange/` | `api-kiro-social-exchange` | 59 | 1 | 86 |
| `src/app/api/oauth/xiaomi-mimo/auto-import/` | `xiaomi-mimo-auto-import` | 125 | 1 | 86 |
| `src/app/api/oauth/xiaomi-mimo/login/start/` | `api-oauth-xiaomi-mimo-login-start` | 129 | 1 | 82 |
| `src/app/api/oauth/zed/import/` | `api-oauth-zed-import` | 73 | 1 | 88 |
| `src/app/api/provider-nodes/` | `provider-nodes` | 88 | 2 | 84 |
| `src/app/api/providers/` | `api-providers` | 185 | 2 | 86 |
| `src/app/api/providers/[id]/overrides/` | `provider-overrides` | 102 | 2 | 80 |
| `src/app/api/providers/client/` | `api-providers-client` | 111 | 1 | 77 |
| `src/app/api/providers/test-batch/` | `providers-test-batch` | 121 | 1 | 91 |
| `src/app/api/providers/web-login/` | `web-login` | 131 | 3 | 80 |
| `src/app/api/proxy-pools/netlify-deploy/` | `netlify-deploy` | 128 | 1 | 89 |
| `src/app/api/proxy-pools/vercel-deploy/` | `vercel-deploy` | 126 | 1 | 86 |
| `src/app/api/pxpipe/install/` | `api-pxpipe-install` | 18 | 1 | 95 |
| `src/app/api/pxpipe/logs/` | `api-pxpipe-logs` | 16 | 1 | 97 |
| `src/app/api/pxpipe/restart/` | `pxpipe-restart` | 14 | 1 | 96 |
| `src/app/api/pxpipe/stop/` | `api-pxpipe-stop` | 14 | 1 | 97 |
| `src/app/api/settings/database/` | `settings-database` | 45 | 2 | 91 |
| `src/app/api/settings/proxy-test/` | `proxy-test` | 20 | 1 | 95 |
| `src/app/api/tags/` | `tags-api` | 14 | 2 | 96 |
| `src/app/api/translator/console-logs/stream/` | `console-logs-stream` | 78 | 1 | 97 |
| `src/app/api/tunnel/tailscale-check/` | `tailscale-check` | 50 | 1 | 89 |
| `src/app/api/v1/api/chat/` | `api-v1-api-chat` | 30 | 2 | 92 |
| `src/app/api/v1/audio/transcriptions/` | `audio-transcriptions` | 16 | 2 | 100 |
| `src/app/api/v1/messages/` | `v1-messages` | 31 | 2 | 93 |
| `src/app/api/v1/models/` | `v1-models` | 641 | 3 | 49 |
| `src/app/api/v1/models/info/` | `models-info` | 96 | 2 | 84 |
| `src/app/api/v1/responses/` | `api-v1-responses` | 26 | 2 | 94 |
| `src/app/api/v1/responses/compact/` | `responses-compact` | 33 | 2 | 92 |
| `src/app/api/v1/search/` | `api-v1-search` | 19 | 2 | 99 |
| `src/app/api/v1/systemone/` | `v1-systemone` | 19 | 2 | 99 |
| `src/app/api/v1/videos/[id]/` | `video-status` | 15 | 2 | 99 |
| `src/app/api/v1/videos/edits/` | `api-v1-videos-edits` | 14 | 2 | 99 |
| `src/app/api/v1/videos/extensions/` | `videos-extensions` | 14 | 2 | 99 |
| `src/app/api/v1/videos/generations/` | `video-generations` | 14 | 2 | 99 |
| `src/app/api/v1beta/models/[...path]/` | `v1beta-models-path` | 505 | 2 | 69 |
| `src/dashboardGuard.js` | `dashboard-guard` | 252 | 3 | 71 |
| `src/lib/tunnel/cloudflare/` | `tunnel-cloudflare` | 573 | 19 | 63 |
| `src/lib/tunnel/tailscale/` | `tailscale` | 920 | 23 | 49 |
| `src/mitm/cert/` | `mitm-cert` | 414 | 0 | 77 |


---

## Post-assessment update (2026-12-04)

This document was generated before the latest wave of per-unit assessments
landed in `docs/migration/incoming/` and is now **stale**. There is no
`rust-anything` CLI command that regenerates it (`rust-anything map --write`
emits `rust/PORT_MAP.md`, a different artifact), so this note records the
delta manually.

Cross-checking the 149 gap units above against the `# <slug> — <unit path>`
headers of the current `docs/migration/incoming/*.md` fragments shows that
**102 of the 149 listed gaps now have an assessment fragment** (they should
move to "Assessed `js_only` units (DONE - not gaps)" or the implemented-crate
tables on regeneration). Notably `src/lib/tunnel/shared/` - flagged above as
the one gap whose crate existed but lacked a fragment - is now covered.

Gap units that now have an incoming fragment:

- `cli/cli.js`
- `cli/scripts/`
- `cli/src/cli/commands/`
- `cli/src/cli/tray/`
- `custom-server.js`
- `gitbook/app/`
- `gitbook/app/[lang]/`
- `gitbook/app/[lang]/[...slug]/`
- `gitbook/components/`
- `gitbook/utils/`
- `open-sse/`
- `open-sse/executors/`
- `open-sse/executors/chatgpt-web/`
- `open-sse/handlers/`
- `open-sse/handlers/fetch/`
- `open-sse/services/`
- `open-sse/shared/`
- `open-sse/shared/qoder/`
- `open-sse/transformer/`
- `open-sse/translator/`
- `open-sse/translator/formats/`
- `open-sse/translator/request/`
- `open-sse/translator/response/`
- `open-sse/translator/schema/`
- `open-sse/utils/`
- `public/`
- `scripts/`
- `src/app/api/auth/login/`
- `src/app/api/auth/saml/acs/`
- `src/app/api/cli-tools/codex-profiles/`
- `src/app/api/cli-tools/cowork-settings/`
- `src/app/api/cli-tools/droid-settings/`
- `src/app/api/cli-tools/hermes-profiles/`
- `src/app/api/cli-tools/jcode-settings/`
- `src/app/api/cli-tools/opencode-settings/`
- `src/app/api/cli-tools/smelt-settings/`
- `src/app/api/combos/presets/`
- `src/app/api/headroom/proxy/[...path]/`
- `src/app/api/locale/`
- `src/app/api/mcp/[plugin]/sse/`
- `src/app/api/media-providers/tts/inworld/voices/`
- `src/app/api/models/availability/`
- `src/app/api/oauth/[provider]/[action]/`
- `src/app/api/oauth/codex/import-token/`
- `src/app/api/oauth/commandcode/auto-import/`
- `src/app/api/oauth/gitlab/pat/`
- `src/app/api/oauth/iflow/cookie/`
- `src/app/api/oauth/kiro/auto-import/`
- `src/app/api/oauth/zed/auto-import/`
- `src/app/api/pricing/`
- `src/app/api/provider-nodes/validate/`
- `src/app/api/providers/[id]/`
- `src/app/api/providers/[id]/test-models/`
- `src/app/api/providers/kilo/free-models/`
- `src/app/api/providers/validate/`
- `src/app/api/proxy-pools/`
- `src/app/api/proxy-pools/[id]/`
- `src/app/api/proxy-pools/cloudflare-deploy/`
- `src/app/api/proxy-pools/deno-deploy/`
- `src/app/api/pxpipe/start/`
- `src/app/api/pxpipe/stats/`
- `src/app/api/settings/`
- `src/app/api/shutdown/`
- `src/app/api/translator/console-logs/`
- `src/app/api/translator/load/`
- `src/app/api/translator/save/`
- `src/app/api/translator/send/`
- `src/app/api/translator/translate/`
- `src/app/api/tunnel/disable/`
- `src/app/api/tunnel/enable/`
- `src/app/api/tunnel/status/`
- `src/app/api/tunnel/tailscale-disable/`
- `src/app/api/tunnel/tailscale-enable/`
- `src/app/api/tunnel/tailscale-install/`
- `src/app/api/usage/[connectionId]/`
- `src/app/api/usage/[connectionId]/claude-reset/`
- `src/app/api/usage/[connectionId]/codex-reset-credits/`
- `src/app/api/usage/chart/`
- `src/app/api/usage/history/`
- `src/app/api/usage/logs/`
- `src/app/api/usage/providers/`
- `src/app/api/usage/request-details/`
- `src/app/api/usage/request-logs/`
- `src/app/api/usage/stats/`
- `src/app/api/v1/`
- `src/app/api/v1/audio/speech/`
- `src/app/api/v1/chat/completions/`
- `src/app/api/v1/embeddings/`
- `src/app/api/v1/images/generations/`
- `src/app/api/v1/web/fetch/`
- `src/app/api/version/update/`
- `src/lib/db/adapters/`
- `src/lib/db/repos/`
- `src/lib/mcp/`
- `src/lib/pxpipe/`
- `src/lib/qoder/`
- `src/lib/tunnel/`
- `src/lib/tunnel/shared/`
- `src/lib/updater/`
- `src/models/`
- `src/proxy.js`
- `src/store/`

Remaining true gaps (no crate and no fragment): 47 units, dominated by
`src/app/(dashboard)/**` pages, `src/app/landing|login|callback/**`,
`src/instrumentation.js`, `src/lib/oauth/`, and `cli/hooks/`.

Other staleness in the figures above: `rust/` now contains 308 crates with
`rust-anything.json`, and `rust/PORT_MAP.md` (regenerated 2026-12-03) reports
**4 of 308 units** with a Rust port and passing diff - up from the
1-of-302 / 4-of-302 figures cited here and in `docs/migration/port-map.md`.
