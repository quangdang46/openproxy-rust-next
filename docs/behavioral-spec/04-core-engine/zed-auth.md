# `open-sse/shared/zedAuth.js` — Zed provider auth helpers (pure slice)

Source: `js/9router/open-sse/shared/zedAuth.js` (437 lines, 15 exports).
Port: `rust/zed-auth` (`zedauth-rs` N-API crate, ~1265 lines — most of the
size is the JS-semantics engine: `Buffer.from` object coercion,
`ToNumber`/`ToString`/`ToPropertyKey`, WHATWG-URL query parsing,
a `JSON.parse` fallback for lone-surrogate escapes).
Adapter: `zedAuth.js` delegates the 6 pure functions to
`rust/zed-auth/index.cjs`; RSA keygen/decrypt, fetch, caching, and URL
constants stay JS. Original kept at `.zedAuth.orig.js` for parity
harnesses.

Consumers: Zed provider executor/registry paths that call
`encodeZedPrivateKeyVerifier` (OAuth `codeVerifier` slot),
`parseZedCallbackPayload` (native-app sign-in callback),
`buildZedUserAuthHeader` (`Authorization` header),
`resolveZedOrganizationId` (org selection), `mapZedModel`
(`GET /models` catalog mapping).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `encodeZedPrivateKeyVerifier(privateKeyPem)` | `` `zed-rsa-pkcs1:${Buffer.from(v).toString("base64url")}` `` — full `Buffer.from` coercion: strings → UTF-8, `$buffer`/`$bytes` markers → raw bytes, arrays/array-likes → per-element `ToUint8` (`ToNumber` then `& 0xff`; non-numbers → 0), objects with `valueOf`/`length`/`type:'Buffer'+data` handled per Node `fromObject`; anything else → `TypeError: The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received <desc>` where `<desc>` reproduces Node's inspect-style `ERR_INVALID_ARG_TYPE` formatting (`an instance of X` via `constructor.name`, `type number (-0)`, `type string`, …). | **Ported** |
| `decodeZedPrivateKeyVerifier(verifier)` | `String(verifier \|\| "")`; missing `zed-rsa-pkcs1:` prefix → `Error: Missing Zed private key verifier; restart the login flow`. Payload → `Buffer.from(s, "base64url").toString("utf8")` — Node's base64 decoder skips non-alphabet bytes, treats `=` as a **hard stop**, and accepts both `+/` and `-_` alphabets; invalid UTF-8 → U+FFFD. | **Ported** |
| `parseZedCallbackPayload(input)` | `String(input \|\| "").trim()` (JS `trim` incl. U+FEFF); empty → `Error: Missing Zed callback URL`. Then `JSON.parse` first — a hand-rolled fallback parser accepts lone `\uD800`-`\uDFFF` escapes that `JSON.parse` allows but serde_json rejects (surrogates preserved via `$utf16` markers). On parse failure: `new URL(raw)` (WHATWG), else wrap `raw.slice(indexOf("?")+1)` / `raw.replace(/^\?/,"")` as `http://127.0.0.1/?<query>` and parse that; total failure → `Error: Invalid Zed callback URL`. Query pairs → `data` map (last wins, `URLSearchParams` percent-decoding). `data === null` → `TypeError: Cannot read properties of null (reading 'user_id')` surfaces before the friendly error. `user_id\|\|userId`, `access_token\|\|accessToken\|\|token` — first truthy else last candidate; both must be truthy → else `Error: Zed callback must include user_id and access_token`. Returns `{userId: String(...), encryptedAccessToken: String(...)}`. | **Ported** |
| `buildZedUserAuthHeader(credentials)` | `psd = credentials?.providerSpecificData \|\| {}`; `userId = psd.userId \|\| credentials?.userId`; `accessToken = credentials?.accessToken \|\| credentials?.apiKey`. Either falsy → `Error: Zed credential is missing userId or accessToken`. Returns `` `${userId} ${accessToken}` `` via JS string coercion. | **Ported** |
| `resolveZedOrganizationId(credentials, userInfo = null)` | `explicit = normalizeOrganizationId(psd.organizationId \|\| psd.defaultOrganizationId)`; truthy → return. Then `userInfo?.default_organization_id \|\| userInfo?.defaultOrganizationId` normalized likewise. Then `orgs = userInfo?.organizations \|\| []`; `org = orgs.find(item => item?.is_personal) \|\| orgs[0]`; return `normalizeOrganizationId(org?.id)`. `normalizeOrganizationId`: falsy → `""`; string → itself; object → `id[0]` if string else `id.id` if string else `String(v)`; other → `String(v)`. Non-array truthy `organizations` (plain object, Map, Set) → `TypeError: orgs.find is not a function`; `$bytes`/`$buffer` (Uint8Array/Buffer) → `.find` exists but elements are numbers → `org?.id` undefined → `""`. | **Ported** |
| `mapZedModel(model)` | `id = normalizeZedModelId(model?.id)` (same shape as `normalizeOrganizationId`); empty → `null`. Else fixed-shape object: `id`, `name` (`display_name \|\| displayName \|\| id`, truthy-gated), `provider` passthrough (may be `undefined`), `isLatest`/`supports*`/`isDisabled` = `!!prop`, `contextLength`/`contextLengthInMaxMode`/`maxOutputTokens`/`supportedEffortLevels`/`disabledReason` via `??` chains (nullish falls through; `supportedEffortLevels` defaults `[]`, `disabledReason` defaults `null`). | **Ported** |
| `createZedNativeAuthData`, `decryptZedAccessToken` | RSA-2048 keygen (`crypto.generateKeyPairSync`), PKCS#1 v1.5/OAEP decrypt with OpenSSL error-message fidelity, `�` garbage-detection heuristic. | **JS kept** (crypto-bound; `instanceof`/error text can't cross the wire) |
| `fetchZedAuthenticatedUser`, `fetchZedLlmToken`, `zedLlmFetch`, `resolveZedModels`, `shouldRefreshZedLlmToken`, `clearZedCaches` | `fetch`/`Response` objects, `Date.now()` TTL caches (`llmTokenCache`, `modelCache`, `modelInflight`), `proxyAwareFetch`. | **JS kept** (I/O + wall-clock + Response shape) |
| `PRIVATE_KEY_PREFIX`, `LLM_TOKEN_TTL_MS`, `MODEL_CACHE_TTL_MS`, `ZED_*` URL/header constants | String/number constants consumed by the js_only functions. | **JS kept** (shared with js_only code) |

## Semantics pinned down

- `Buffer.from` object path (Node `lib/buffer.js` `fromObject`):
  `value.valueOf && value.valueOf()` is called **first** — a truthy
  non-callable `valueOf` throws `TypeError: value.valueOf is not a
  function`; a callable returning string/object recurses `from()`; falsy
  `valueOf` (`''`, `0`, `null`) falls through to `fromObject`. `fromObject`
  checks `obj.length !== undefined`: non-number length → empty buffer;
  number → `fromArrayLike` (trunc/`& 0xff` per element via `ToNumber`,
  non-numbers → 0). `obj.type === 'Buffer' && Array.isArray(obj.data)` →
  byte copy. Otherwise `Symbol.toPrimitive` attempt → generic
  `ERR_INVALID_ARG_TYPE` with Node's `Received` formatting.
- `received_desc` reproduces `ERR_INVALID_ARG_TYPE` "Received" text:
  primitives use inspect-style (`type number (-0)` — `-0` stays `-0`,
  `type string`, `type boolean`, `type null`, `type undefined`,
  `type bigint`); objects resolve `constructor` → truthy → `'name' in
  ctor` check (primitive ctor → `TypeError: Cannot use 'in' operator…`),
  falsy/missing ctor → `[Object]` → `an instance of Object`.
- `b64url_decode_lenient` matches Node `Buffer.from(s,"base64url")`:
  non-alphabet bytes skipped, **`=` is a hard stop** (everything after the
  first `=` discarded — `"QUJD=REVG"` → `"ABC"`), both `+/` and `-_`
  alphabets accepted, trailing partial quantum dropped.
- `JSON.parse` accepts lone-surrogate `\uD800` escapes; serde_json rejects
  them. `js_json_parse` tries serde_json first, then a hand-rolled parser
  (depth-capped at 512) emitting `$utf16` markers so the surrogates survive
  into `userId`/`encryptedAccessToken` output strings.
- `parseZedCallbackPayload` URL fallback parses **only the query part**:
  `raw.slice(raw.indexOf("?")+1)` when `?` present, else
  `raw.replace(/^\?/,"")`; the synthetic base `http://127.0.0.1/?` is never
  part of param names. `new URL` errors map to `Invalid Zed callback URL`.
- `resolveZedOrganizationId` `orgs.find` TypeError is prefixed
  `TypeError: ` in the thrown message (V8 `orgs.find is not a function`).

## Wire-level divergences (documented, accepted)

The JSON/binary marker codec cannot express these; real callers never hit
them (verifier args are PEM strings/Buffers; callback input is a string;
credentials/models are plain JSON):

- `ArrayBuffer` / `DataView` args encode as `{}` → port reports
  `Received an instance of Object` instead of reading raw bytes / empty
  buffer. (`Buffer.from(new ArrayBuffer(4))` → 4 zero bytes;
  `Buffer.from(new DataView(ab))` → empty via `isAnyArrayBuffer(obj.buffer)`.)
- Valid `Date` args (top-level or nested in stringified positions) revive
  as `Date` but `Date#toString` embeds local timezone/locale — the port
  emits `"Invalid Date"` (matching only `new Date(NaN)`).
- Callable `toString`/`valueOf`/`Symbol.toPrimitive` overrides can't cross
  the wire — objects carrying them degrade to data-property semantics.

## Verification

- `rust-anything diff`: **506/506** recorded cases match (156 throws),
  recorded from `.zedAuth.orig.js` via `--module`.
- `rust/zed-auth/parity-manual.mjs`: **1366 pass / 0 fail** — replays all
  342 curated `inputs.jsonl` cases plus marker-type edge matrices
  (`valueOf`/`constructor`/`type:'Buffer'+data`/`length` exotica).
- `rust/zed-auth/fuzz-parity.mjs`: **18927 pass / 0 fail** — 20k random
  value trees across all 6 exports (wire-unrepresentable args skipped).
- `rust-anything gate`: all checks pass.
- Zed consumer suites (`zed-native-auth`, `zed-live-models`,
  `zed-completions-wire`, `zed-usage`): **41/41 tests pass**; the two
  suite-level `EPERM` failures are Windows temp-dir cleanup races on
  leftover `data.sqlite-wal` files — pre-existing/environmental, unrelated
  to the port (all assertions green).
