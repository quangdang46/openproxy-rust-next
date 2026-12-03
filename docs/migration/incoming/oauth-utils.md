# oauth-utils — src/lib/oauth/utils/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/oauth/utils/` (`generateCodeChallenge`, `success`, `error`, `info`, `warn`, `gray`, `printSection`, `printKeyValue`, `printList`) | behavioral-spec (oauth utils) | local | no (pending enable) | diff 330/330, gate pass | RUST_PASS |

Notes: 330 recorded cases, 0 dropped; held-out fresh + perturbed inputs all
match; fmt/clippy/build/lockfile/advisories green. `generateCodeChallenge`
ports SHA-256→base64url (sha2 crate) including Node `ERR_INVALID_ARG_TYPE`
message shapes for non-string inputs. Chalk-based color fns degrade to plain
text at chalk level 0, matching recorded stdout.

js_only (43 exports, per `rust-anything.json`): all IO/crypto/console-bound
exports — `generateState`, `generateCodeVerifier`, `generatePKCE`,
`waitForCallback`, `startLocalServer`, session register/get/clear/proxy
functions, `showSuccess`, `showLoading`, Zed credential readers
(`detectIdeInstalled`, `resolveZedCredentialsUrl`, `readZedSystemId`,
`readZedIdeCredentials`, `getZedGlobalDbPaths`), `spinner`,
`getXiaomiMimoSessionStatus`, `showBanner`/`showSimpleBanner` (need
`figlet`/`gradient-string`/`chalk-animation`, absent from
`js/9router/node_modules` — record exits on import; needed `--allow-dropped`
or export removal).
