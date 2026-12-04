# oauth-kiro-auto-import — src/app/api/oauth/kiro/auto-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/auto-import/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 132-LOC route
(`src/app/api/oauth/kiro/auto-import/route.js`). Sole export `GET`
(route.js:12) scans `~/.aws/sso/cache` (`fs/promises` readdir/readFile)
for a `refreshToken` starting `aorAAAAAG` — `kiro-auth-token.json`
first, then every `.json` (route.js:14-63). For IDC tokens it resolves
`clientId`/`clientSecret` from the `clientIdHash`-named registration
file (route.js:79-91) and reads Kiro IDE `profile.json` from two
candidate paths (`%APPDATA%/Kiro/...` and `~/.config/Kiro/...`,
route.js:97-100), normalizing the ARN region to `us-east-1` via regex
(route.js:107). Returns `{found, refreshToken, clientId, clientSecret,
region, authMethod, profileArn, source}`.

All fs/env IO — js_only. The interesting pure-ish bits (token prefix
check, ARN region rewrite, candidate path list) are embedded in the
handler, not exported; extract to a lib unit first if ever needed.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
