# kiro-import-cli-proxy — src/app/api/oauth/kiro/import-cli-proxy/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/import-cli-proxy/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `POST` calls `createProviderConnection` (SQLite write of OAuth tokens)
+ `normalizeKiroExternalIdpAuth` + `NextResponse` — `js_only` per ADR-0003.
The pure normalization lives in `src/lib/oauth/kiroExternalIdp` (already
ported in `rust/kiro-external-idp`, PARTIAL there). Nothing portable here.
