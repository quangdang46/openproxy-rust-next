# api-mcp-plugin-message — src/app/api/mcp/[plugin]/message/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/mcp/[plugin]/message/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `POST` — findPlugin/sendToChild stdio bridge to MCP child
processes + request.json. All IO-bound, js_only. Gate fails only on the
non-empty-recording check; nothing portable exists.
