# cowork-mcp-tools — src/app/api/cli-tools/cowork-mcp-tools/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/cowork-mcp-tools/` (`POST` js_only) | n/a (Next.js route) | local | no (pending enable) | record impossible; gate fails only on `behavior` (no cases) | PARTIAL |

Notes: Single Next.js route handler — `POST` validates `url`, applies SSRF guard (`assertPublicUrl` unless `isLocalRequest`), then `probeMcp()` does a 3-step MCP `fetch` handshake (initialize → notifications/initialized → tools/list) with `AbortController` 8s timeout and SSE parsing. All IO-bound → `POST` is `js_only`. `record` impossible: `next/server` unresolvable by plain Node (Next 16). Gate: all pass except `behavior`. Enable safe later.
