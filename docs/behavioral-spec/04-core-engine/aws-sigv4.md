# awsSigv4 — AWS Signature Version 4 request signing

Source: `js/9router/open-sse/utils/awsSigv4.js` (~172 lines).
Crate: `rust/aws-sigv4` (N-API). Consumer: `open-sse/executors/bedrock.js`.
Constants (`AWS_SIGV4.*`) inlined from `open-sse/config/awsConstants.js`.

## Ported (RUST_PASS) — whole module, both exports

- `escapeUri(value)` — `encodeURIComponent(value)` then `.replace(/[!'()*]/g,
  c => "%" + c.charCodeAt(0).toString(16).toUpperCase())`; net effect: only
  RFC3986 unreserved `[A-Za-z0-9-._~]` survives, everything else → uppercase
  %XX of UTF-8 bytes. `ToString`s the argument first; lone UTF-16 surrogate →
  `URIError: URI malformed`.
- `signAwsRequest(opts)` — destructures
  `{method, url, headers = {}, body = "", region, service, credentials,
  doubleEncodePath = true, date = new Date()}`. Error precedence verified
  against the source order:
  1. destructure `null`/`undefined` arg → V8 TypeError
     (`Cannot destructure property 'method' of 'object null' as it is null.` /
     `…'undefined' as it is undefined.`); primitives/arrays destructure to
     all-undefined.
  2. `credentials || {}` → missing/falsy `accessKeyId`/`secretAccessKey` →
     plain `Error: AWS SigV4 requires both accessKeyId and secretAccessKey`.
  3. `new URL(url)` — minimal WHATWG subset (scheme, `//authority` with
     userinfo/host/lowercasing/default-port elision, dot-segment resolution,
     path percent-encode set, query/fragment); failure → `TypeError: Invalid
     URL`. Special schemes (http/https/ws/wss/ftp/file) also accept `\\` as
     separator, omitted slashes, and lowercase host; non-special hosts keep
     case. Any non-empty query → plain `Error: AWS SigV4 signing does not
     support query strings (got ${JSON.stringify(search)}). …`.
  4. `date.toISOString()` — `$date` marker → `%Y%m%dT%H%M%SZ` + 8-char stamp;
     `undefined` → current time; `null` → `Cannot read properties of null
     (reading 'toISOString')`; other non-Date → `date.toISOString is not a
     function`; invalid Date → `RangeError: Invalid time value`.
  5. `crypto.createHash("sha256").update(body ?? "", "utf8")` — string →
     UTF-8, `$bytes` → raw bytes, nullish → empty; other types → Node's
     `The "data" argument must be of type string or an instance of Buffer,
     TypedArray, or DataView. Received …` TypeError (per-type descriptions).
  6. `{...headers, host, x-amz-date, x-amz-security-token?}` — JS object
     spread semantics: string/array/TypedArray → index props, Map/Set/Date/
     primitives → none; position-preserving key updates; `sessionToken`
     included only when truthy.
  7. `canonicalizeHeaders` — `Object.entries` integer-key-first ordering,
     skip null/undefined values, `name.toLowerCase()`,
     `String(value).trim().replace(/\s+/g," ")`, stable sort by UTF-16 code
     units, `name:value\n` lines + `;`-joined SignedHeaders.
  8. `method.toUpperCase()` (undefined/null/non-string errors) then
     `canonicalPath` — `doubleEncodePath` truthy → per-segment `escapeUri`
     (double-encodes `%`), falsy → pathname verbatim; empty → `"/"`.
  9. Canonical request / string-to-sign / `AWS4`+secret HMAC chain
     (dateStamp→region→service→`aws4_request`) → hex signature; result
     `{...headersToSign, Authorization}` with `Authorization` last
     (position preserved if the caller supplied one).

Deps added: `sha2`, `hmac`, `chrono` (no clock — `SystemTime` for `new Date()`).

### Verification

- `rust-anything record` + `inputs.jsonl` (37 hand-written cases incl. the
  repo's aws4-pinned IAM + Bedrock vectors, session token, doubleEncodePath
  off, query-string refusal, all error paths, string/array headers):
  **61/61 cases match**.
- Repo test `tests/unit/aws-sigv4.test.js`: **8/8 pass** through the bridge
  (byte-exact aws4 signatures).
- `cargo fmt`, `clippy --all-targets -D warnings`, `cargo test` — clean.
- `index.cjs` `__proto__` decode fix applied.

### Known limitations (documented, unreachable in practice)

- `new URL` is a subset: no punycode/IDN, no credentials-in-host edge cases,
  non-special-scheme opaque-host rules approximated.
- `String(new Date(...))` never arises (`toISOString` path only).
- `date` omitted → wall-clock time, same as JS (non-deterministic by design).
