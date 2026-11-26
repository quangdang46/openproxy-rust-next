# `open-sse/services/accountFallback.js` — account fallback state machine

Source: `js/9router/open-sse/services/accountFallback.js` (~240 lines, 16 own
exports).
Port: `rust/account-fallback` (`account_fallback_rs` N-API crate).
Adapter: `accountFallback.js` delegates **all 14 function exports** via
`callRust`; the two constants `MODEL_LOCK_PREFIX` (`"modelLock_"`) and
`MODEL_LOCK_ALL` stay JS literals (trivially, and `MODEL_LOCK_ALL` derives
from the prefix).

Consumers: `open-sse/index.js`, `open-sse/executors/{codex,gemini-web,
muse-web}.js`, `src/sse/services/auth.js`, `open-sse/services/combo.js`,
plus `tests/unit/{account-fallback-4xx,codebuddy-block-backoff,
combo-request-scoped-fallback,codex-fast-capacity}.test.js`.

## Time injection

9 exports read `Date.now()` inside the original. The JS adapter appends
`Date.now()` as a trailing arg; `index.cjs` additionally auto-appends
`Date.now()` when an omitted trailing `now` param would otherwise decode as
`undefined` (recorded diffs call `index.cjs` with the recorded arg count, so
this keeps recorded cases deterministic-by-shape while real callers get a
live clock). An explicit `now` (adapter path) always wins.

## Error-class restoration

`checkFallbackError`, `applyErrorState`, `filterAvailableAccounts`, etc. can
throw `TypeError`/`RangeError` in JS. `port.rs` prefixes port-originated
errors with the JS class name (`TypeError: ` / `RangeError: `);
`index.cjs` `restoreError`/`callRust` strips the prefix and re-throws a real
`TypeError`/`RangeError` so `instanceof`/`name` checks downstream match.

## Ported exports

### `getQuotaCooldown(backoffLevel = 0)` → `number`

`BACKOFF_CONFIG` (`config/errorConfig.js`): `base 2000`, `max 300000`,
`maxLevel 15`. Returns `min(base * 2^level, max)` clamped — level clamped to
`[0, maxLevel]` first (negative → 0). `ToInteger`/`ToNumber` coercion of
`backoffLevel` follows JS (`NaN` → `+Infinity` → clamped → `max`).

### `checkFallbackError(status, errorText, backoffLevel = 0, provider = null)` → `object|null`

Replicates `config/errorConfig.js` `ERROR_RULES`: **text rules first**
(provider-scoped `codex`/`codebuddy-intl`/`nvidia` blocks, then generic
phrases: "no credentials", "rate limit", "quota exceeded", "capacity",
"overloaded", …), then **status rules** 401/402/403/404/429.

Return-shape asymmetries (verified by parity):
- text-rule match → decision object **with `modelScoped`** (non-backoff) /
  backoff fields as applicable;
- status-rule match → object **without** `modelScoped`;
- 4xx status fallback path adds **`requestScoped`**.

`JSON.stringify(errorText)` inside rule evaluation is reimplemented
(`$utf16`/`$date`/`$bigint`/`$map`/`$set` aware markers preserved).

### `isAccountUnavailable(unavailableUntil)` → `boolean`

Truthiness-aware: `null`/`undefined`/`false`/`0`/`""`/`NaN` → `false`;
otherwise `Date.parse`-able string or `$date` → compare `> now`.
Non-parseable truthy → `false`. `$date` markers and JS `Date` instances
(encoded `$date`) compare as epoch ms; numeric strings parse as ms-since-epoch
only when they look like it (see Date section).

### `getUnavailableUntil(cooldownMs)` → `number`

`now + ToNumber(cooldownMs)`; `NaN` cooldown → `NaN` result (JS arithmetic
propagates — preserved, not clamped).

### `getEarliestRateLimitedUntil(accounts)` → `number|null`

`accounts.filter(...)` over account objects reading `rateLimitedUntil`
(own prop, incl. `$date` markers → epoch ms, ISO strings → parse). Returns
`min(until)` of entries `> now`; `null` when none. `null`/`undefined`
`accounts` → `TypeError: Cannot read properties of null/undefined (reading
'filter')`; other non-arrays → `TypeError: … .filter is not a function`.

### `formatRetryAfter(rateLimitedUntil)` → `string`

- past/invalid → `"reset after 0s"`-family strings per the JS template.
- future → `"reset after Ns"` with `ceil((until - now) / 1000)` seconds;
  `Infinity`-far dates produce the JS `"reset after <huge>s"` form.

### `getModelLockKey(model)` → `string`

`${MODEL_LOCK_PREFIX}${model}` — template-string coercion (`ToString` on
objects, `String()` on `Symbol`-free values). Lone-surrogate `model` strings
round-trip via `$utf16`.

### `isModelLockActive(connection, model)` → `boolean`

Reads `connection.modelLocks[getModelLockKey(model)]` — `null`/`undefined`
connection → `TypeError` (property access on nullish). Active iff lock
`unavailableUntil`-style timestamp `> now`.

### `getEarliestModelLockUntil(connection)` → `number|null`

Min over `Object.values(connection.modelLocks)` timestamps `> now`; `null`
when empty/none-future. Same nullish-connection TypeError.

### `buildModelLockUpdate(model, cooldownMs)` → `object`

`{modelLocks: {[key]: {unavailableUntil: now + cooldownMs, model, ...}}}` —
the exact key/value shape of the JS spread; key is `getModelLockKey(model)`.

### `buildClearModelLocksUpdate(connection)` → `object`

`{modelLocks: {}}`-shaped update derived from the connection's current
`modelLocks` keys (JS deletes each key; the port emits the resulting update
object shape identically — parity-verified).

### `filterAvailableAccounts(accounts, excludeId = null)` → `accounts[]`

Filters out accounts where `isAccountUnavailable(account.unavailableUntil)`
or `account.id === excludeId` (strict `===`). `null`/`undefined` → the
property-access TypeError above; non-array → `.filter is not a function`.
Preserves element order and object identity (returns the same decoded
objects — adapter-side refs are fresh decodes, identical to JS semantics
for value comparison).

### `resetAccountState(account)` → `account`

Returns a shallow-copied account with the JS reset fields cleared/zeroed
(`unavailableUntil`, `rateLimitedUntil`, error counters — per the JS literal
spread; exact field set parity-verified).

### `applyErrorState(account, status, errorText)` → `account`

Applies `checkFallbackError`-driven state transitions onto the account:
rate-limit/quota/backoff fields (`rateLimitedUntil`, `backoffLevel`,
`lastError`, timestamps) with JS `Date.now()`→`now` substitution. Uses the
same asymmetric decision shapes as `checkFallbackError`.

## JS-semantics helpers in `port.rs`

- **UTF-16 units**: all string ops (length, index, slice, `includes`,
  `trim`, regex-free scans) run on UTF-16 code units so lone surrogates
  behave exactly like V8 (`$utf16` wire marker).
- **`ToNumber`/`ToString`/`ToInteger`** emulation incl. `BigInt` throw
  ("Cannot mix BigInt…" / TypeError on `Number(bigint)`-adjacent coercions
  where JS throws), `Symbol`-free paths, `valueOf`/`toString` unrepresentable
  on the wire (documented).
- **`Date.parse`**: ISO-8601 fast path + a hand-rolled **V8 legacy parser**
  (~115 probed forms): month names ≥3-letter prefixes incl. `sept`, US
  `M/D/Y` numeric (first number >31 → `Y/M/D`), 2-digit-year pivot
  ≤49→2000s / ≥50→1900s, missing year defaults to **2001**, separators
  ` ,.-/` and none, `HH:MM[:SS[.frac]]` with space-required AM/PM,
  zone words `UTC/GMT/Z/UT/EST/EDT/CST/CDT/MST/MDT/PST/PDT`, day/month
  overflow allowed, `24:00` rolls to next day, leading junk/weekday words
  tolerated, everything host-local unless a zone is given.
  **Known edge:** pre-1880 dates — V8 applies historical LMT offsets,
  the port uses modern tz rules (only affects `Date.parse` results before
  1880; not reachable from real `unavailableUntil`/`rateLimitedUntil`
  values which are `Date.now()`-based).

## Wire limitations (documented, not port bugs)

- Custom `toString`/`valueOf` objects can't cross the JSON bridge —
  `checkFallbackError`/`getModelLockKey` callers pass strings/numbers.
- `Date` objects as `model` args: `${model}` embeds the platform tz *name*
  (ICU-dependent) — unrepresentable; real callers pass model-name strings.
- Shared object references can't round-trip through JSON (no aliasing).
- Lone-surrogate object *keys* are recordable only via the `$utf16obj`
  marker path (not needed here — this module's keys are `modelLock_*`
  strings or account fields).

## Evidence

- Recorded diff: **1430/1430** (`rust-anything diff`), 0 mismatches
  ("Stale recording" fingerprint note is expected — original file is now
  the adapter; recording was taken against `.accountFallback.orig.js`
  semantics via the pre-adapter capture).
- Curated parity: **1823/1823** (`parity-manual.mjs`, Proxy-FakeDate stub).
- Fuzz: **8000/8000** (`fuzz-parity.mjs`).
- Consumer tests: `account-fallback-4xx`, `codebuddy-block-backoff`,
  `combo-request-scoped-fallback`, `codex-fast-capacity` — **36/36 pass**
  (`nvidia-params.test.js` contains no test suite — pre-existing).
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
