# cli-commands — cli/src/cli/commands/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/` (4 files) | n/a | local | no (n/a) | n/a — no crate for `connect.js` | PARTIAL |

Notes: Coverage-map fragment. 3 of 4 command files already have crates.
`connect.js` was re-assessed for this pass: `rust-anything bridge`
refuses it — `exports no functions` — because its only export shape is
`module.exports = { run, __test__: { parseArgs, normalizeServerUrl,
extractAuthCookie, maskKey, Cancelled, loadSavedPassword,
savedEnvPath } }` (connect.js:409): the pure helpers live **inside** the
`__test__` object, which export discovery does not flatten, and `run` is
IO. No JS source edit is allowed, so they cannot be recorded.

Portable-but-unreachable candidates inside `__test__` (~30 LOC total):

| Function | Lines | Verdict |
|---|---|---|
| `normalizeServerUrl` | 82-88 | portable (`new URL` origin extraction) — trapped in `__test__` |
| `maskKey` | 90-94 | portable — trapped in `__test__` (distinct from utils `maskKey`) |
| `extractAuthCookie` | 156-163 | needs a Headers-like arg (`getSetCookie()`/`get()`) — methods cannot cross the JSON wire; effectively js_only |
| `parseArgs` | 52-80 | js_only — reads `process.env.NINE_ROUTER_PASSWORD` + `os.hostname()` (same class as xaiVideo `parseArgs`) |
| `loadSavedPassword` / `savedEnvPath` | 97-117 | js_only — fs + env |
| `Cancelled` | 129 | error class — js_only |

Unexported helpers (`needsModel` :191, `fetchServerModels`, `request`,
`login`, `getOrCreateApiKey`, `run`) are IO/orchestration — stay JS.

| File | Crate | Status |
|---|---|---|
| `connectTools.js` | `rust/cli-cmd-connectTools` | ported |
| `show.js` | `rust/cli-cmd-show` | ported |
| `xaiVideo.js` | `rust/cli-cmd-xaiVideo` | ported |
| `connect.js` | — | js_only (bridge cannot see `__test__` members) |
