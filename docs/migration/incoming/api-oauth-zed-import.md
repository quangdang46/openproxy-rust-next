# api-oauth-zed-import — src/app/api/oauth/zed/import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/zed/import/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Sole export `POST` (`route.js:15`) — `request.json()`,
`fetchZedAuthenticatedUser` network call, `randomUUID`,
`createProviderConnection` DB write, `NextResponse.json`. All IO → js_only.
Zed auth helpers live in `open-sse/shared/zedAuth.js` (already RUST_PASS as
crate `zed-auth`). `exports: []`; Err stub keeps bindings compiling. Gate
fails only on `recording`/`behavior` (0 portable exports).
