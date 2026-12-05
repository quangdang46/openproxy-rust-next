# Video core config and secret sanitization

Scope: the two portable exports of `js/9router/open-sse/handlers/videoCore.js`
migrated to `rust/video-core` (`video-core-rs`). Verified against
`cases.jsonl` (115 recorded cases) and the JS sources below.

## `getVideoConfig(provider)` — VERIFIED / RUST_PASS

- **Source**: `open-sse/handlers/videoCore.js:17-22` reads
  `PROVIDER_MEDIA[provider]?.videoConfig || null`; the JS wrapper delegates
  to Rust (`videoCore.js:18-22`).
- **Registry evidence**: `PROVIDER_MEDIA` is filled from `REGISTRY`
  (`open-sse/providers/index.js:23-40`); exactly seven entries declare
  `videoConfig`: `grok-web:20`, `muse-web:23`, `openrouter:71`,
  `uc-web:15`, `veoaifree-web:17`, `vertex:40`, `xai:44` (files under
  `open-sse/providers/registry/`).
- **Values**: executor-only entries are `{ executorDriven: true }`;
  `openrouter` adds `baseUrl: https://openrouter.ai/api/v1/videos` plus
  `HTTP-Referer`/`X-Title` headers; `vertex` and `xai` carry only their
  base URLs. Unknown keys (including case variants and non-string values
  coerced via JS property keys) return `null`.
- **Rust**: `video_config(&str) -> Option<VideoConfig>`;
  `VideoConfig::to_value()` reproduces the JS objects. Property-key
  coercion of non-string JS inputs stays in `napi-compat`.
- **Oracle**: 12/12 recorded cases replay (all `null`), 0 mismatches.

## `sanitizeSecrets(text, credentials = null)` — VERIFIED / RUST_PASS

- **Source**: `open-sse/handlers/videoCore.js:96-102`; called with error
  text at `:92` and by xAI tests
  (`js/9router/tests/unit/xai-video-core.test.js:287-299`).
- **Original implementation**: the port in `rust/video-core/src/port.rs`
  (generated against the JS original) applies
  `/Bearer\s+[A-Za-z0-9._~+/=-]{8,}/gi` → `Bearer [redacted]`, then
  `String(text).split(secret).join("[redacted]")` for each of
  `accessToken`, `refreshToken`, `apiKey` when it is a string of at least
  8 UTF-16 units. Falsy `text` passes through unchanged.
- **Rust**: `sanitize_text(&str, &SecretStrings)` reproduces this for
  well-formed text (JS whitespace set, case-insensitive prefix, 8-char
  token threshold, replacement order). Non-string JS inputs, marker
  values and lone surrogates are handled by `napi-compat` only.
- **Oracle**: 103 recorded cases, of which the plain-string subset
  replays; number text, marker/undefined-credential and JS-coercion
  cases are skipped and counted by `tests/recorded.rs` (4/115 overall
  replayed, 111 skipped, 0 mismatches).

## `handleVideoProxyCore(...)` — JS_ONLY (unchanged)

`open-sse/handlers/videoCore.js:147` owns `fetch`, `AbortSignal`, token
refresh, response construction and executor-driven generation (`:24-96`).
It calls the migrated `getVideoConfig`/`sanitizeSecrets` at `:100` and
`:173`; the proxy itself has no Rust binding. `VIDEO_ACTIONS` (`:16`) is a
JS `Set`, not an exported function. This split is recorded as `js_only`
in `rust/video-core/rust-anything.json`.

## Divergences (INTENTIONAL_CHANGE candidates)

- Typed APIs accept Rust strings only; JS `String(v)` coercion
  (`[] → ""`, `["a",1] → "a,1"`, `{} → "[object Object]"`, falsy passthrough)
  is confined to the compat bridge.
- `$undefined`/`$utf16`/`$num`/etc. JSON markers are wire artifacts.
- Rust iterates `char`s; the JS regex iterates UTF-16 units. The token
  class is ASCII-only and JS whitespace is preserved, so well-formed
  Unicode text is unaffected; lone surrogate handling stays in the bridge.
