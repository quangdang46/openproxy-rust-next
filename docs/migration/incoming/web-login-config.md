# web-login-config — open-sse/services/webLoginConfig.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/webLoginConfig.js` (`getWebLoginConfig`, `listWebLoginProviders`; `WEB_LOGIN_CONFIGS` data) | behavioral-spec/04-core-engine | local | yes | diff 57/57, gate pass | RUST_PASS |

## Crate status (`rust/web-login-config`)

The crate now exists: `src/port.rs` ports both exports + the
`WEB_LOGIN_CONFIGS` data. Re-recorded 2026-12-04 with `--inputs
inputs-extra.jsonl` (44 curated args: all 6 provider ids, every
`Object.prototype` member name, array-coercion hit `["grok-web"]`, and
bigint/date/$function/$undefined edge args) → 57 cases. The port now
reproduces the full JS property-read semantics the assessment flagged:
function-valued props (`deepseek-web.validateToken`, uc-web
`validateCookie`) serialize as `{"$function": name}` markers, and
inherited `Object.prototype` members resolve (`"constructor"` →
`{"$function":"Object"}`, `"__proto__"` → `{}`, etc.) — same precedent as
`rust/video-providers`. `web_login_config.node` rebuilt; diff 57/57;
`rust-anything gate` all-pass. The JS module does not yet delegate to
`rust-runtime/` — enable pending; only consumer is `webLogin.js` (browser
IO, stays JS). Caveat for enable: callers needing the actual validator
functions must stay on the JS side — the port returns `$function`
markers, matching the recorded oracle.

---

# Original assessment (pre-crate)

Notes: 86 LOC, zero imports — fully self-contained. Flagged "portable
candidate" in `open-sse-services.md`; confirmed.

- `WEB_LOGIN_CONFIGS` (:10-78) — static map for 6 providers
  (`grok-web`, `chatgpt-web`, `gemini-web`, `muse-web`, `deepseek-web`,
  `uc-web`): loginUrl, cookieDomain, tokenSources array
  (`{type:"cookie"|"localStorage", name, optional?, validateCookie?}`),
  plus `credentialFrom`/`validateToken` on deepseek-web.
- `getWebLoginConfig(providerId)` (:80) — `WEB_LOGIN_CONFIGS[id] || null`.
  NOTE: plain object lookup → inherited `Object.prototype` members
  (`"constructor"`, `"toString"`, `"__proto__"`) return truthy prototype
  values, matching `image-providers`/`video-providers` crate precedent —
  port must reproduce JS property-access semantics.
- `listWebLoginProviders()` (:84) — `Object.keys` → 6 ids.

Caveat for bridge: two config entries carry function-valued props
(`deepseek-web.validateToken` arrow fn :52-61, `uc-web` `validateCookie`
:74) — they serialize as `{"$function":...}` markers like adapter crates;
the validators themselves (`value.length >= 20`, `Number(value) > 0`)
are tiny pure fns that could be ported if the JS side calls them through
the marker (check how `webLogin.js` consumes them before enable).

Recommendation: cheap bridge (~40 LOC portable surface incl. data);
low priority — only consumer is `webLogin.js` (browser IO, stays JS).
