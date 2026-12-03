# muse-web — open-sse/executors/muse-web/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/muse-web/` (`fillInputScript`, `attachFileScript`, `fetchAsBase64Script`, `parseCookiePairs`, `cookieHeaderOf`, `missingSessionCookies`, `toMuseCookies` ported; `messageTurns`, `flattenMessages`, `renewSession` + 4 error classes js_only) | behavioral-spec/04-core-engine (no dedicated muse-web spec — executor glue) | local | no (pending enable) | diff 281/281 (18 throws), gate pass | RUST_PASS |

Notes: dom.js in-page script builders ported verbatim (UTF-16 units + a
full JSON.stringify engine with lone-surrogate `\uXXXX` escapes — same
helper set as `aws-credentials`/`account-fallback`). session.js pure cookie
fns ported; `renewSession` stays js_only (fetch + `crypto.randomUUID`).
`prompt.js` exports marked js_only — already RUST_PASS via
`rust/muse-web-prompt` (JS already delegates; no duplicate port). Error
classes js_only (bridge limitation: extends Error). Uncovered lines are all
inside js_only fns/classes. `enable` is safe for the 7 ported exports.
