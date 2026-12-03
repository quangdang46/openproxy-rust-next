# web-login — src/app/api/providers/web-login/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/web-login/` (`GET`,`POST`,`DELETE` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: All exports do provider-connection DB writes (create/update/deleteProviderConnection), interactive browser login sessions (startWebLogin/getWebLoginStatus/cancelWebLogin/listWebLoginProfiles) and fetchWebIdentity network probes. Cookie never returns to client. Nothing portable; enable is a no-op.
