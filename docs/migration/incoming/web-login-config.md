# web-login-config — open-sse/services/webLoginConfig.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/webLoginConfig.js` (`getWebLoginConfig`, `listWebLoginProviders`; `WEB_LOGIN_CONFIGS` data) | behavioral-spec/04-core-engine | local | no (pending enable) | n/a — no crate yet | BLOCKED (port candidate, small) |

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
