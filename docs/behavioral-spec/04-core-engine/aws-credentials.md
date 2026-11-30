# `open-sse/shared/awsCredentials.js` — AWS credential mode + region resolution (partial port)

Source: `js/9router/open-sse/shared/awsCredentials.js` (309 lines, 4 exports).
Port: `rust/aws-credentials` (`awscrendentials-rs` N-API crate).
Adapter: `awsCredentials.js` delegates `detectCredentialMode` +
`resolveRegion` to `rust/aws-credentials/index.cjs`; `resolveAwsCredentials`
+ `clearAwsCredentialCache` stay in JS (see below) and call the Rust-backed
exports internally.
Original kept at `open-sse/shared/.awsCredentials.orig.js` (parity oracle).

Consumers: `open-sse/executors/bedrock.js` (SigV4 signing per request),
`tests/unit/aws-credentials.test.js`.

Two credential modes: `static` (connection carries `apiKey` = secret access
key + `providerSpecificData.accessKeyId`, optional `sessionToken`) and
`profile` (connection names a local AWS profile resolved through the
lazily-imported `@aws-sdk/credential-providers`, which is what makes
`aws sso login` work).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `detectCredentialMode(credentials)` | `credentials?.providerSpecificData \|\| {}`; truthy `.profile` → `"profile"`, else `"static"`. A named profile wins over stray static keys. | **Ported** |
| `resolveRegion(credentials, env = process.env)` | Candidates evaluated left-to-right, first **truthy** raw value wins: `providerSpecificData.region` → `env.AWS_REGION` → `env.AWS_DEFAULT_REGION` → built-in `"us-east-1"`. `env` reads are **not** optional-chained — a nullish `env` throws the `AWS_REGION` property-read TypeError. String values are `.trim()`ed; non-strings pass through untrimmed. Validated against `/^[a-z0-9][a-z0-9-]{0,30}$/` (hostname-injection guard — the region is interpolated into the Bedrock request host). Failure throws `Invalid AWS region ${JSON.stringify(rawRegion)} from ${source}. A region looks like "us-east-1": …` where `source` names where the bad value came from; `JSON.stringify` errors (BigInt, circular, lone-surrogate `toJSON` throw) propagate. | **Ported** |
| `resolveAwsCredentials(credentials, opts)` | Async. `detectCredentialMode` + `resolveRegion` (both Rust via the adapter), then static path returns `{accessKeyId, secretAccessKey, sessionToken, region, mode:"static", expiresAt:null}` — uncached by design. Profile path validates `AWS_PROFILE_PATTERN`, lazily imports `@aws-sdk/credential-providers`, resolves via `fromIni({profile})()` under `AWS_CREDENTIAL_RESOLVE_TIMEOUT_MS`, caches `{promise}` in-flight then `{credentials, expiresAt}` in a module Map keyed `profile:<name>`; failures are never cached; `computeExpiresAt` subtracts `AWS_CREDENTIAL_REFRESH_LEAD_MS` or adds `AWS_CREDENTIAL_NO_EXPIRY_TTL_MS` floor when no expiry. | **JS-only** — async + Map cache + lazy SDK import + test seams (`loadCredentialProviders`, `now`, `log`) cannot cross the wire; kept in the adapter verbatim, calling the Rust-backed mode/region. |
| `clearAwsCredentialCache()` | `credentialCache.clear()` test seam. | **JS-only** (trivial Map clear). |

## Port notes

- `env` parameter is a required `Value` (not `Option`) in the Rust
  signature: serde conflates JSON `null` with an absent argument, and
  `null` env must throw (JS reads `env.AWS_REGION` unguarded) while absent
  env means `process.env`. The wire encodes absent/`undefined` env as
  `{"$undefined":true}` → the port reads the live process environment via
  `std::env`, matching `process.env`.
- `JSON.stringify(rawRegion)` inside the error message uses a faithful
  `js_json_write` — lone surrogates are emitted as `\uD8xx` escapes and
  `$utf16` markers revive, so e.g. `"lone\uD800x"` stringifies byte-exact.
- Errors recorded by `rust-anything` store bare `err.message`; the port
  raises plain `Error`s whose messages match V8's (no `TypeError:`
  prefix — `index.cjs` retypes them).

## Evidence

- `rust-anything record` (oracle `.awsCredentials.orig.js`): **940 cases**
  (447 throws; 57 detectCredentialMode + 883 resolveRegion).
- `rust-anything diff`: **940/940** recorded cases match.
- `parity-manual.mjs`: **1941 pass / 0 fail** (inputs.jsonl replay +
  credentials×env edge matrices + live-`process.env` cases).
- `fuzz-parity.mjs`: **30000 pass / 0 fail** random credentials/env.
- `rust-anything gate`: **all pass** (fmt, clippy, tests, unsafe comments,
  lockfile, ported, size 0.7x, error cases, panics, build, api, behavior).
- Consumer tests: `tests/unit/aws-credentials.test.js` **27/27 pass**
  (covers static + profile-mode resolution, cache, timeouts, invalid
  profile/region rejection — all through the adapter).
