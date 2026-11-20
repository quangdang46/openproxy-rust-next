# CommandCode request headers (`open-sse/shared/commandCodeHeaders.js`)

Status: **RUST_PASS** (partial) — `rust/commandcode-headers` crate, N-API.

## Contract

- `slugifyPath(value)` — ported: `String(value ?? "")` coercion,
  @sindresorhus/slugify transliteration table, NFD decomposition +
  U+0300–U+036F strip, four-pass decamelize, lowercase, `[^a-z0-9]+`→`-`,
  dash trim.
- Stays JS: `toCommandCodeSessionUuid` (node:crypto sha256/randomUUID),
  `COMMAND_CODE_WORKING_DIR`/`COMMAND_CODE_PROJECT_SLUG` (process.cwd at
  module load), `buildCommandCodeHeaders` (PROVIDERS registry + randomUUID).
  These compose the ported `slugifyPath`.

## Verification

- Recorded diff: 12/12. Manual parity: 20/20 incl. Unicode edge cases
  (İstanbul, Ærøskøbing, emoji, ligatures, decamelize chains, non-strings).
- `tests/unit/commandcode-headers.test.js` 18/18 pass; fmt/clippy/test clean.
