# `open-sse/shared/qoder/cosy.js` — Qoder COSY request signing (full port)

Source: `js/9router/open-sse/shared/qoder/cosy.js` (199 lines, 3 exports).
Port: `rust/qoder-cosy` (`qoder_cosy` N-API crate).
Adapter: `cosy.js` delegates all 3 exports to `rust/qoder-cosy/index.cjs`.
Original kept at `open-sse/shared/qoder/.cosy.orig.js` (the deterministic
parity oracle is `rust/qoder-cosy/oracle.mjs`, a copy with injectable
entropy).

Consumers: `open-sse/executors/qoder.js` (`buildCosyHeaders` per signed
request, `deriveMachineId` fallback), `open-sse/services/qoderModels.js`
(`deriveMachineId`), `open-sse/shared/qoder/attachments.js`,
`src/lib/qoder/cosy.js` re-export shim; tests import via
`src/lib/qoder/cosy.js`.

COSY is a hybrid RSA+AES+MD5 request signature ported from
CLIProxyAPIPlus `qoder-provider` (`internal/auth/qoder/cosy.go`). Every
signed request carries an AES-128-CBC-encrypted user-info payload, the AES
key wrapped in RSA PKCS#1 v1.5, an MD5 signature over
`payload || cosyKey || timestamp || body || sigPath`, the body's MD5 +
length, and a fingerprint header set. Header casing matches qodercli
(`Cosy-Machineid`, not `Cosy-MachineID`).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `generateMachineId()` | `uuidv4()` — fresh random UUID per call. | **Ported** (entropy-injected `uuids` pool; absent → OS `getrandom`) |
| `deriveMachineId(seed)` | `!seed` → `generateMachineId()`. Else `sha256("qoder-machine\0" + seed)` hex formatted as UUID: `h[0:8]-h[8:12]-"5"+h[13:16]-"a"+h[17:20]-h[20:32]` (version/variant nibbles forced). Deterministic — no entropy needed. | **Ported** |
| `buildCosyHeaders(body, requestUrl, creds)` | Validates `creds.userId`/`creds.authToken` (falsy → `Error: cosy: user id is empty` / `cosy: auth token is empty`, checked in that order). `bodyBuf`: real Buffer → as-is; string → `Buffer.from(body, "latin1")` (**latin1, not UTF-8**); anything else → `Buffer.from(body \|\| [])` with full Node array-like coercion. Then `encryptUserInfo({uid, security_oauth_token, name \|\| "", aid:"", email \|\| ""})`: AES key = first 16 chars of a fresh uuidv4 (hyphens included); plaintext = `JSON.stringify(userInfo)` UTF-8, PKCS#7-padded to 16, AES-128-CBC with **key = IV = the 16 key bytes**, `setAutoPadding(false)` → base64 `info`; RSA-2048 PKCS#1 v1.5 encrypt of the 16-byte AES key (UTF-8) → base64 `cosyKey`. `timestamp = String(Math.floor(Date.now()/1000))`; `requestId = uuidv4()`; `payloadB64 = base64(JSON.stringify({version:"v1", requestId, info, cosyVersion: QODER_IDE_VERSION, ideVersion:""}))`. `sigPath = computeSigPath(requestUrl)`; `sig = md5Hex(latin1(payloadB64 + "\n" + cosyKey + "\n" + timestamp + "\n" + bodyBuf.toString("latin1") + "\n" + sigPath))`. `machineId = creds.machineId \|\| generateMachineId()`; `bodyHash = md5Hex(bodyBuf)`; `bodyLength = String(bodyBuf.length)`. Returns a 19-key header map: `Authorization: Bearer COSY.<payloadB64>.<sig>`, `Cosy-Key`, `Cosy-User`, `Cosy-Date`, `Cosy-Version`, `Cosy-Machineid`, `Cosy-Machinetoken` (same value as Machineid), `Cosy-Machinetype`, `Cosy-Machineos`, `Cosy-Clienttype`, `Cosy-Clientip: "127.0.0.1"`, `Cosy-Bodyhash`, `Cosy-Bodylength`, `Cosy-Sigpath`, `Cosy-Data-Policy`, `Cosy-Organization-Id: ""`, `Cosy-Organization-Tags: ""`, `Login-Version`, `X-Request-Id` (fresh uuidv4). | **Ported** |

## `computeSigPath` (private)

`new URL(requestUrl).pathname` inside try/catch — **any** throw (invalid
URL *and* `ToString`/`ToPrimitive` failures on exotic inputs) → `""`.
`pathname.startsWith("/algo")` → `pathname.slice(5)`; else pathname
unchanged. Empty/absent pathname → `""`.

## Entropy injection (port-specific, not JS behavior)

The JS original draws randomness from `uuidv4()` (×4 per
`buildCosyHeaders` call: AES key, requestId, machineId fallback,
X-Request-Id), RSA PKCS#1 v1.5 padding bytes, and `Date.now()`. The Rust
port cannot observe JS patching of `crypto`/`uuid`, so every export takes
a trailing optional `entropy` argument:

```json
{"now": <ms epoch>, "uuids": ["...", "..."], "rsaBytes": [0..255, ...]}
```

- `uuids` consumed in JS order: #1 AES key (`slice(0,16)` of the string),
  #2 `requestId`, #3 `machineId` (only when `creds.machineId` falsy),
  #4 `X-Request-Id`. `generateMachineId`/`deriveMachineId(!seed)` consume
  #1 only.
- `rsaBytes` feeds PKCS#1 v1.5 encryption padding: the `PS` field is
  random **nonzero** bytes (`00 02 PS 00 M` block); rsa-0.9 draws each
  padding byte from the rng and **resamples** on `0x00`, so the byte
  stream position depends on the values drawn. The oracle (`oracle.mjs`)
  implements RSAEP itself with BigInt and consumes `rsaBytes` in the
  same order (same resample-on-zero rule), so parity is byte-exact.
- `now` is read **once** per call for `Cosy-Date` (`Math.floor(now/1000)`).
- Absent/empty pools → OS entropy (`getrandom`, `SystemTime`, `OsRng`) —
  identical distribution to the JS original.

`rust-anything refresh` regenerated `index.cjs`/`lib.rs` so the trailing
`entropy` param is optional on the JS side (`undefined` → OS entropy).

## Semantics pinned down

- **AES-128-CBC, key = IV**: `iv = keyBytes.subarray(0,16)` — the IV is
  the key itself, not random. Unique-per-request security comes from the
  fresh uuid-derived key.
- **PKCS#7 manual padding**: `setAutoPadding(false)`; pad byte value =
  pad length (1–16). Plaintext is `JSON.stringify(userInfo)` UTF-8.
- **RSA**: `crypto.publicEncrypt` with `RSA_PKCS1_PADDING` (v1.5),
  `QODER_RSA_PUBLIC_KEY` from `./constants.js` (SPKI PEM, RSA-2048).
  Input is the 16-byte AES key as a UTF-8 string.
- **latin1 everywhere after encryption**: string bodies are decoded
  latin1 (byte-per-char, high bytes preserved); the signature input and
  `Cosy-Bodyhash` operate on `bodyBuf` bytes. A JS string with chars
  >U+00FF encodes to `?` under latin1 — replicated.
- **`Buffer.from(body || [])` fallback**: `body` falsy → empty array →
  empty buffer; array-likes go through Node `fromObject` semantics
  (`valueOf` first, `length`, `type:'Buffer'+data`); non-finite/huge
  `length` → `RangeError: Array buffer allocation failed`; fractional
  length truncates; per-element `ToUint8` (`ToNumber` → trunc → mod 256,
  NaN/Infinity → 0).
- **`computeSigPath` failure → `""`**, not a throw — including
  `ToPrimitive`/`toString` errors inside `new URL`, which JS evaluates
  inside the try.
- **Error strings are bare `Error` messages** (no `TypeError:` prefix
  recorded; port returns `Err(String)` which `index.cjs` retypes).
- **`creds.machineId` falsy** (`""`, `null`, `undefined`, `0`) → fresh
  `generateMachineId()`; the same value feeds both `Cosy-Machineid` and
  `Cosy-Machinetoken`.
- **Header order** in the returned object follows source insertion order
  (19 keys); `Cosy-Organization-Id`/`Tags` are hardcoded `""`.

## Wire-format divergences (documented, unreachable by real callers)

- Real `Buffer`/`Uint8Array` args cross the JSON wire as
  `{"$buffer":[…]}`/`{"$bytes":[…]}` markers and are revived to the same
  byte content — parity harnesses verify byte-identity.
- Callable `toString`/`valueOf`/`Symbol.toPrimitive` on `body`/`requestUrl`
  can't cross JSON; exotic coercion edges are covered only for
  JSON-representable shapes.
- Lone-surrogate strings inside `uuids`/`rsaBytes`/body can't survive
  UTF-8 JSON — fuzz/parity restrict to well-formed strings (same
  documented limit as prior units).

## Verification

| Check | Result |
|---|---|
| `rust-anything record` | 305 cases (157 throws) via `oracle.mjs` |
| `rust-anything diff` | **305/305 match** |
| `parity-manual.mjs` | **749 pass / 0 fail** (inputs.jsonl replay + edge matrix) |
| `fuzz-parity.mjs` | **20000 pass / 0 fail** (random values, pinned entropy) |
| `cargo clippy --all-targets` / `cargo test` | clean |
| `rust-anything gate` | all pass except `size` (988 Rust lines vs 105 JS, 9.4x) — **accepted**: ~850 lines are the shared JS-semantics engine (`Buffer.from`/`ToNumber`/`ToString`/`JSON.stringify`/WHATWG-URL fidelity) required to reproduce Node coercion errors; the COSY logic itself is ~200 lines. Same acceptance as `nous`. `recording` re-pinned to `oracle.mjs` after the adapter swap. |
| `qoder.test.js` `buildCosyHeaders` suite | all pass |
| qoder consumer suites (9 files) | 155 pass / 6 fail — all 6 in `qoder-proxy-replay.test.js`, `[ProxyFetch]` transport errors: the suite stubs `globalThis.fetch` but `proxyAwareFetch` uses undici's own `fetch` (`rawFetch`), so the stub is never consulted and the request attempts a real connection to `proxy.test:3128`. Pre-existing baseline issue unrelated to cosy (before the qoder-encoding fix these tests failed earlier at `qoderEncodeBody`). |

### Cross-unit fix landed in the same change

`rust/qoder-encoding` (`qoderEncodeBody`) threw
`The first argument must be of type string or an instance of Buffer` for
`Buffer`/`Uint8Array` args: `index.cjs` encodes them as `$buffer`/`$bytes`
markers but the port had no marker arms (its comment incorrectly claimed
the Buffer branch was dead on the wire). Added single-key `$buffer`/`$bytes`
object arms sharing the array byte-coercion path; `diff` still 200/200,
consumer `qoderEncodeBody` failures resolved.
