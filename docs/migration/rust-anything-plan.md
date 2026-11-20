# Rust migration plan: 9router (TypeScript/JavaScript)

4 packages, 1116 source files (164895 lines), 472 test files, 0 UI files, grouped into 302 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 212 | 83 | 6 | 1 |

> 170 files had parse errors; their units are marked partial.

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/lib/db/migrations/` | 21 | 82 | 93 | 0 | napi-rs | String offsets and slicing (2); Insertion-ordered maps and object keys (1) |
| 2 | `src/app/api/v1beta/models/` | 56 | 79 | 100 | 1 | napi-rs | Insertion-ordered maps and object keys (2); Async and promises (2); Exceptions (1) |
| 3 | `src/app/api/media-providers/tts/minimax/voices/` | 95 | 79 | 95 | 1 | napi-rs | Async and promises (4); Insertion-ordered maps and object keys (1); Exceptions (2) |
| 4 | `src/app/api/v1/messages/count_tokens/` | 81 | 77 | 100 | 1 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1); JSON round-trips (2) |
| 5 | `src/app/api/oauth/commandcode/auto-import/` | 72 | 76 | 98 | 1 | napi-rs | Async and promises (3); Exceptions (3); JSON round-trips (1) |
| 6 | `src/app/api/v1/models/[...model]/` | 71 | 74 | 100 | 2 | napi-rs | Async and promises (8); Exceptions (1) |
| 7 | `open-sse/handlers/embeddingProviders/` | 217 | 74 | 98 | 1 | napi-rs | Insertion-ordered maps and object keys (1); Class inheritance (1); Exceptions (1) |
| 8 | `src/app/api/cli-tools/cowork-mcp-tools/` | 98 | 74 | 93 | 1 | napi-rs | Async and promises (10); Exceptions (4); JSON round-trips (4) |
| 9 | `src/lib/modelCatalog/` | 244 | 74 | 82 | 2 | napi-rs | Insertion-ordered maps and object keys (10); Async and promises (10); Exceptions (3) |
| 10 | `src/app/api/auth/status/` | 66 | 73 | 99 | 1 | napi-rs | Async and promises (4); Exceptions (1) |

### `src/lib/db/migrations/`

21 lines in 2 files, wave 0, priority 82, readiness 93, bridge **napi-rs**.

- Import cycle with src/lib/db/repos/, src/lib/db/adapters/, src/lib/db/, src/lib/db/helpers/: port them together.
- String offsets and slicing x2: `src/lib/db/migrations/001-initial.js:10`, `src/lib/db/migrations/001-initial.js:11`
- Insertion-ordered maps and object keys x1: `src/lib/db/migrations/001-initial.js:9`

### `src/app/api/v1beta/models/`

56 lines in 1 files, wave 0, priority 79, readiness 100, bridge **napi-rs**.

- 1 imports use aliases or virtual modules and were not followed.
- Leaf: imports no other unit.
- 1 test files import it directly.
- Insertion-ordered maps and object keys x2: `src/app/api/v1beta/models/route.js:23`, `src/app/api/v1beta/models/route.js:38`
- Async and promises x2: `src/app/api/v1beta/models/route.js:6`, `src/app/api/v1beta/models/route.js:20`
- Exceptions x1: `src/app/api/v1beta/models/route.js:21`

### `src/app/api/media-providers/tts/minimax/voices/`

95 lines in 1 files, wave 0, priority 79, readiness 95, bridge **napi-rs**.

- 1 npm dependencies not in the crate table: check them by hand.
- 1 imports use aliases or virtual modules and were not followed.
- Leaf: imports no other unit.
- 1 test files import it directly.
- Async and promises x4: `src/app/api/media-providers/tts/minimax/voices/route.js:65`, `src/app/api/media-providers/tts/minimax/voices/route.js:72`, `src/app/api/media-providers/tts/minimax/voices/route.js:78`
- Insertion-ordered maps and object keys x1: `src/app/api/media-providers/tts/minimax/voices/route.js:48`
- Exceptions x2: `src/app/api/media-providers/tts/minimax/voices/route.js:66`, `src/app/api/media-providers/tts/minimax/voices/route.js:90`
- JSON round-trips x2: `src/app/api/media-providers/tts/minimax/voices/route.js:84`, `src/app/api/media-providers/tts/minimax/voices/route.js:90`

### `src/app/api/v1/messages/count_tokens/`

81 lines in 1 files, wave 0, priority 77, readiness 100, bridge **napi-rs**.

- Leaf: imports no other unit.
- 1 test files import it directly.
- Async and promises x3: `src/app/api/v1/messages/count_tokens/route.js:10`, `src/app/api/v1/messages/count_tokens/route.js:75`, `src/app/api/v1/messages/count_tokens/route.js:78`
- Insertion-ordered maps and object keys x1: `src/app/api/v1/messages/count_tokens/route.js:24`
- JSON round-trips x2: `src/app/api/v1/messages/count_tokens/route.js:80`, `src/app/api/v1/messages/count_tokens/route.js:88`
- Exceptions x1: `src/app/api/v1/messages/count_tokens/route.js:77`

### `src/app/api/oauth/commandcode/auto-import/`

72 lines in 1 files, wave 0, priority 76, readiness 98, bridge **napi-rs**.

- 1 npm dependencies not in the crate table: check them by hand.
- Leaf: imports no other unit.
- 1 test files import it directly.
- Async and promises x3: `src/app/api/oauth/commandcode/auto-import/route.js:24`, `src/app/api/oauth/commandcode/auto-import/route.js:31`, `src/app/api/oauth/commandcode/auto-import/route.js:46`
- Exceptions x3: `src/app/api/oauth/commandcode/auto-import/route.js:25`, `src/app/api/oauth/commandcode/auto-import/route.js:30`, `src/app/api/oauth/commandcode/auto-import/route.js:48`
- JSON round-trips x1: `src/app/api/oauth/commandcode/auto-import/route.js:49`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. 9router-app (`.`, node, 7 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `public/` | ready | 21 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/` | caution | 4 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/` | caution | 6 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/cli-tools/` | caution | 65 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/console-log/` | caution | 90 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/endpoint/components/` | caution | 165 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/mitm/` | caution | 108 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/quota/` | caution | 10 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/skills/` | caution | 104 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/usage/` | caution | 68 | 100 | napi-rs | - |
| 0 | `src/app/api/init/` | ready | 4 | 100 | napi-rs | Async and promises (1) |
| 0 | `src/app/api/mcp/[plugin]/sse/` | ready | 30 | 100 | napi-rs | Async and promises (2) |
| 0 | `src/app/api/oauth/kiro/import-cli-proxy/` | ready | 37 | 100 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/v1/audio/transcriptions/` | ready | 16 | 100 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/messages/count_tokens/` | ready | 81 | 100 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/v1beta/models/` | ready | 56 | 100 | napi-rs | Insertion-ordered maps and object keys (2); Async and promises (2) |
| 0 | `src/app/callback/` | caution | 135 | 100 | napi-rs | - |
| 0 | `src/app/dashboard/settings/pricing/` | caution | 160 | 100 | napi-rs | - |
| 0 | `src/app/landing/` | caution | 96 | 100 | napi-rs | - |
| 0 | `src/models/` | ready | 38 | 100 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/cli-tools/[toolId]/` | caution | 204 | 99 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/` | caution | 202 | 99 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/media-providers/web/` | caution | 192 | 99 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/providers/new/` | caution | 199 | 99 | napi-rs | - |
| 0 | `src/app/api/auth/saml/metadata/` | ready | 23 | 99 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/auth/status/` | ready | 66 | 99 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/v1/audio/speech/` | ready | 14 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/embeddings/` | ready | 19 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/images/generations/` | ready | 14 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/search/` | ready | 19 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/systemone/` | ready | 19 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/videos/[id]/` | ready | 15 | 99 | napi-rs | Async and promises (4) |
| 0 | `src/app/api/v1/videos/edits/` | ready | 14 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/videos/extensions/` | ready | 14 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/videos/generations/` | ready | 14 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/app/api/v1/web/fetch/` | ready | 19 | 99 | napi-rs | Async and promises (3) |
| 0 | `src/shared/components/layouts/` | caution | 140 | 99 | napi-rs | - |
| 0 | `src/app/` | caution | 88 | 98 | napi-rs | - |
| 0 | `src/app/api/oauth/commandcode/auto-import/` | ready | 72 | 98 | napi-rs | Async and promises (3); Exceptions (3) |
| 0 | `src/app/login/` | caution | 246 | 98 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/media-providers/[kind]/` | caution | 266 | 97 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/pxpipe/` | caution | 271 | 97 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/translator/` | caution | 279 | 97 | napi-rs | - |
| 0 | `src/app/api/headroom/stop/` | ready | 12 | 97 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/oauth/xiaomi-mimo/login/status/` | ready | 40 | 97 | napi-rs | Async and promises (1) |
| 0 | `src/app/api/pxpipe/logs/` | ready | 16 | 97 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/pxpipe/stats/` | ready | 12 | 97 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/pxpipe/stop/` | ready | 14 | 97 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/shutdown/` | ready | 17 | 97 | napi-rs | Async and promises (1) |
| 0 | `src/app/api/translator/console-logs/stream/` | ready | 78 | 97 | napi-rs | Async and promises (1); Exceptions (4) |
| 0 | `src/app/api/auth/logout/` | ready | 11 | 96 | napi-rs | Async and promises (2) |
| 0 | `src/app/api/auth/reset-password/` | ready | 12 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/health/` | ready | 12 | 96 | napi-rs | Async and promises (2) |
| 0 | `src/app/api/media-providers/tts/voices/` | ready | 16 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/oauth/kiro/social-authorize/` | ready | 38 | 96 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/pxpipe/health/` | ready | 13 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/pxpipe/restart/` | ready | 14 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/pxpipe/status/` | ready | 19 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/settings/require-login/` | ready | 14 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/tags/` | ready | 14 | 96 | napi-rs | Async and promises (2); JSON round-trips (1) |
| 0 | `src/app/api/translator/load/` | ready | 37 | 96 | napi-rs | Async and promises (1); Exceptions (1) |
| 0 | `src/app/api/tunnel/disable/` | ready | 16 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/tunnel/tailscale-disable/` | ready | 16 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/tunnel/tailscale-enable/` | ready | 16 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/usage/history/` | ready | 11 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/usage/logs/` | ready | 11 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/usage/request-logs/` | ready | 12 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/version/` | ready | 54 | 96 | napi-rs | Async and promises (5); Exceptions (1) |
| 0 | `src/app/api/version/shutdown/` | ready | 11 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/version/update/` | ready | 17 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/headroom/status/` | ready | 16 | 95 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/mcp/[plugin]/message/` | ready | 17 | 95 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/media-providers/tts/minimax/voices/` | ready | 95 | 95 | napi-rs | Async and promises (4); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/oauth/zed/auto-import/` | ready | 37 | 95 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/pxpipe/install/` | ready | 18 | 95 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/settings/proxy-test/` | ready | 20 | 95 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/translator/console-logs/` | ready | 21 | 95 | napi-rs | Async and promises (2); Exceptions (2) |
| 0 | `src/app/api/translator/save/` | ready | 36 | 95 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/tunnel/status/` | ready | 22 | 95 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/(dashboard)/dashboard/media-providers/combo/[id]/` | caution | 383 | 94 | napi-rs | - |
| 0 | `src/app/api/auth/saml/start/` | ready | 28 | 94 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/locale/` | ready | 26 | 94 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/providers/kilo/free-models/` | ready | 44 | 94 | napi-rs | Async and promises (3); Exceptions (2) |
| 0 | `src/app/api/pxpipe/start/` | ready | 24 | 94 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/tunnel/enable/` | ready | 19 | 94 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/tunnel/tailscale-install/` | ready | 61 | 94 | napi-rs | Async and promises (5); Exceptions (4) |
| 0 | `src/app/api/usage/chart/` | ready | 17 | 94 | napi-rs | Async and promises (2); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/usage/providers/` | ready | 37 | 94 | napi-rs | Async and promises (3); Exceptions (1) |
| 0 | `src/app/api/v1/responses/` | ready | 26 | 94 | napi-rs | Async and promises (6) |
| 0 | `src/instrumentation.js` | ready | 12 | 94 | napi-rs | Async and promises (5) |
| 0 | `src/app/api/auth/oidc/start/` | ready | 48 | 93 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/cli-tools/cowork-mcp-tools/` | ready | 98 | 93 | napi-rs | Async and promises (10); Exceptions (4) |
| 0 | `src/app/api/headroom/restart/` | ready | 32 | 93 | napi-rs | Async and promises (3); Exceptions (2) |
| 0 | `src/app/api/headroom/start/` | ready | 32 | 93 | napi-rs | Async and promises (3); Exceptions (2) |
| 0 | `src/app/api/oauth/kiro/api-key/` | ready | 60 | 93 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/oauth/kiro/import/` | ready | 58 | 93 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/api/usage/request-details/` | ready | 65 | 93 | napi-rs | Async and promises (2); Number semantics (2) |
| 0 | `src/app/api/usage/stats/` | ready | 18 | 93 | napi-rs | Async and promises (2); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/usage/stream/` | ready | 70 | 93 | napi-rs | Async and promises (8); Exceptions (3) |
| 0 | `src/app/api/v1/audio/voices/` | ready | 68 | 93 | napi-rs | Async and promises (5); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/v1/chat/completions/` | ready | 29 | 93 | napi-rs | Async and promises (6) |
| 0 | `src/app/api/v1/messages/` | ready | 31 | 93 | napi-rs | Async and promises (6) |
| 0 | `src/lib/db/migrations/` | ready | 21 | 93 | napi-rs | String offsets and slicing (2); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/auth/saml/acs/` | ready | 57 | 92 | napi-rs | Async and promises (6); Exceptions (1) |
| 0 | `src/app/api/combos/` | ready | 39 | 92 | napi-rs | Async and promises (6); Exceptions (2) |
| 0 | `src/app/api/keys/` | ready | 36 | 92 | napi-rs | Async and promises (6); Exceptions (2) |
| 0 | `src/app/api/oauth/codex/import-token/` | ready | 84 | 92 | napi-rs | Async and promises (3); Exceptions (2) |
| 0 | `src/app/api/oauth/cursor/import/` | ready | 90 | 92 | napi-rs | Async and promises (5); Exceptions (1) |
| 0 | `src/app/api/oauth/gitlab/pat/` | ready | 53 | 92 | napi-rs | Async and promises (6); Exceptions (2) |
| 0 | `src/app/api/oauth/grok-cli/bulk-import/` | ready | 103 | 92 | napi-rs | Async and promises (3); Exceptions (4) |
| 0 | `src/app/api/providers/[id]/test-models/` | ready | 57 | 92 | napi-rs | Async and promises (10); Exceptions (2) |
| 0 | `src/app/api/providers/suggested-models/` | ready | 80 | 92 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/v1/api/chat/` | ready | 30 | 92 | napi-rs | Async and promises (7); Exceptions (1) |
| 0 | `src/app/api/v1/responses/compact/` | ready | 33 | 92 | napi-rs | Async and promises (7); JSON round-trips (1) |
| 0 | `custom-server.js` | blocked | 132 | 91 | napi-rs | Dynamic code (eval, new Function, computed import) (3); String offsets and slicing (1) |
| 0 | `open-sse/executors/deepseek-web/` | ready | 63 | 91 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (3) |
| 0 | `src/app/api/auth/oidc/callback/` | ready | 76 | 91 | napi-rs | Async and promises (7); Exceptions (2) |
| 0 | `src/app/api/headroom/extras/` | ready | 42 | 91 | napi-rs | Async and promises (7); Exceptions (3) |
| 0 | `src/app/api/models/alias/` | ready | 43 | 91 | napi-rs | Async and promises (7); Exceptions (3) |
| 0 | `src/app/api/models/disabled/` | ready | 46 | 91 | napi-rs | Async and promises (7); Exceptions (3) |
| 0 | `src/app/api/providers/test-batch/` | ready | 121 | 91 | napi-rs | Async and promises (4); Exceptions (2) |
| 0 | `src/app/api/settings/database/` | ready | 45 | 91 | napi-rs | Async and promises (8); Exceptions (3) |
| 0 | `src/app/api/cli-tools/antigravity-mitm/alias/` | ready | 46 | 90 | napi-rs | Async and promises (6); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/keys/[id]/` | ready | 55 | 90 | napi-rs | Async and promises (11); Exceptions (3) |
| 0 | `src/app/api/media-providers/tts/deepgram/voices/` | ready | 58 | 90 | napi-rs | Async and promises (5); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/media-providers/tts/inworld/voices/` | ready | 54 | 90 | napi-rs | Async and promises (5); Insertion-ordered maps and object keys (1) |
| 0 | `open-sse/translator/schema/` | ready | 153 | 89 | napi-rs | Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/oauth/codex/bulk-import/` | ready | 107 | 89 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/oauth/xiaomi-mimo/api-key/` | ready | 140 | 89 | napi-rs | Async and promises (8); Exceptions (2) |
| 0 | `src/app/api/proxy-pools/` | ready | 73 | 89 | napi-rs | Async and promises (6); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/proxy-pools/netlify-deploy/` | ready | 128 | 89 | napi-rs | Async and promises (16); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/tunnel/tailscale-check/` | ready | 50 | 89 | napi-rs | Async and promises (13); Exceptions (4) |
| 0 | `src/app/api/cli-tools/devin-settings/` | ready | 82 | 88 | napi-rs | Async and promises (8); Exceptions (4) |
| 0 | `src/app/api/oauth/kiro/auto-import/` | ready | 122 | 88 | napi-rs | Async and promises (6); Exceptions (6) |
| 0 | `src/app/api/oauth/zed/import/` | ready | 73 | 88 | napi-rs | Async and promises (4); Exceptions (2) |
| 0 | `src/app/api/proxy-pools/[id]/` | ready | 101 | 88 | napi-rs | Async and promises (13); Exceptions (3) |
| 0 | `src/app/api/proxy-pools/cloudflare-deploy/` | ready | 126 | 88 | napi-rs | Async and promises (9); JSON round-trips (2) |
| 0 | `src/app/api/translator/translate/` | ready | 75 | 88 | napi-rs | Async and promises (5); Exceptions (1) |
| 0 | `src/app/landing/components/` | caution | 653 | 88 | napi-rs | - |
| 0 | `src/i18n/` | caution | 356 | 88 | napi-rs | Async and promises (7); Exceptions (1) |
| 0 | `src/sse/utils/` | ready | 99 | 88 | napi-rs | String offsets and slicing (3); Number semantics (2) |
| 0 | `src/app/api/auth/login/` | ready | 97 | 87 | napi-rs | Async and promises (6); Exceptions (1) |
| 0 | `src/app/api/media-providers/tts/elevenlabs/voices/` | ready | 63 | 87 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/models/custom/` | ready | 65 | 87 | napi-rs | Async and promises (7); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/providers/[id]/` | ready | 159 | 87 | napi-rs | Async and promises (14); Exceptions (3) |
| 0 | `src/app/api/usage/[connectionId]/` | ready | 176 | 87 | napi-rs | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 0 | `src/lib/oauth/constants/` | ready | 289 | 87 | napi-rs | Exceptions (1); JSON round-trips (1) |
| 0 | `src/app/api/models/catalog-sync/` | ready | 29 | 86 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/oauth/kiro/social-exchange/` | ready | 59 | 86 | napi-rs | String offsets and slicing (2); Async and promises (4) |
| 0 | `src/app/api/oauth/xiaomi-mimo/auto-import/` | ready | 125 | 86 | napi-rs | Async and promises (4); Exceptions (4) |
| 0 | `src/app/api/providers/` | ready | 185 | 86 | napi-rs | Async and promises (12); Exceptions (3) |
| 0 | `src/app/api/proxy-pools/deno-deploy/` | ready | 153 | 86 | napi-rs | Async and promises (15); Exceptions (2) |
| 0 | `src/app/api/proxy-pools/vercel-deploy/` | ready | 126 | 86 | napi-rs | Async and promises (13); JSON round-trips (4) |
| 0 | `src/store/` | ready | 205 | 86 | napi-rs | Async and promises (10); Exceptions (3) |
| 0 | `src/app/api/combos/[id]/` | ready | 66 | 85 | napi-rs | Async and promises (13); Exceptions (3) |
| 0 | `src/app/api/oauth/cursor/auto-import/` | ready | 233 | 85 | napi-rs | Async and promises (10); Exceptions (11) |
| 0 | `src/lib/db/helpers/` | ready | 92 | 85 | napi-rs | Async and promises (16); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/cli-tools/` | ready | 34 | 84 | napi-rs | Async and promises (2); Exceptions (1) |
| 0 | `src/app/api/cli-tools/antigravity-mitm/` | ready | 178 | 84 | napi-rs | Async and promises (21); Exceptions (9) |
| 0 | `src/app/api/combos/presets/` | ready | 100 | 84 | napi-rs | Async and promises (12); Exceptions (3) |
| 0 | `src/app/api/models/availability/` | ready | 92 | 84 | napi-rs | String offsets and slicing (1); Async and promises (7) |
| 0 | `src/app/api/oauth/iflow/cookie/` | ready | 122 | 84 | napi-rs | String offsets and slicing (1); Async and promises (9) |
| 0 | `src/app/api/provider-nodes/` | ready | 88 | 84 | napi-rs | String offsets and slicing (2); Async and promises (7) |
| 0 | `src/app/api/v1/models/info/` | ready | 96 | 84 | napi-rs | String offsets and slicing (3); Async and promises (2) |
| 0 | `src/lib/mcp/` | ready | 163 | 84 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/cli-tools/codex-profiles/` | ready | 105 | 83 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (13) |
| 0 | `src/app/api/headroom/proxy/[...path]/` | ready | 91 | 83 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (7) |
| 0 | `src/app/api/translator/send/` | ready | 81 | 83 | napi-rs | String offsets and slicing (1); Async and promises (10) |
| 0 | `src/app/(dashboard)/dashboard/basic-chat/` | caution | 866 | 82 | napi-rs | - |
| 0 | `src/app/api/cli-tools/cowork-mcp-registry/` | ready | 71 | 82 | napi-rs | Regex features the `regex` crate lacks (3); Async and promises (5) |
| 0 | `src/app/api/models/` | ready | 103 | 82 | napi-rs | Async and promises (8); Insertion-ordered maps and object keys (3) |
| 0 | `src/app/api/oauth/xiaomi-mimo/login/start/` | ready | 129 | 82 | napi-rs | String offsets and slicing (2); Async and promises (8) |
| 0 | `src/app/api/provider-nodes/[id]/` | ready | 83 | 82 | napi-rs | String offsets and slicing (2); Async and promises (13) |
| 0 | `src/lib/modelCatalog/` | ready | 244 | 82 | napi-rs | Insertion-ordered maps and object keys (10); Async and promises (10) |
| 0 | `src/lib/network/` | ready | 523 | 82 | napi-rs | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 0 | `src/lib/updater/` | ready | 210 | 82 | napi-rs | String offsets and slicing (1); Async and promises (9) |
| 0 | `src/app/api/settings/` | ready | 101 | 81 | napi-rs | Async and promises (9); Exceptions (2) |
| 0 | `src/app/api/cli-tools/kilo-settings/` | ready | 117 | 80 | napi-rs | Async and promises (20); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/pricing/` | ready | 123 | 80 | napi-rs | Async and promises (11); Insertion-ordered maps and object keys (3) |
| 0 | `src/app/api/providers/[id]/overrides/` | ready | 102 | 80 | napi-rs | Async and promises (10); Insertion-ordered maps and object keys (4) |
| 0 | `src/app/api/providers/web-login/` | ready | 131 | 80 | napi-rs | String offsets and slicing (1); Async and promises (10) |
| 0 | `src/shared/hooks/` | keep | 172 | 80 | keep | String offsets and slicing (4); Async and promises (5) |
| 0 | `src/app/(dashboard)/dashboard/providers/` | caution | 1011 | 79 | napi-rs | - |
| 0 | `src/app/api/cli-tools/cline-settings/` | ready | 118 | 79 | napi-rs | String offsets and slicing (1); Async and promises (20) |
| 0 | `src/app/(dashboard)/dashboard/token-saver/` | caution | 1041 | 78 | napi-rs | - |
| 0 | `src/app/api/provider-nodes/validate/` | ready | 191 | 78 | napi-rs | String offsets and slicing (2); Async and promises (11) |
| 0 | `src/app/api/providers/client/` | ready | 111 | 77 | napi-rs | String offsets and slicing (4); Async and promises (3) |
| 0 | `src/lib/tunnel/shared/` | ready | 78 | 77 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `src/app/(dashboard)/dashboard/proxy-pools/` | caution | 1129 | 76 | napi-rs | - |
| 0 | `open-sse/lib/` | ready | 281 | 75 | napi-rs | String offsets and slicing (4); Async and promises (4) |
| 0 | `src/app/api/cli-tools/codex-settings/` | ready | 194 | 75 | napi-rs | Async and promises (19); Insertion-ordered maps and object keys (1) |
| 0 | `src/app/api/cli-tools/droid-settings/` | ready | 185 | 75 | napi-rs | String offsets and slicing (2); Async and promises (16) |
| 0 | `src/lib/headroom/` | ready | 410 | 75 | napi-rs | String offsets and slicing (2); Async and promises (16) |
| 0 | `src/app/api/cli-tools/claude-settings/` | ready | 230 | 74 | napi-rs | Async and promises (24); Insertion-ordered maps and object keys (3) |
| 0 | `open-sse/transformer/` | ready | 471 | 72 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (5) |
| 0 | `src/app/(dashboard)/dashboard/combos/` | caution | 1290 | 72 | napi-rs | - |
| 0 | `src/app/api/cli-tools/openclaw-settings/` | ready | 254 | 71 | napi-rs | Async and promises (30); Insertion-ordered maps and object keys (6) |
| 0 | `src/dashboardGuard.js` | ready | 252 | 71 | napi-rs | String offsets and slicing (9); Async and promises (28) |
| 0 | `src/app/api/oauth/[provider]/[action]/` | caution | 584 | 70 | napi-rs | Async and promises (39); Insertion-ordered maps and object keys (2) |
| 0 | `src/app/api/v1beta/models/[...path]/` | ready | 505 | 69 | napi-rs | String offsets and slicing (3); Async and promises (25) |
| 0 | `src/app/(dashboard)/dashboard/providers/components/` | caution | 1440 | 68 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/endpoint/` | caution | 1316 | 66 | napi-rs | Async and promises (4); Exceptions (1) |
| 0 | `src/app/(dashboard)/dashboard/usage/components/` | caution | 1525 | 66 | napi-rs | - |
| 0 | `src/app/(dashboard)/dashboard/profile/` | caution | 1576 | 65 | napi-rs | - |
| 0 | `src/app/api/cli-tools/jcode-settings/` | ready | 174 | 65 | napi-rs | String offsets and slicing (4); Async and promises (27) |
| 0 | `src/app/api/providers/[id]/models/` | ready | 680 | 64 | napi-rs | String offsets and slicing (1); Async and promises (47) |
| 0 | `src/lib/pxpipe/` | blocked | 323 | 63 | napi-rs | String offsets and slicing (6); Dynamic code (eval, new Function, computed import) (1) |
| 0 | `src/app/api/cli-tools/cowork-settings/` | ready | 348 | 62 | napi-rs | String offsets and slicing (1); Async and promises (57) |
| 0 | `open-sse/executors/muse-web/` | ready | 411 | 58 | napi-rs | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 0 | `src/app/api/providers/validate/` | ready | 647 | 56 | napi-rs | String offsets and slicing (4); Async and promises (41) |
| 0 | `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/components/` | caution | 1968 | 55 | napi-rs | - |
| 0 | `open-sse/executors/gemini-web/` | ready | 452 | 54 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 0 | `src/shared/services/` | ready | 745 | 52 | napi-rs | String offsets and slicing (7); Async and promises (43) |
| 0 | `src/lib/db/adapters/` | caution | 280 | 50 | napi-rs | String offsets and slicing (25); Regex features the `regex` crate lacks (1) |
| 0 | `src/app/api/cli-tools/hermes-settings/` | caution | 676 | 49 | napi-rs | Regexes built at runtime (8); String offsets and slicing (1) |
| 0 | `src/app/api/v1/models/` | caution | 641 | 49 | napi-rs | String offsets and slicing (12); Async and promises (43) |
| 0 | `src/shared/constants/` | caution | 1390 | 47 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `scripts/` | blocked | 692 | 39 | napi-rs | String offsets and slicing (6); Dynamic code (eval, new Function, computed import) (2) |
| 0 | `src/lib/db/` | caution | 789 | 33 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (1) |
| 0 | `src/app/(dashboard)/dashboard/usage/components/ProviderLimits/` | caution | 3019 | 4 | napi-rs | String offsets and slicing (3); Insertion-ordered maps and object keys (30) |
| 0 | `src/lib/db/repos/` | caution | 1893 | 1 | napi-rs | String offsets and slicing (27); Async and promises (164) |
| 0 | `src/app/(dashboard)/dashboard/cli-tools/components/` | caution | 7972 | 0 | napi-rs | Regex features the `regex` crate lacks (1); Regexes built at runtime (1) |
| 0 | `src/app/(dashboard)/dashboard/providers/[id]/` | caution | 4335 | 0 | napi-rs | - |
| 1 | `src/app/api/v1/` | ready | 1 | 100 | napi-rs | - |
| 1 | `src/app/api/v1/models/[...model]/` | ready | 71 | 100 | napi-rs | Async and promises (8); Exceptions (1) |
| 1 | `src/app/api/cli-tools/hermes-profiles/` | ready | 15 | 96 | napi-rs | Async and promises (2); Exceptions (1) |
| 1 | `src/app/api/usage/[connectionId]/claude-reset/` | ready | 34 | 92 | napi-rs | Async and promises (7); Exceptions (1) |
| 1 | `src/app/api/usage/[connectionId]/codex-reset-credits/` | ready | 134 | 92 | napi-rs | Async and promises (19); Exceptions (6) |
| 1 | `src/lib/oauth/` | ready | 216 | 89 | napi-rs | Async and promises (3); Insertion-ordered maps and object keys (1) |
| 1 | `src/app/api/cli-tools/copilot-settings/` | ready | 131 | 85 | napi-rs | Async and promises (13); Exceptions (7) |
| 1 | `src/app/api/cli-tools/deepseek-tui-settings/` | ready | 142 | 84 | napi-rs | Async and promises (16); Exceptions (8) |
| 1 | `src/app/api/cli-tools/smelt-settings/` | ready | 123 | 80 | napi-rs | Async and promises (18); Insertion-ordered maps and object keys (1) |
| 1 | `src/app/api/cli-tools/crush-settings/` | ready | 133 | 79 | napi-rs | Async and promises (17); Insertion-ordered maps and object keys (2) |
| 1 | `src/app/api/cli-tools/codewhale-settings/` | ready | 121 | 78 | napi-rs | Async and promises (18); Insertion-ordered maps and object keys (1) |
| 1 | `src/app/api/cli-tools/forge-settings/` | ready | 121 | 78 | napi-rs | Async and promises (18); Insertion-ordered maps and object keys (1) |
| 1 | `src/mitm/dns/` | ready | 244 | 78 | napi-rs | Async and promises (14); Insertion-ordered maps and object keys (5) |
| 1 | `src/mitm/cert/` | ready | 414 | 77 | napi-rs | Regexes built at runtime (1); Async and promises (31) |
| 1 | `src/app/api/cli-tools/pi-settings/` | ready | 183 | 76 | napi-rs | Async and promises (25); Insertion-ordered maps and object keys (3) |
| 1 | `src/app/api/cli-tools/grok-build-settings/` | ready | 138 | 72 | napi-rs | String offsets and slicing (3); Async and promises (17) |
| 1 | `src/app/api/cli-tools/omp-settings/` | ready | 159 | 72 | napi-rs | Regexes built at runtime (2); Async and promises (20) |
| 1 | `src/app/api/cli-tools/opencode-settings/` | ready | 249 | 64 | napi-rs | String offsets and slicing (4); Async and promises (21) |
| 1 | `src/lib/auth/` | ready | 570 | 63 | napi-rs | Regex features the `regex` crate lacks (2); Async and promises (29) |
| 1 | `src/lib/tunnel/cloudflare/` | ready | 573 | 63 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 1 | `src/lib/tunnel/tailscale/` | caution | 920 | 49 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 1 | `src/mitm/handlers/` | caution | 781 | 46 | napi-rs | String offsets and slicing (15); Regex features the `regex` crate lacks (1) |
| 1 | `src/lib/oauth/utils/` | caution | 1379 | 17 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 1 | `src/lib/oauth/providers/` | caution | 2953 | 0 | napi-rs | String offsets and slicing (15); Async and promises (238) |
| 1 | `src/mitm/` | caution | 1594 | 0 | napi-rs | Regex features the `regex` crate lacks (14); String offsets and slicing (2) |
| 1 | `src/shared/components/` | caution | 8715 | 0 | napi-rs | - |
| 2 | `src/lib/qoder/` | ready | 6 | 100 | napi-rs | - |
| 2 | `src/lib/tunnel/` | ready | 51 | 100 | napi-rs | - |
| 2 | `src/app/api/cli-tools/all-statuses/` | ready | 57 | 89 | napi-rs | Async and promises (6); Insertion-ordered maps and object keys (2) |
| 2 | `open-sse/providers/models/` | ready | 132 | 79 | napi-rs | Regex features the `regex` crate lacks (6); String offsets and slicing (2) |
| 2 | `open-sse/services/tokenRefresh/` | ready | 797 | 62 | napi-rs | Async and promises (80); Insertion-ordered maps and object keys (1) |
| 2 | `open-sse/config/` | caution | 1574 | 29 | napi-rs | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 2 | `open-sse/translator/formats/` | caution | 1519 | 29 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (2) |
| 2 | `open-sse/shared/qoder/` | caution | 1294 | 28 | napi-rs | String offsets and slicing (17); Regex features the `regex` crate lacks (1) |
| 2 | `open-sse/translator/response/` | caution | 2005 | 24 | napi-rs | String offsets and slicing (8); Insertion-ordered maps and object keys (16) |
| 2 | `open-sse/shared/` | caution | 1108 | 21 | napi-rs | String offsets and slicing (15); Async and promises (49) |
| 2 | `open-sse/providers/` | caution | 1834 | 19 | napi-rs | String offsets and slicing (5); Regexes built at runtime (3) |
| 2 | `open-sse/translator/concerns/` | caution | 1786 | 11 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 2 | `src/lib/oauth/services/` | caution | 2372 | 6 | napi-rs | String offsets and slicing (1); Async and promises (236) |
| 2 | `open-sse/executors/` | caution | 15701 | 0 | napi-rs | String offsets and slicing (171); Regex features the `regex` crate lacks (24) |
| 2 | `open-sse/executors/chatgpt-web/` | caution | 3239 | 0 | napi-rs | String offsets and slicing (37); Regex features the `regex` crate lacks (6) |
| 2 | `open-sse/providers/registry/` | caution | 7756 | 0 | napi-rs | - |
| 2 | `open-sse/services/` | blocked | 6655 | 0 | napi-rs | String offsets and slicing (44); Dynamic code (eval, new Function, computed import) (4) |
| 2 | `open-sse/services/usage/` | caution | 3966 | 0 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (2) |
| 2 | `open-sse/translator/` | caution | 1911 | 0 | napi-rs | String offsets and slicing (42); Regex features the `regex` crate lacks (23) |
| 2 | `open-sse/translator/request/` | caution | 3249 | 0 | napi-rs | String offsets and slicing (7); Insertion-ordered maps and object keys (14) |
| 2 | `open-sse/utils/` | caution | 5969 | 0 | napi-rs | String offsets and slicing (62); Regex features the `regex` crate lacks (4) |
| 3 | `open-sse/handlers/embeddingProviders/` | ready | 217 | 98 | napi-rs | Insertion-ordered maps and object keys (1); Class inheritance (1) |
| 3 | `open-sse/handlers/videoProviders/` | ready | 185 | 81 | napi-rs | String offsets and slicing (2); Async and promises (4) |
| 3 | `open-sse/handlers/fetch/` | ready | 328 | 78 | napi-rs | String offsets and slicing (3); Async and promises (30) |
| 3 | `open-sse/handlers/chatCore/` | ready | 935 | 55 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 3 | `open-sse/rtk/filters/` | ready | 661 | 51 | napi-rs | String offsets and slicing (40); Regex features the `regex` crate lacks (7) |
| 3 | `open-sse/handlers/ttsProviders/` | caution | 1017 | 38 | napi-rs | String offsets and slicing (13); Async and promises (116) |
| 3 | `open-sse/rtk/` | caution | 1374 | 34 | napi-rs | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 3 | `open-sse/handlers/imageProviders/` | caution | 1358 | 21 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (9) |
| 3 | `src/shared/utils/` | caution | 1329 | 20 | napi-rs | String offsets and slicing (16); Regexes built at runtime (2) |
| 3 | `src/lib/` | caution | 1493 | 0 | napi-rs | String offsets and slicing (30); Regexes built at runtime (6) |
| 4 | `src/proxy.js` | ready | 69 | 86 | napi-rs | String offsets and slicing (4); Async and promises (6) |
| 4 | `open-sse/handlers/search/` | caution | 1469 | 36 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (1) |
| 4 | `src/sse/services/` | caution | 1461 | 24 | napi-rs | String offsets and slicing (18); Async and promises (90) |
| 4 | `open-sse/handlers/` | caution | 2121 | 13 | napi-rs | String offsets and slicing (8); Async and promises (128) |
| 5 | `open-sse/` | ready | 68 | 100 | napi-rs | - |
| 5 | `src/sse/handlers/` | caution | 1693 | 27 | napi-rs | String offsets and slicing (3); Async and promises (176) |

### 2. 9router (`cli`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `cli/scripts/` | ready | 500 | 72 | napi-rs | String offsets and slicing (1); Regexes built at runtime (1) |
| 0 | `cli/hooks/` | ready | 411 | 64 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (3) |
| 0 | `cli/src/cli/api/` | ready | 491 | 61 | napi-rs | String offsets and slicing (1); Async and promises (37) |
| 0 | `cli/src/cli/commands/` | caution | 1257 | 13 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (3) |
| 1 | `cli/src/cli/tray/` | blocked | 713 | 56 | napi-rs | Dynamic code (eval, new Function, computed import) (2); Async and promises (4) |
| 1 | `cli/src/cli/utils/` | caution | 1049 | 41 | napi-rs | String offsets and slicing (13); Async and promises (50) |
| 2 | `cli/src/cli/menus/` | caution | 2203 | 4 | napi-rs | String offsets and slicing (8); Async and promises (434) |
| 3 | `cli/src/cli/` | ready | 111 | 82 | napi-rs | String offsets and slicing (1); Async and promises (16) |
| 4 | `cli/cli.js` | blocked | 847 | 45 | napi-rs | String offsets and slicing (6); Dynamic code (eval, new Function, computed import) (1) |

### 3. 9router-docs (`gitbook`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `gitbook/app/` | caution | 43 | 99 | napi-rs | - |
| 0 | `gitbook/app/[lang]/` | caution | 21 | 99 | napi-rs | - |
| 0 | `gitbook/app/[lang]/[...slug]/` | caution | 30 | 99 | napi-rs | - |
| 0 | `gitbook/lib/` | ready | 36 | 99 | napi-rs | - |
| 0 | `gitbook/utils/` | caution | 200 | 95 | napi-rs | - |
| 0 | `gitbook/constants/` | ready | 252 | 94 | napi-rs | - |
| 0 | `gitbook/components/` | caution | 358 | 91 | napi-rs | - |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `next` | 136 | ? | unknown |  |
| `open-sse` | 45 | ? | unknown |  |
| `confbox` | 5 | ? | unknown |  |
| `better-sqlite3` | 4 | ? | unknown |  |
| `node-machine-id` | 4 | ? | unknown |  |
| `bcryptjs` | 3 | ? | unknown |  |
| `dns` | 3 | ? | unknown |  |
| `http2` | 3 | ? | unknown |  |
| `jose` | 2 | ? | unknown |  |
| `@aws-sdk/credential-providers` | 1 | ? | unknown |  |
| `@node-saml/node-saml` | 1 | ? | unknown |  |
| `chalk-animation` | 1 | ? | unknown |  |
| `enquirer` | 1 | ? | unknown |  |
| `esbuild` | 1 | ? | unknown |  |
| `figlet` | 1 | ? | unknown |  |
| `gradient-string` | 1 | ? | unknown |  |
| `node-forge` | 1 | ? | unknown |  |
| `open` | 1 | ? | unknown |  |
| `ora` | 1 | ? | unknown |  |
| `socks-proxy-agent` | 1 | ? | unknown |  |
| `sql.js` | 1 | ? | unknown |  |
| `systray` | 1 | ? | unknown |  |
| `systray2` | 1 | ? | unknown |  |
| `tls` | 1 | ? | unknown |  |
| `zustand` | 1 | ? | unknown |  |
| `uuid` | 8 | uuid, nanoid | good |  |
| `undici` | 4 | reqwest | good |  |
| `ajv` | 1 | jsonschema | good |  |
| `chalk` | 1 | owo-colors, anstream | good |  |

## Blocked

- `cli/cli.js`: Uses dynamic code (eval, new Function or computed imports).
- `cli/src/cli/tray/`: Uses dynamic code (eval, new Function or computed imports).
- `custom-server.js`: Uses dynamic code (eval, new Function or computed imports).
- `open-sse/services/`: Uses dynamic code (eval, new Function or computed imports).
- `scripts/`: Uses dynamic code (eval, new Function or computed imports).
- `src/lib/pxpipe/`: Uses dynamic code (eval, new Function or computed imports).

## Risk guide

- **String offsets and slicing** (High): JS indexes strings in UTF-16 code units, Rust in UTF-8 bytes. Offsets that cross the boundary must be converted, or non-ASCII text gets wrong ranges silently.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config in JS syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, new Function, computed import)** (High): eval, new Function and computed imports have no Rust equivalent. Keep this part in JS or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Thrown errors become `Result`. Errors crossing the bridge must map back to the same JS error shape.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `cli/cli.js` | cli | `#!/usr/bin/env node` at cli/cli.js:1 |
| `cli/hooks/postinstall.js` | cli | `#!/usr/bin/env node` at cli/hooks/postinstall.js:1 |
| `cli/scripts/build-cli.js` | cli | `#!/usr/bin/env node` at cli/scripts/build-cli.js:1 |
| `cli/scripts/buildTrayArm64.js` | cli | `#!/usr/bin/env node` at cli/scripts/buildTrayArm64.js:1 |
| `open-sse/services/obscura.js` | server | `createServer(` at open-sse/services/obscura.js:30 |
| `scripts/translate-readme.js` | cli | `#!/usr/bin/env node` at scripts/translate-readme.js:1 |
| `src/lib/oauth/utils/server.js` | server | `createServer(` at src/lib/oauth/utils/server.js:23 |
| `src/lib/updater/updater.js` | server | `createServer(` at src/lib/updater/updater.js:68 |
| `src/mitm/manager.js` | server | `createServer(` at src/mitm/manager.js:276 |
| `src/mitm/server.js` | server | `createServer(` at src/mitm/server.js:295 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `next` | yes | 136 | ? | unknown |  |
| `open-sse` | no | 46 | ? | unknown |  |
| `confbox` | yes | 5 | ? | unknown |  |
| `better-sqlite3` | no | 4 | ? | unknown |  |
| `node-machine-id` | yes | 4 | ? | unknown |  |
| `bcryptjs` | yes | 3 | ? | unknown |  |
| `dns` | no | 3 | ? | unknown |  |
| `http2` | no | 3 | ? | unknown |  |
| `jose` | yes | 2 | ? | unknown |  |
| `@aws-sdk/credential-providers` | no | 1 | ? | unknown |  |
| `@node-saml/node-saml` | yes | 1 | ? | unknown |  |
| `chalk-animation` | no | 1 | ? | unknown |  |
| `enquirer` | yes | 1 | ? | unknown |  |
| `esbuild` | no | 1 | ? | unknown |  |
| `figlet` | no | 1 | ? | unknown |  |
| `gradient-string` | no | 1 | ? | unknown |  |
| `node-forge` | yes | 1 | ? | unknown |  |
| `open` | yes | 1 | ? | unknown |  |
| `ora` | yes | 1 | ? | unknown |  |
| `socks-proxy-agent` | yes | 1 | ? | unknown |  |
| `sql.js` | yes | 1 | ? | unknown |  |
| `systray` | no | 1 | ? | unknown |  |
| `systray2` | no | 1 | ? | unknown |  |
| `tls` | no | 1 | ? | unknown |  |
| `zustand` | yes | 1 | ? | unknown |  |
| `@dnd-kit/core` | yes | 0 | ? | unknown |  |
| `@dnd-kit/modifiers` | yes | 0 | ? | unknown |  |
| `@dnd-kit/sortable` | yes | 0 | ? | unknown |  |
| `@dnd-kit/utilities` | yes | 0 | ? | unknown |  |
| `@monaco-editor/react` | yes | 0 | ? | unknown |  |
| `@next/third-parties` | yes | 0 | ? | unknown |  |
| `@xyflow/react` | yes | 0 | ? | unknown |  |
| `marked` | yes | 0 | ? | unknown |  |
| `material-symbols` | yes | 0 | ? | unknown |  |
| `monaco-editor` | yes | 0 | ? | unknown |  |
| `prop-types` | yes | 0 | ? | unknown |  |
| `react` | yes | 0 | ? | unknown |  |
| `react-dom` | yes | 0 | ? | unknown |  |
| `recharts` | yes | 0 | ? | unknown |  |
| `uuid` | yes | 8 | uuid, nanoid | good |  |
| `undici` | yes | 4 | reqwest | good |  |
| `ajv` | no | 1 | jsonschema | good |  |
| `chalk` | yes | 1 | owo-colors, anstream | good |  |

### Pieces, in port order

- wave 0: `cli/hooks/` (411 lines)
- wave 0: `cli/scripts/` (500 lines)
- wave 0: `cli/src/cli/api/` (491 lines)
- wave 0: `cli/src/cli/commands/` (1257 lines)
- wave 0: `custom-server.js` (132 lines)
- wave 0: `gitbook/app/` (43 lines)
- wave 0: `gitbook/app/[lang]/` (21 lines)
- wave 0: `gitbook/app/[lang]/[...slug]/` (30 lines)
- wave 0: `gitbook/components/` (358 lines)
- wave 0: `gitbook/constants/` (252 lines)
- wave 0: `gitbook/lib/` (36 lines)
- wave 0: `gitbook/utils/` (200 lines)
- wave 0: `open-sse/executors/deepseek-web/` (63 lines)
- wave 0: `open-sse/executors/gemini-web/` (452 lines)
- wave 0: `open-sse/executors/muse-web/` (411 lines)
- wave 0: `open-sse/lib/` (281 lines)
- wave 0: `open-sse/transformer/` (471 lines)
- wave 0: `open-sse/translator/schema/` (153 lines)
- wave 0: `public/` (21 lines)
- wave 0: `scripts/` (692 lines)
- wave 0: `src/app/` (88 lines)
- wave 0: `src/app/(dashboard)/` (4 lines)
- wave 0: `src/app/(dashboard)/dashboard/` (6 lines)
- wave 0: `src/app/(dashboard)/dashboard/basic-chat/` (866 lines)
- wave 0: `src/app/(dashboard)/dashboard/cli-tools/` (65 lines)
- wave 0: `src/app/(dashboard)/dashboard/cli-tools/[toolId]/` (204 lines)
- wave 0: `src/app/(dashboard)/dashboard/cli-tools/components/` (7972 lines)
- wave 0: `src/app/(dashboard)/dashboard/combos/` (1290 lines)
- wave 0: `src/app/(dashboard)/dashboard/console-log/` (90 lines)
- wave 0: `src/app/(dashboard)/dashboard/endpoint/` (1316 lines)
- wave 0: `src/app/(dashboard)/dashboard/endpoint/components/` (165 lines)
- wave 0: `src/app/(dashboard)/dashboard/media-providers/[kind]/` (266 lines)
- wave 0: `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/` (202 lines)
- wave 0: `src/app/(dashboard)/dashboard/media-providers/[kind]/[id]/components/` (1968 lines)
- wave 0: `src/app/(dashboard)/dashboard/media-providers/combo/[id]/` (383 lines)
- wave 0: `src/app/(dashboard)/dashboard/media-providers/web/` (192 lines)
- wave 0: `src/app/(dashboard)/dashboard/mitm/` (108 lines)
- wave 0: `src/app/(dashboard)/dashboard/profile/` (1576 lines)
- wave 0: `src/app/(dashboard)/dashboard/providers/` (1011 lines)
- wave 0: `src/app/(dashboard)/dashboard/providers/[id]/` (4335 lines)
- wave 0: `src/app/(dashboard)/dashboard/providers/components/` (1440 lines)
- wave 0: `src/app/(dashboard)/dashboard/providers/new/` (199 lines)
- wave 0: `src/app/(dashboard)/dashboard/proxy-pools/` (1129 lines)
- wave 0: `src/app/(dashboard)/dashboard/pxpipe/` (271 lines)
- wave 0: `src/app/(dashboard)/dashboard/quota/` (10 lines)
- wave 0: `src/app/(dashboard)/dashboard/skills/` (104 lines)
- wave 0: `src/app/(dashboard)/dashboard/token-saver/` (1041 lines)
- wave 0: `src/app/(dashboard)/dashboard/translator/` (279 lines)
- wave 0: `src/app/(dashboard)/dashboard/usage/` (68 lines)
- wave 0: `src/app/(dashboard)/dashboard/usage/components/` (1525 lines)
- wave 0: `src/app/(dashboard)/dashboard/usage/components/ProviderLimits/` (3019 lines)
- wave 0: `src/app/api/auth/login/` (97 lines)
- wave 0: `src/app/api/auth/logout/` (11 lines)
- wave 0: `src/app/api/auth/oidc/callback/` (76 lines)
- wave 0: `src/app/api/auth/oidc/start/` (48 lines)
- wave 0: `src/app/api/auth/reset-password/` (12 lines)
- wave 0: `src/app/api/auth/saml/acs/` (57 lines)
- wave 0: `src/app/api/auth/saml/metadata/` (23 lines)
- wave 0: `src/app/api/auth/saml/start/` (28 lines)
- wave 0: `src/app/api/auth/status/` (66 lines)
- wave 0: `src/app/api/cli-tools/` (34 lines)
- wave 0: `src/app/api/cli-tools/antigravity-mitm/` (178 lines)
- wave 0: `src/app/api/cli-tools/antigravity-mitm/alias/` (46 lines)
- wave 0: `src/app/api/cli-tools/claude-settings/` (230 lines)
- wave 0: `src/app/api/cli-tools/cline-settings/` (118 lines)
- wave 0: `src/app/api/cli-tools/codex-profiles/` (105 lines)
- wave 0: `src/app/api/cli-tools/codex-settings/` (194 lines)
- wave 0: `src/app/api/cli-tools/cowork-mcp-registry/` (71 lines)
- wave 0: `src/app/api/cli-tools/cowork-mcp-tools/` (98 lines)
- wave 0: `src/app/api/cli-tools/cowork-settings/` (348 lines)
- wave 0: `src/app/api/cli-tools/devin-settings/` (82 lines)
- wave 0: `src/app/api/cli-tools/droid-settings/` (185 lines)
- wave 0: `src/app/api/cli-tools/hermes-settings/` (676 lines)
- wave 0: `src/app/api/cli-tools/jcode-settings/` (174 lines)
- wave 0: `src/app/api/cli-tools/kilo-settings/` (117 lines)
- wave 0: `src/app/api/cli-tools/openclaw-settings/` (254 lines)
- wave 0: `src/app/api/combos/` (39 lines)
- wave 0: `src/app/api/combos/[id]/` (66 lines)
- wave 0: `src/app/api/combos/presets/` (100 lines)
- wave 0: `src/app/api/headroom/extras/` (42 lines)
- wave 0: `src/app/api/headroom/proxy/[...path]/` (91 lines)
- wave 0: `src/app/api/headroom/restart/` (32 lines)
- wave 0: `src/app/api/headroom/start/` (32 lines)
- wave 0: `src/app/api/headroom/status/` (16 lines)
- wave 0: `src/app/api/headroom/stop/` (12 lines)
- wave 0: `src/app/api/health/` (12 lines)
- wave 0: `src/app/api/init/` (4 lines)
- wave 0: `src/app/api/keys/` (36 lines)
- wave 0: `src/app/api/keys/[id]/` (55 lines)
- wave 0: `src/app/api/locale/` (26 lines)
- wave 0: `src/app/api/mcp/[plugin]/message/` (17 lines)
- wave 0: `src/app/api/mcp/[plugin]/sse/` (30 lines)
- wave 0: `src/app/api/media-providers/tts/deepgram/voices/` (58 lines)
- wave 0: `src/app/api/media-providers/tts/elevenlabs/voices/` (63 lines)
- wave 0: `src/app/api/media-providers/tts/inworld/voices/` (54 lines)
- wave 0: `src/app/api/media-providers/tts/minimax/voices/` (95 lines)
- wave 0: `src/app/api/media-providers/tts/voices/` (16 lines)
- wave 0: `src/app/api/models/` (103 lines)
- wave 0: `src/app/api/models/alias/` (43 lines)
- wave 0: `src/app/api/models/availability/` (92 lines)
- wave 0: `src/app/api/models/catalog-sync/` (29 lines)
- wave 0: `src/app/api/models/custom/` (65 lines)
- wave 0: `src/app/api/models/disabled/` (46 lines)
- wave 0: `src/app/api/oauth/[provider]/[action]/` (584 lines)
- wave 0: `src/app/api/oauth/codex/bulk-import/` (107 lines)
- wave 0: `src/app/api/oauth/codex/import-token/` (84 lines)
- wave 0: `src/app/api/oauth/commandcode/auto-import/` (72 lines)
- wave 0: `src/app/api/oauth/cursor/auto-import/` (233 lines)
- wave 0: `src/app/api/oauth/cursor/import/` (90 lines)
- wave 0: `src/app/api/oauth/gitlab/pat/` (53 lines)
- wave 0: `src/app/api/oauth/grok-cli/bulk-import/` (103 lines)
- wave 0: `src/app/api/oauth/iflow/cookie/` (122 lines)
- wave 0: `src/app/api/oauth/kiro/api-key/` (60 lines)
- wave 0: `src/app/api/oauth/kiro/auto-import/` (122 lines)
- wave 0: `src/app/api/oauth/kiro/import-cli-proxy/` (37 lines)
- wave 0: `src/app/api/oauth/kiro/import/` (58 lines)
- wave 0: `src/app/api/oauth/kiro/social-authorize/` (38 lines)
- wave 0: `src/app/api/oauth/kiro/social-exchange/` (59 lines)
- wave 0: `src/app/api/oauth/xiaomi-mimo/api-key/` (140 lines)
- wave 0: `src/app/api/oauth/xiaomi-mimo/auto-import/` (125 lines)
- wave 0: `src/app/api/oauth/xiaomi-mimo/login/start/` (129 lines)
- wave 0: `src/app/api/oauth/xiaomi-mimo/login/status/` (40 lines)
- wave 0: `src/app/api/oauth/zed/auto-import/` (37 lines)
- wave 0: `src/app/api/oauth/zed/import/` (73 lines)
- wave 0: `src/app/api/pricing/` (123 lines)
- wave 0: `src/app/api/provider-nodes/` (88 lines)
- wave 0: `src/app/api/provider-nodes/[id]/` (83 lines)
- wave 0: `src/app/api/provider-nodes/validate/` (191 lines)
- wave 0: `src/app/api/providers/` (185 lines)
- wave 0: `src/app/api/providers/[id]/` (159 lines)
- wave 0: `src/app/api/providers/[id]/models/` (680 lines)
- wave 0: `src/app/api/providers/[id]/overrides/` (102 lines)
- wave 0: `src/app/api/providers/[id]/test-models/` (57 lines)
- wave 0: `src/app/api/providers/client/` (111 lines)
- wave 0: `src/app/api/providers/kilo/free-models/` (44 lines)
- wave 0: `src/app/api/providers/suggested-models/` (80 lines)
- wave 0: `src/app/api/providers/test-batch/` (121 lines)
- wave 0: `src/app/api/providers/validate/` (647 lines)
- wave 0: `src/app/api/providers/web-login/` (131 lines)
- wave 0: `src/app/api/proxy-pools/` (73 lines)
- wave 0: `src/app/api/proxy-pools/[id]/` (101 lines)
- wave 0: `src/app/api/proxy-pools/cloudflare-deploy/` (126 lines)
- wave 0: `src/app/api/proxy-pools/deno-deploy/` (153 lines)
- wave 0: `src/app/api/proxy-pools/netlify-deploy/` (128 lines)
- wave 0: `src/app/api/proxy-pools/vercel-deploy/` (126 lines)
- wave 0: `src/app/api/pxpipe/health/` (13 lines)
- wave 0: `src/app/api/pxpipe/install/` (18 lines)
- wave 0: `src/app/api/pxpipe/logs/` (16 lines)
- wave 0: `src/app/api/pxpipe/restart/` (14 lines)
- wave 0: `src/app/api/pxpipe/start/` (24 lines)
- wave 0: `src/app/api/pxpipe/stats/` (12 lines)
- wave 0: `src/app/api/pxpipe/status/` (19 lines)
- wave 0: `src/app/api/pxpipe/stop/` (14 lines)
- wave 0: `src/app/api/settings/` (101 lines)
- wave 0: `src/app/api/settings/database/` (45 lines)
- wave 0: `src/app/api/settings/proxy-test/` (20 lines)
- wave 0: `src/app/api/settings/require-login/` (14 lines)
- wave 0: `src/app/api/shutdown/` (17 lines)
- wave 0: `src/app/api/tags/` (14 lines)
- wave 0: `src/app/api/translator/console-logs/` (21 lines)
- wave 0: `src/app/api/translator/console-logs/stream/` (78 lines)
- wave 0: `src/app/api/translator/load/` (37 lines)
- wave 0: `src/app/api/translator/save/` (36 lines)
- wave 0: `src/app/api/translator/send/` (81 lines)
- wave 0: `src/app/api/translator/translate/` (75 lines)
- wave 0: `src/app/api/tunnel/disable/` (16 lines)
- wave 0: `src/app/api/tunnel/enable/` (19 lines)
- wave 0: `src/app/api/tunnel/status/` (22 lines)
- wave 0: `src/app/api/tunnel/tailscale-check/` (50 lines)
- wave 0: `src/app/api/tunnel/tailscale-disable/` (16 lines)
- wave 0: `src/app/api/tunnel/tailscale-enable/` (16 lines)
- wave 0: `src/app/api/tunnel/tailscale-install/` (61 lines)
- wave 0: `src/app/api/usage/[connectionId]/` (176 lines)
- wave 0: `src/app/api/usage/chart/` (17 lines)
- wave 0: `src/app/api/usage/history/` (11 lines)
- wave 0: `src/app/api/usage/logs/` (11 lines)
- wave 0: `src/app/api/usage/providers/` (37 lines)
- wave 0: `src/app/api/usage/request-details/` (65 lines)
- wave 0: `src/app/api/usage/request-logs/` (12 lines)
- wave 0: `src/app/api/usage/stats/` (18 lines)
- wave 0: `src/app/api/usage/stream/` (70 lines)
- wave 0: `src/app/api/v1/api/chat/` (30 lines)
- wave 0: `src/app/api/v1/audio/speech/` (14 lines)
- wave 0: `src/app/api/v1/audio/transcriptions/` (16 lines)
- wave 0: `src/app/api/v1/audio/voices/` (68 lines)
- wave 0: `src/app/api/v1/chat/completions/` (29 lines)
- wave 0: `src/app/api/v1/embeddings/` (19 lines)
- wave 0: `src/app/api/v1/images/generations/` (14 lines)
- wave 0: `src/app/api/v1/messages/` (31 lines)
- wave 0: `src/app/api/v1/messages/count_tokens/` (81 lines)
- wave 0: `src/app/api/v1/models/` (641 lines)
- wave 0: `src/app/api/v1/models/info/` (96 lines)
- wave 0: `src/app/api/v1/responses/` (26 lines)
- wave 0: `src/app/api/v1/responses/compact/` (33 lines)
- wave 0: `src/app/api/v1/search/` (19 lines)
- wave 0: `src/app/api/v1/systemone/` (19 lines)
- wave 0: `src/app/api/v1/videos/[id]/` (15 lines)
- wave 0: `src/app/api/v1/videos/edits/` (14 lines)
- wave 0: `src/app/api/v1/videos/extensions/` (14 lines)
- wave 0: `src/app/api/v1/videos/generations/` (14 lines)
- wave 0: `src/app/api/v1/web/fetch/` (19 lines)
- wave 0: `src/app/api/v1beta/models/` (56 lines)
- wave 0: `src/app/api/v1beta/models/[...path]/` (505 lines)
- wave 0: `src/app/api/version/` (54 lines)
- wave 0: `src/app/api/version/shutdown/` (11 lines)
- wave 0: `src/app/api/version/update/` (17 lines)
- wave 0: `src/app/callback/` (135 lines)
- wave 0: `src/app/dashboard/settings/pricing/` (160 lines)
- wave 0: `src/app/landing/` (96 lines)
- wave 0: `src/app/landing/components/` (653 lines)
- wave 0: `src/app/login/` (246 lines)
- wave 0: `src/dashboardGuard.js` (252 lines)
- wave 0: `src/i18n/` (356 lines)
- wave 0: `src/instrumentation.js` (12 lines)
- wave 0: `src/lib/db/`, `src/lib/db/adapters/`, `src/lib/db/helpers/`, `src/lib/db/migrations/`, `src/lib/db/repos/`, tangled: one piece (3075 lines)
- wave 0: `src/lib/headroom/` (410 lines)
- wave 0: `src/lib/mcp/` (163 lines)
- wave 0: `src/lib/modelCatalog/` (244 lines)
- wave 0: `src/lib/network/` (523 lines)
- wave 0: `src/lib/oauth/constants/` (289 lines)
- wave 0: `src/lib/pxpipe/` (323 lines)
- wave 0: `src/lib/tunnel/shared/` (78 lines)
- wave 0: `src/lib/updater/` (210 lines)
- wave 0: `src/models/` (38 lines)
- wave 0: `src/shared/components/layouts/` (140 lines)
- wave 0: `src/shared/constants/` (1390 lines)
- wave 0: `src/shared/services/` (745 lines)
- wave 0: `src/sse/utils/` (99 lines)
- wave 0: `src/store/` (205 lines)
- wave 1: `cli/src/cli/tray/` (713 lines)
- wave 1: `cli/src/cli/utils/` (1049 lines)
- wave 1: `src/app/api/cli-tools/codewhale-settings/` (121 lines)
- wave 1: `src/app/api/cli-tools/copilot-settings/` (131 lines)
- wave 1: `src/app/api/cli-tools/crush-settings/` (133 lines)
- wave 1: `src/app/api/cli-tools/deepseek-tui-settings/` (142 lines)
- wave 1: `src/app/api/cli-tools/forge-settings/` (121 lines)
- wave 1: `src/app/api/cli-tools/grok-build-settings/` (138 lines)
- wave 1: `src/app/api/cli-tools/hermes-profiles/` (15 lines)
- wave 1: `src/app/api/cli-tools/omp-settings/` (159 lines)
- wave 1: `src/app/api/cli-tools/opencode-settings/` (249 lines)
- wave 1: `src/app/api/cli-tools/pi-settings/` (183 lines)
- wave 1: `src/app/api/cli-tools/smelt-settings/` (123 lines)
- wave 1: `src/app/api/usage/[connectionId]/claude-reset/` (34 lines)
- wave 1: `src/app/api/usage/[connectionId]/codex-reset-credits/` (134 lines)
- wave 1: `src/app/api/v1/` (1 lines)
- wave 1: `src/app/api/v1/models/[...model]/` (71 lines)
- wave 1: `src/lib/auth/` (570 lines)
- wave 1: `src/lib/oauth/`, `src/lib/oauth/providers/`, `src/lib/oauth/utils/`, tangled: one piece (4548 lines)
- wave 1: `src/lib/tunnel/cloudflare/` (573 lines)
- wave 1: `src/lib/tunnel/tailscale/` (920 lines)
- wave 1: `src/mitm/`, `src/mitm/cert/`, `src/mitm/dns/`, `src/mitm/handlers/`, tangled: one piece (3033 lines)
- wave 1: `src/shared/components/` (8715 lines)
- wave 2: `cli/src/cli/menus/` (2203 lines)
- wave 2: `open-sse/config/`, `open-sse/executors/`, `open-sse/executors/chatgpt-web/`, `open-sse/providers/`, `open-sse/providers/models/`, `open-sse/providers/registry/`, `open-sse/services/`, `open-sse/services/tokenRefresh/`, `open-sse/services/usage/`, `open-sse/shared/`, `open-sse/shared/qoder/`, `open-sse/translator/`, `open-sse/translator/concerns/`, `open-sse/translator/formats/`, `open-sse/translator/request/`, `open-sse/translator/response/`, `open-sse/utils/`, `src/lib/oauth/services/`, `src/lib/qoder/`, tangled: one piece (62873 lines)
- wave 2: `src/app/api/cli-tools/all-statuses/` (57 lines)
- wave 2: `src/lib/tunnel/` (51 lines)
- wave 3: `cli/src/cli/` (111 lines)
- wave 3: `open-sse/handlers/chatCore/` (935 lines)
- wave 3: `open-sse/handlers/embeddingProviders/` (217 lines)
- wave 3: `open-sse/handlers/fetch/` (328 lines)
- wave 3: `open-sse/handlers/imageProviders/` (1358 lines)
- wave 3: `open-sse/handlers/ttsProviders/` (1017 lines)
- wave 3: `open-sse/handlers/videoProviders/` (185 lines)
- wave 3: `open-sse/rtk/`, `open-sse/rtk/filters/`, tangled: one piece (2035 lines)
- wave 3: `src/lib/` (1493 lines)
- wave 3: `src/shared/utils/` (1329 lines)
- wave 4: `cli/cli.js` (847 lines)
- wave 4: `open-sse/handlers/` (2121 lines)
- wave 4: `open-sse/handlers/search/` (1469 lines)
- wave 4: `src/proxy.js` (69 lines)
- wave 4: `src/sse/services/` (1461 lines)
- wave 5: `open-sse/` (68 lines)
- wave 5: `src/sse/handlers/` (1693 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through cli/cli.js, cli/hooks/postinstall.js, cli/scripts/build-cli.js, cli/scripts/buildTrayArm64.js, open-sse/services/obscura.js, scripts/translate-readme.js, src/lib/oauth/utils/server.js, src/lib/updater/updater.js, src/mitm/manager.js, src/mitm/server.js. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (keep src/shared/hooks/): src/shared/hooks/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D3** (blocked cli/cli.js): cli/cli.js is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D4** (blocked cli/src/cli/tray/): cli/src/cli/tray/ is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D5** (blocked custom-server.js): custom-server.js is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D6** (blocked open-sse/services/): open-sse/services/ is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D7** (blocked scripts/): scripts/ is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D8** (blocked src/lib/pxpipe/): src/lib/pxpipe/ is blocked: Uses dynamic code (eval, new Function or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D9** (dependency next): Which crate replaces next (used by 136 units)?

> Research it against primary sources into rust/research/next.md before porting what uses it

**D10** (dependency open-sse): Which crate replaces open-sse (used by 46 units)?

> Research it against primary sources into rust/research/open-sse.md before porting what uses it

**D11** (dependency confbox): Which crate replaces confbox (used by 5 units)?

> Research it against primary sources into rust/research/confbox.md before porting what uses it

**D12** (dependency better-sqlite3): Which crate replaces better-sqlite3 (used by 4 units)?

> Research it against primary sources into rust/research/better-sqlite3.md before porting what uses it

**D13** (dependency node-machine-id): Which crate replaces node-machine-id (used by 4 units)?

> Research it against primary sources into rust/research/node-machine-id.md before porting what uses it

**D14** (dependency bcryptjs): Which crate replaces bcryptjs (used by 3 units)?

> Research it against primary sources into rust/research/bcryptjs.md before porting what uses it

**D15** (dependency dns): Which crate replaces dns (used by 3 units)?

> Research it against primary sources into rust/research/dns.md before porting what uses it

**D16** (dependency http2): Which crate replaces http2 (used by 3 units)?

> Research it against primary sources into rust/research/http2.md before porting what uses it

**D17** (dependency jose): Which crate replaces jose (used by 2 units)?

> Research it against primary sources into rust/research/jose.md before porting what uses it

**D18** (dependency @aws-sdk/credential-providers): Which crate replaces @aws-sdk/credential-providers (used by 1 unit)?

> Research it against primary sources into rust/research/@aws-sdk-credential-providers.md before porting what uses it

**D19** (dependency @node-saml/node-saml): Which crate replaces @node-saml/node-saml (used by 1 unit)?

> Research it against primary sources into rust/research/@node-saml-node-saml.md before porting what uses it

**D20** (dependency chalk-animation): Which crate replaces chalk-animation (used by 1 unit)?

> Research it against primary sources into rust/research/chalk-animation.md before porting what uses it

**D21** (dependency enquirer): Which crate replaces enquirer (used by 1 unit)?

> Research it against primary sources into rust/research/enquirer.md before porting what uses it

**D22** (dependency esbuild): Which crate replaces esbuild (used by 1 unit)?

> Research it against primary sources into rust/research/esbuild.md before porting what uses it

**D23** (dependency figlet): Which crate replaces figlet (used by 1 unit)?

> Research it against primary sources into rust/research/figlet.md before porting what uses it

**D24** (dependency gradient-string): Which crate replaces gradient-string (used by 1 unit)?

> Research it against primary sources into rust/research/gradient-string.md before porting what uses it

**D25** (dependency node-forge): Which crate replaces node-forge (used by 1 unit)?

> Research it against primary sources into rust/research/node-forge.md before porting what uses it

**D26** (dependency open): Which crate replaces open (used by 1 unit)?

> Research it against primary sources into rust/research/open.md before porting what uses it

**D27** (dependency ora): Which crate replaces ora (used by 1 unit)?

> Research it against primary sources into rust/research/ora.md before porting what uses it

**D28** (dependency socks-proxy-agent): Which crate replaces socks-proxy-agent (used by 1 unit)?

> Research it against primary sources into rust/research/socks-proxy-agent.md before porting what uses it

**D29** (dependency sql.js): Which crate replaces sql.js (used by 1 unit)?

> Research it against primary sources into rust/research/sql.js.md before porting what uses it

**D30** (dependency systray): Which crate replaces systray (used by 1 unit)?

> Research it against primary sources into rust/research/systray.md before porting what uses it

**D31** (dependency systray2): Which crate replaces systray2 (used by 1 unit)?

> Research it against primary sources into rust/research/systray2.md before porting what uses it

**D32** (dependency tls): Which crate replaces tls (used by 1 unit)?

> Research it against primary sources into rust/research/tls.md before porting what uses it

**D33** (dependency zustand): Which crate replaces zustand (used by 1 unit)?

> Research it against primary sources into rust/research/zustand.md before porting what uses it

**D34** (dependency @dnd-kit/core): Which crate replaces @dnd-kit/core (declared, no unit imports it)?

> Research it against primary sources into rust/research/@dnd-kit-core.md before porting what uses it

**D35** (dependency @dnd-kit/modifiers): Which crate replaces @dnd-kit/modifiers (declared, no unit imports it)?

> Research it against primary sources into rust/research/@dnd-kit-modifiers.md before porting what uses it

**D36** (dependency @dnd-kit/sortable): Which crate replaces @dnd-kit/sortable (declared, no unit imports it)?

> Research it against primary sources into rust/research/@dnd-kit-sortable.md before porting what uses it

**D37** (dependency @dnd-kit/utilities): Which crate replaces @dnd-kit/utilities (declared, no unit imports it)?

> Research it against primary sources into rust/research/@dnd-kit-utilities.md before porting what uses it

**D38** (dependency @monaco-editor/react): Which crate replaces @monaco-editor/react (declared, no unit imports it)?

> Research it against primary sources into rust/research/@monaco-editor-react.md before porting what uses it

**D39** (dependency @next/third-parties): Which crate replaces @next/third-parties (declared, no unit imports it)?

> Research it against primary sources into rust/research/@next-third-parties.md before porting what uses it

**D40** (dependency @xyflow/react): Which crate replaces @xyflow/react (declared, no unit imports it)?

> Research it against primary sources into rust/research/@xyflow-react.md before porting what uses it

**D41** (dependency marked): Which crate replaces marked (declared, no unit imports it)?

> Research it against primary sources into rust/research/marked.md before porting what uses it

**D42** (dependency material-symbols): Which crate replaces material-symbols (declared, no unit imports it)?

> Research it against primary sources into rust/research/material-symbols.md before porting what uses it

**D43** (dependency monaco-editor): Which crate replaces monaco-editor (declared, no unit imports it)?

> Research it against primary sources into rust/research/monaco-editor.md before porting what uses it

**D44** (dependency prop-types): Which crate replaces prop-types (declared, no unit imports it)?

> Research it against primary sources into rust/research/prop-types.md before porting what uses it

**D45** (dependency react): Which crate replaces react (declared, no unit imports it)?

> Research it against primary sources into rust/research/react.md before porting what uses it

**D46** (dependency react-dom): Which crate replaces react-dom (declared, no unit imports it)?

> Research it against primary sources into rust/research/react-dom.md before porting what uses it

**D47** (dependency recharts): Which crate replaces recharts (declared, no unit imports it)?

> Research it against primary sources into rust/research/recharts.md before porting what uses it

**D48** (tangled units): src/lib/db/, src/lib/db/adapters/, src/lib/db/helpers/, src/lib/db/migrations/, src/lib/db/repos/ import each other (3075 lines). Port them as one piece?

> Yes: one piece in wave 0, no glue between its parts

**D49** (tangled units): src/lib/oauth/, src/lib/oauth/providers/, src/lib/oauth/utils/ import each other (4548 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D50** (tangled units): src/mitm/, src/mitm/cert/, src/mitm/dns/, src/mitm/handlers/ import each other (3033 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D51** (tangled units): open-sse/config/, open-sse/executors/, open-sse/executors/chatgpt-web/, open-sse/providers/, open-sse/providers/models/, open-sse/providers/registry/, open-sse/services/, open-sse/services/tokenRefresh/, open-sse/services/usage/, open-sse/shared/, open-sse/shared/qoder/, open-sse/translator/, open-sse/translator/concerns/, open-sse/translator/formats/, open-sse/translator/request/, open-sse/translator/response/, open-sse/utils/, src/lib/oauth/services/, src/lib/qoder/ import each other (62873 lines). Port them as one piece?

> Yes: one piece in wave 2, no glue between its parts

**D52** (tangled units): open-sse/rtk/, open-sse/rtk/filters/ import each other (2035 lines). Port them as one piece?

> Yes: one piece in wave 3, no glue between its parts

