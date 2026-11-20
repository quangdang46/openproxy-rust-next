# Cline auth helpers (`open-sse/shared/clineAuth.js`)

Status: **RUST_PASS** — `rust/cline-auth` crate, N-API via `index.cjs`.

## Contract

- `getClineAccessToken(token)`: non-string → `""`; trim; `workos:` prefix
  (case-insensitive) passes through; WorkOS JWT shape
  `/^eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+/` gets `workos:` prefixed; ClinePass
  API keys (`clp_…`) pass verbatim (prefixing → upstream 401).
- `getClineAuthorizationHeader(token)`: `Bearer <accessToken>` or `""`.
- `buildClineHeaders` stays JS: reads `process.platform`, `process.version`,
  `package.json` version — runtime/env-bound, composes the ported helpers.

## Verification

- Recorded diff: 24/24. Manual parity: 34/34 (JWT shapes, workos casing,
  clp_ keys, non-string inputs).
- fmt/clippy/test clean; `tests/unit/cline-auth.test.js` 4/4 pass.
