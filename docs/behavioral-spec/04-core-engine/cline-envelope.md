# `open-sse/shared/clineEnvelope.js` — Cline non-stream envelope unwrap

Source: `js/9router/open-sse/shared/clineEnvelope.js` (19 lines, 1 export).
Port: `rust/cline-envelope` (`clineenvelope-rs` N-API crate).
Adapter: `clineEnvelope.js` delegates `unwrapClineEnvelope`; original kept at
`.clineEnvelope.orig.js` for parity harnesses.

Consumers: `open-sse/handlers/chatCore/nonStreamingHandler.js:271`,
`src/app/api/models/test/ping.js:192`. Covered by
`tests/unit/cline-free-models-envelope.test.js` (14 tests).

## Export

| Export | Behavior | Status |
|---|---|---|
| `unwrapClineEnvelope(body, provider)` | `if (!provider \|\| !PROVIDERS[provider]?.quirks?.clineEnvelope) return body;` then `const { success, data } = body \|\| {}`; `if (success !== true \|\| !data \|\| typeof data !== "object" \|\| Array.isArray(data)) return body;` else `return data`. | **Ported** |

## Semantics pinned down

- Opt-in set is `PROVIDERS[id].transport.quirks.clineEnvelope === truthy`.
  Registry snapshot at port time: only `cline` and `clinepass`
  (`quirks-data.json`, generated from `open-sse/providers/index.js`; 103
  providers total). `PROVIDERS` is keyed by `entry.id` only — the `cl`
  alias does NOT opt in.
- `provider` goes through JS `ToPropertyKey` before lookup: `5`→`"5"`,
  `true`→`"true"`, `["cline"]`→`"cline"` (unwraps!), `{}`→`"[object Object]"`,
  `Map`→`"[object Map]"`, `Uint8Array`→comma-joined bytes, `Buffer`→UTF-8
  decode (`Buffer.from("cline")` DOES opt in — verified against the
  original), `Date`→`toString` (wire can't reproduce — always misses,
  same outcome). Falsy providers (`""`, `0`, `false`, `null`, `undefined`,
  `NaN`, `-0`) return `body`.
- `body || {}`: falsy bodies destructure `{}` → all guards fail → `body`
  returned unchanged. Truthy primitives (`5`, `"x"`, `true`, bigint)
  destructure to `undefined` props → `body` returned.
- `success !== true` is strict: `"true"`, `1`, `null` all miss.
- `data` must be truthy, `typeof "object"`, non-array: `Uint8Array`,
  `Buffer`, `Map`, `Set`, `Date` all qualify and are returned as `data`
  (marker objects round-trip through the wire). Strings/numbers/bigints/
  booleans/arrays/null/undefined/missing → `body` returned.
- Only the outer envelope unwraps; nested `{"success":true,"data":{...}}`
  inside `data` is returned verbatim.

## Verification

- `rust-anything record`: **338 cases** (216 generated + 122 curated via
  `gen-inputs.mjs`/`inputs.jsonl` — the generated corpus never produced an
  opted-in provider, so the unwrap path is entirely curated).
- `rust-anything diff`: **338/338**.
- `parity-manual.mjs`: **316 pass / 2 fail** — both fails are
  `Object.create({success:true})` bodies whose *inherited* `success` prop
  cannot cross the JSON wire (prototype info is lost at encode). Upstream
  bodies come from `response.json()` and never carry prototypes.
- `fuzz-parity.mjs`: **60000/60000**.
- `tests/unit/cline-free-models-envelope.test.js`: **14/14** (run from
  `tests/` dir per repo convention).
- `rust-anything gate`: all pass (fmt, clippy, cargo test, size 0.9x,
  behavior 338/338).

## Known divergences

- Prototype-chain properties on `body` (e.g. `Object.create({success:true})`)
  are invisible to the port — JSON encoding drops prototypes. Not reachable
  from real upstream JSON.parse output.
- `Date` provider keys stringify differently (`"Invalid Date"` vs locale
  `Date#toString()`) — both miss the opt-in map, so behavior is identical.
- Registry drift: if a provider later sets `quirks.clineEnvelope`, the
  snapshot must be regenerated (`quirks-data.json`).
