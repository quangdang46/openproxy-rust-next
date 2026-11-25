# `open-sse/services/tokenRefresh.js` — refresh-error helpers + credential shaping

Source: `js/9router/open-sse/services/tokenRefresh.js` (284 lines, 9 exports +
re-exports).
Port: `rust/token-refresh` (`tokenrefresh-rs` N-API crate).
Adapter: `tokenRefresh.js` delegates the 4 pure sync exports; provider refresh
dispatch, vertex token minting, and retry orchestration stay JS-side.

Consumers: `src/app/api/usage/[connectionId]/route.js`,
`src/sse/services/backgroundTokenRefresh.js`,
`open-sse/services/oauthCredentialManager.js`, `src/sse/services/tokenRefresh.js`.

## Exports

| Export | Behavior |
|---|---|
| `isUnrecoverableRefreshError(result)` | `result && typeof result === "object" && result.error ∈ {unrecoverable_refresh_error, refresh_token_reused, invalid_request, invalid_grant}` — **ported**. |
| `getRefreshLeadMs(provider)` | `REFRESH_LEAD_MS[provider]` → `REFRESH_LEAD_MS.kimi` for `"kimi-coding"` → `TOKEN_EXPIRY_BUFFER_MS` (300000) — **ported**. |
| `parseVertexSaJson(apiKey)` | `typeof === "string"` → `JSON.parse` → service-account shape check → parsed object or `null` — **ported** (split design below). |
| `formatProviderCredentials(provider, credentials, log)` | `PROVIDERS[provider]` gate + per-provider field selection — **ported** (warn stays JS). |
| `getAccessToken` / `refreshTokenByProvider` / `getAllAccessTokens` / `refreshWithRetry` / `refreshVertexToken` | **js_only** — async provider dispatch (network), jose JWT + fetch + `vertexTokenCache` Map + `Date.now()`, JS-callback retry loop with `setTimeout`. |
| re-exported `refresh*Token` / `classifyOAuthRefreshError` | **js_only** — live in `services/tokenRefresh/providers.js` (separate unit). |

## Ported semantics (V8-faithful)

### `isUnrecoverableRefreshError`

- The `&&` chain returns the **falsy input itself** — `0`, `""`, `null`,
  `false`, `NaN`, `undefined` pass through unchanged (not `false`).
- Truthy non-`"object"` typeof → `false`.
- `result.error` strict-`===` against 4 literals; unit-faithful for `$utf16`
  strings; non-string `error` never matches. Arrays/Map/Set/Date/TypedArray
  markers have no `.error` → `false`.

### `getRefreshLeadMs`

- `REFRESH_LEAD_MS[provider]` uses `ToPropertyKey` coercion (numbers, bools,
  null, arrays, objects → their JS string forms).
- Own keys (8-entry snapshot): `antigravity 300000`, `claude 14400000`,
  `codex 600000`, `grok-cli 300000`, `iflow 86400000`, `kimi 300000`,
  `minimax-code 600000`, `minimax-code-global 600000`.
- **Prototype-chain lookups are real**: `REFRESH_LEAD_MS["constructor"]` →
  `Object` (function), `["__proto__"]` → `Object.prototype`, `["toString"]` →
  function — all truthy → **returned as-is**, not the fallback. The port
  emits `{"$aliasproto": name}` and `index.cjs` revives the real
  `Object.prototype` member.
- `"kimi-coding"` (strict `===`) falls back to `REFRESH_LEAD_MS.kimi`.
- Everything else → `300000`.

### `parseVertexSaJson` — split design

- `index.cjs` performs `typeof apiKey !== "string" → null` and
  `JSON.parse` in real JS — **exact V8 parse semantics** for free
  (lone `\uXXXX` surrogate escapes, `1e999` → `Infinity`, duplicate keys,
  `__proto__` keys, trailing garbage → `null`).
- Rust `parseVertexSaJsonValue` validates: `parsed.type === "service_account"`
  (strict, unit-faithful) AND truthy `client_email` && `private_key` &&
  `project_id` → returns the parsed object **unchanged** (all fields,
  insertion order, `$utf16`/`$num` markers round-trip).
- `parsed.type` on `null` throws inside the JS `try` → caught → `null`;
  the port returns `null` directly (equivalent).
- Non-object parses (`5`, `"str"`, `true`, `[]`) → `null`.

### `formatProviderCredentials`

- Gate: `PROVIDERS[provider]` truthiness = own key (103-entry snapshot) OR
  `Object.prototype` member name — `"constructor"`, `"__proto__"`,
  `"toString"`, etc. all pass the gate and hit the `default` case.
- `switch (provider)` uses strict `===` → only real strings match cases;
  `ToPropertyKey`-equal non-strings (e.g. `["gemini"]`) take `default`.
- Shapes (literal key order preserved):
  - `gemini` → `{apiKey, accessToken, projectId}`
  - `claude`, `codex`, `iflow`, `openai`, `openrouter`, `xai`, `grok-cli` → `{apiKey, accessToken}`
  - `antigravity`, `gemini-cli` → `{accessToken, refreshToken, projectId}`
  - default → `{apiKey, accessToken, refreshToken}`
- Field reads throw V8 TypeErrors on nullish `credentials`
  (`Cannot read properties of null/undefined (reading '<firstField>')`) —
  the first-read field name differs per shape (`accessToken` for
  antigravity/gemini-cli, `apiKey` otherwise).
- Missing fields → own-props with `undefined` (codec `$undefined` preserves
  `'apiKey' in obj` semantics).
- **`log?.warn?.` side effect stays in the adapter**: port returns `null`
  for unknown providers; the JS wrapper emits the warn with the original
  template-literal coercion, then returns `null`.

## Wire/codec notes

- Standard marker codec plus `$aliasproto` (already in `index.cjs`) for
  inherited `Object.prototype` member returns.
- `TypeError: `-prefixed port errors are restored to real `TypeError`s by
  `callRust` in the adapter and by `index.cjs` for `parseVertexSaJson`.
- **Limitation**: objects with custom `toString`/`valueOf`/`Symbol.toPrimitive`
  cannot cross the wire — `ToPropertyKey` coercion sees `"[object Object]"`.
  Real callers pass provider-id strings; documented in `rust-anything.json`.

## Verification

- Recorded diff: **1161/1161** cases (38 throws — nullish-credentials
  TypeErrors included).
- Manual parity: **1504/1504** curated + **20000/20000** fuzz
  (`parity-manual.mjs`, `fuzz-parity.mjs`).
- Adapter parity: **1161/1161** recorded cases through the live
  `tokenRefresh.js` adapter vs preserved `.tokenRefresh.orig.js`.
- Consumer tests: `token-refresh-dispatch`, `xai-tokenRefresh`,
  `background-token-refresh`, `vertex-location` pass; `token-refresh-generic`
  7 fails are **pre-existing env issues** (identical with the original
  stashed — fetch-mock/undici, unrelated to the ported surface).
- `cargo fmt` / `clippy --all-targets` / `cargo test` clean.
