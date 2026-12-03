# oauth-constants — src/lib/oauth/constants/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/oauth/constants/` (`getOAuthClientMetadata`, `assertValidAwsRegion` ported; all `*_CONFIG`/`PROVIDERS`/`XAI_*` constants stay JS — data assembled from provider registry at import) | behavioral-spec (oauth constants; no dedicated spec file) | local | no (pending enable) | diff 30/30, gate pass | RUST_PASS |

Notes: 30 recorded cases (17 hand-written `--inputs` covering valid/invalid AWS regions + non-strings; 25 error-path). `getOAuthPlatformEnum` inlined into `getOAuthClientMetadata`: Node `platform()`→`env::consts::OS` (macos/linux/windows→5), `arch()` arm64→`aarch64`. `AWS_REGION_PATTERN` ported without regex (`/^[a-z]{2}-[a-z]+-\d{1,2}$/`). Module constants are not function exports so the bridge never listed them — consumers keep importing them from JS.
