# geminiCookies — Gemini cookie normalization

Source: `js/9router/open-sse/utils/geminiCookies.js` (9Router
`open-sse/utils/geminiCookies.js`, ~40 lines).
Crate: `rust/gemini-cookies` (N-API).

## Ported (RUST_PASS)

- `normalizeGeminiCookieInput(raw, cookieName = "__Secure-1PSID")` — whole module.
- `normalizeGeminiValidationCookie(raw)` — whole module.

Consumers: `open-sse/executors/gemini-web.js`, `open-sse/services/webIdentity.js`.

### Behavior

`normalizeGeminiCookieInput`:

- `raw.trim()` — JS `String.prototype.trim` (WhiteSpace + LineTerminator;
  trims U+FEFF, does NOT trim U+0085 — implemented as an explicit predicate,
  not Rust `char::is_whitespace`).
- Non-string `raw` reproduces V8 errors: `null`/`undefined` →
  `Cannot read properties of null|undefined (reading 'trim')`;
  numbers/bools/arrays/objects/TypedArrays → `raw.trim is not a function`.
- Empty after trim → `""`.
- `cookiePairsFromJson(trimmed)`: only when input starts with `{`;
  `JSON.parse` failure → `[]` (falls through). `parsed.cookies` is used iff
  truthy, `typeof === "object"`, and not an array; otherwise the parsed
  object itself. `Object.entries` ordering is canonical: array-index keys
  (`"0"`..`"4294967294"`, no leading zeros) ascending, then insertion order.
  Only string values whose JS-trim is non-empty are kept, emitted as
  `name=<trimmed>` joined by `"; "`.
- Otherwise `trimmed.includes("=")` → trimmed verbatim; else
  `` `${cookieName}=${trimmed}` `` with default `"__Secure-1PSID"`.
- `cookieName` is `${}`-coerced: `null`→`"null"`, `5`→`"5"`, objects→
  `"[object Object]"`. Implemented in `index.cjs` (`String(a1)` for defined
  non-strings; Symbol → TypeError) because the napi `Option<String>` param
  cannot ToString. `undefined`/omitted → Rust default.

`normalizeGeminiValidationCookie`:

- `raw.trim().replace(/^cookie:\s*/i, "")` — ASCII case-insensitive
  `cookie:` prefix plus JS `\s*` (incl. U+FEFF) removed once.
- Delegates to `normalizeGeminiCookieInput` semantics with the default
  cookie name (inlined in Rust).
- Splits on `;`, trims each part (JS trim), finds the first part whose
  `toLowerCase()` starts with `__secure-1psid=`; returns `null` when absent
  or its post-`=` value trims empty; else returns the normalized cookie.

### Known wire limitations

- Lone-surrogate strings throw the standard `illFormed` TypeError (same as
  all N-API string params); JSON-string values inside `raw` containing lone
  surrogates degrade to U+FFFD inside pair values.
- `JSON.parse` accepts deeper nesting than serde_json's default in theory;
  cookie payloads are shallow in practice.

### Verification

- `rust-anything record` + `--inputs` (45 hand-written cases):
  **275/275 cases match** (219 throws cover non-string `raw` TypeErrors).
- Rust: `cargo fmt`, `clippy --all-targets -D warnings`, `cargo test` — clean.
- Repo test `tests/unit/gemini-contents-normalization.test.js`: 13/13.
- JS smoke through the ESM adapter incl. `null`/`5` cookieName coercion.
- `rust-anything gate`: all checks pass except the known env-wide
  `cargo build` manifest-path bug (manual `cargo build --release` + DLL→`.node`
  used) and `size` (252 Rust lines vs 31 JS lines, 8.1x) — inherent: the JS
  relies on dense built-ins (`trim`, `Object.entries` ordering, `JSON.parse`,
  template ToString, V8 error text) that must be spelled out in Rust.
