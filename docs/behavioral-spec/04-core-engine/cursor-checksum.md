# `open-sse/utils/cursorChecksum.js` — Cursor checksum/session utilities

Source: `js/9router/open-sse/utils/cursorChecksum.js` (150 lines, 4 exports +
default export).
Port: `rust/cursor-checksum` (`cursor_checksum_rs` N-API crate).
Adapter: `cursorChecksum.js` delegates the 3 pure exports via `callRust`;
`buildCursorHeaders` stays verbatim JS (calls the ported fns internally).

Consumers: `open-sse/executors/cursor.js`, `open-sse/services/cursorModels.js`,
`open-sse/services/usage/cursor.js` — all import only `buildCursorHeaders`.
The 3 ported exports are public API used by those internals + tests.

## Ported exports

### `generateHashed64Hex(input, salt = "")` → `string`

`crypto.createHash("sha256").update(input + salt).digest("hex")`.

- `input + salt` is real JS `+`: ToPrimitive first (every object/array in the
  JSON subset stringifies — `valueOf` returns the object so `toString` wins),
  then string-concat if either side is a string, else numeric add, BigInt
  mixing throws `TypeError: Cannot mix BigInt and other types…`.
- `crypto.update()` UTF-8-encodes with lone surrogates → U+FFFD; a numeric
  or bigint `+` result throws Node's `ERR_INVALID_ARG_TYPE` TypeError with
  the inspected value: `Received type number (8)`, `(-0)`, `(NaN)`,
  `(1e+21)`, `bigint (17n)` — bigint sums computed via decimal-string
  arithmetic.
- `salt = ""` default applies only for `undefined`.

### `generateSessionId(authToken)` → `string`

`uuidv5(authToken, uuidv5.DNS)` — uuid@13 `v35` semantics (NOT a plain
ToString):

- **string** → `stringToBytes` = UTF-8 (`encodeURIComponent`/`unescape`
  round-trip); any lone surrogate → `URIError: URI malformed`.
- **null/undefined** → `TypeError: Cannot read properties of null/undefined
  (reading 'length')`.
- **Array** → raw `valueBytes`: each element `ToUint8` (ToNumber → mod 256,
  NaN→0; BigInt element throws `Cannot convert a BigInt value to a
  number`).
- **`{length, 0…n}` array-like** → buffer sized by `new Uint8Array(16 +
  length)` where `16 + length` uses JS `+` (string length concatenates:
  `{length:'2'}` → `"162"` → 162-byte buffer!), then `set()` copies
  `ToLength(length)` elements — remainder stays zero.
- **Uint8Array/Buffer** (`$bytes`/`$buffer` markers) → raw byte copy.
- **everything else** (number, boolean, bigint, Date, Map, Set, plain
  object without usable length) → `.length` is undefined → `Uint8Array(NaN)`
  → namespace `set` overflows → `RangeError: offset is out of bounds`.
- UUID = SHA-1(namespace ++ nameBytes) with v5 version/variant bits,
  lowercase hyphenated (`uuid` crate `new_v5` + `NAMESPACE_DNS`).

### `generateCursorChecksum(machineId)` → `string`

Jyh cipher: `Math.floor(now/1e6)` timestamp → 6 big-endian-ish bytes via JS
`>>` semantics (**ToInt32 + shift-count `& 31`** — `>> 40` is really `>> 8`),
XOR-chain cipher (`t=165`, `byte=(byte^t)+(i%256) & 0xFF`, `t=byte`), custom
URL-safe base64 (no padding), then `` `${encoded}${machineId}` `` template
ToString — lone surrogates preserved via `$utf16` output.

`now` (epoch ms) is injected: the adapter passes `Date.now()`; `index.cjs`
auto-appends `Date.now()` when the trailing `now` arg is omitted (recorded
diffs), explicit `now` always wins.

## js_only

- **`buildCursorHeaders`** — `crypto.randomUUID()` ×3, `Intl` timezone,
  `process.platform`/`arch`: nondeterministic + env-bound. Internally calls
  the ported fns (now Rust-backed through the adapter).

## Wire limitations (documented)

- `Date`/`$date` args in string-concat positions (`input + salt`,
  `` `${machineId}` ``) embed the host TZ *name* in `Date#toString` —
  unrepresentable; excluded from those parity pools (kept where the result
  is a RangeError regardless).
- Custom `toString`/`valueOf`, shared identity, prototypes — same as all
  crates.
- `generateCursorChecksum` is fully nondeterministic → **not recorded**;
  verified via 922 curated + 48k fuzz parity under a stubbed `Date.now`.
  `cases.jsonl` was filtered to the two deterministic exports post-record
  (the recorder auto-generates ~200 cases per export incl. js_only/nondet).

## Evidence

- Recorded diff: **444/444** (`generateHashed64Hex` 233 + `generateSessionId`
  211; checksum/headers excluded as nondeterministic).
- Curated parity: **922/922** (`parity-manual.mjs`, Proxy-FakeDate).
- Fuzz: **48000/48000** (`fuzz-parity.mjs`, 8000 iters × 6 calls).
- Consumer tests: cursor suite **78/78** (cursor-usage, cursor-models,
  cursor-agent-exec-request, cursor-agent-proto, cursor-auto-model).
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
