# webCookieAuth — cookie-input normalization for web-cookie providers

Source: `js/9router/open-sse/utils/webCookieAuth.js` (9Router
`open-sse/utils/webCookieAuth.js`, ~197 lines, no imports).
Crate: `rust/web-cookie-auth` (N-API).

Consumers: `open-sse/executors/{gemini-web,grok-web,muse-web}.js`,
`open-sse/services/webIdentity.js`.

## Ported (RUST_PASS) — whole module, all 8 exports

- `stripCookieInputPrefix(rawValue)` — `(rawValue || "").trim()`; falsy → `""`;
  truthy non-string → `TypeError: (rawValue || "").trim is not a function`
  (exact V8 text). Then `replace(/^bearer\s+/i,"")` (bearer + ≥1 JS ws) and
  `replace(/^cookie:/i,"")` (bare prefix, no ws), final JS trim.
- `parseJsonCookiesToHeader(rawValue)` — same `(rawValue||"").trim()` gate;
  only `[`/`{` starts reach `JSON.parse` (failure → `null`). Non-array parsed
  → `parsed?.cookies`. Non-array result → `null`; empty array → `""`.
  Per-entry validation throws plain `Error` (NOT TypeError):
  `Invalid cookie JSON at index ${i}: expected an object` /
  `missing required field 'name'` (non-empty string required) /
  `missing required field 'value'` (any string incl. `""`). Pairs join `"; "`.
- `normalizeCookieHeaderInput(rawValue)` — `String(rawValue ?? "")`
  (nullish→`""`, else full ToString incl. arrays→`,`-join, objects→
  `[object Object]`, `$date`→`[object Date]` approximation), then strip +
  JSON parse; `null` result + leading `[`/`{` → plain `Error` "Invalid cookie
  JSON: expected an array…"; else stripped string.
- `normalizeSessionCookieHeader(rawValue, defaultCookieName)` — strip
  (non-string-coerced path, may throw); empty→`""`; JSON result (incl `""`)
  returned as-is; contains `=` → verbatim; else
  `` `${defaultCookieName}=${stripped}` `` with full ToString coercion.
- `toPlaywrightCookies(rawValue, defaultDomain)` — `String(rawValue || "")`
  (`||`, so `0`/`false`→`""`); split `;`, JS-trim parts, first `=` split,
  skip empty name/value and the 7 attribute names (case-insensitive JS
  `toLowerCase`). `__Host-` (case-sensitive) → `domain: bareDomain`
  (leading `.` stripped once); others → `domain: defaultDomain` **raw value**
  (not stringified). All entries `{name,value,domain,path:"/",secure:true}`
  in that key order.
- `extractCookieValue(rawValue, cookieName)` — strip; empty→`""`. With `;`:
  `cookieName.replace` must exist (non-string → `cookieName.replace is not a
  function` / `Cannot read properties of null|undefined (reading 'replace')`),
  then hand-ported `(?:^|;\s*)name=([^;\s]+)` — literal name match, `;\s*`
  prefix walk-back, `[^;\s]+` value (JS-ws set incl. U+FEFF), failed empty
  values keep scanning. Without `;`: `${cookieName}=` prefix strip, else the
  whole trimmed string.
- `buildGrokCookieHeader(rawValue)` — `sso` via extractCookieValue; empty→`""`.
  Forwards `sso-rw`, `cf_clearance`, `__cf_bm` only when `(?:^|;\s*)name=`
  matches `String(rawValue)` (RegExp.test ToString — `null`→`"null"` etc.).
- `normalizeSessionCookieHeaders(rawValues, defaultCookieName)` — `for…of`
  semantics: Array elements; **string iterates code points** (surrogate pairs
  grouped, lone surrogates via `$utf16`); Map→`[k,v]` pairs (all skipped),
  Set→values (strings processed), Uint8Array→numbers (skipped); everything
  else → `TypeError: rawValues is not iterable`. Non-string elements skipped;
  normalized results deduped (JS string equality), empties dropped.

### JS-semantics helpers replicated

- `is_js_trim`: JS WhiteSpace+LineTerminator — trims U+FEFF, NOT U+0085.
- `js_to_string`: numbers via `js::number_to_string`, arrays `,`-join with
  null/undefined→`""`, `$bytes`→`,`-join, `$map`/`$set`/`$date`→`[object …]`
  (same approximation as reasoning-content-injector), `$undefined`→`"undefined"`.
- `or_trimmed`: `(x || "").trim()` — falsy→`""`, truthy string→trim,
  truthy non-string→the recorded V8 TypeError.

### Verification

- `rust-anything record` + `--inputs` (82 hand-written cases):
  **484/484 cases match**, covering JSON-array validation errors, regex
  extraction edges, `__Host-` domain rules, `$set`/`$bytes`/`$map`/`$utf16`
  iteration, and non-string coercion paths.
- Rust: `cargo fmt`, `clippy --all-targets -D warnings`, `cargo test` — clean
  (7 tests).
- Repo tests: `muse-json-cookies` 15/15, `web-cookie-validation` +
  `perplexity-web` + `xiaomi-mimo-executor` 52/52.
- ESM adapter smoke incl. error constructor fidelity (`Error` vs `TypeError`).
- `index.cjs` `__proto__` decode fix reapplied (defineProperty).
