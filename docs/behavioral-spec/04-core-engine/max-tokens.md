# adjustMaxTokens — behavioral spec

Source: `js/9router/open-sse/translator/formats/maxTokens.js` (34 lines,
single export). Port: `rust/max-tokens` (crate `max-tokens`,
`src/port.rs`). Adapter: `formats/maxTokens.js` →
`rust/max-tokens/index.cjs`, oracle preserved at
`formats/.maxTokens.orig.js`.

Status: **RUST_PASS** — diff 2130/2130 (6 throws), parity-manual 2165/0,
fuzz-parity 20000/0, gate all-pass. Consumer tests
`bugs-toClaude-context`/`golden-request`/`format-roundtrip` 22 pass +
4 expected-fail.

Consumers: `translator/formats/claude.js`,
`translator/request/{antigravity,claude,gemini,openai}-to-openai.js` and
`openai-to-claude.js`.

## Contract

`adjustMaxTokens(body, ceiling = DEFAULT_MAX_TOKENS)` returns the adjusted
`max_tokens` **value** — it may be a non-number when inputs are exotic
(e.g. `body.max_tokens = "abc"` returns `"abc"`). It never mutates `body`.

Constants (inlined from `config/runtimeConfig.js`):
`DEFAULT_MAX_TOKENS = 64000`, `DEFAULT_MIN_TOKENS = 32000`.

### Evaluation order (error precedence matters)

1. `body.max_tokens` property read — throws V8 TypeError
   (`Cannot read properties of null/undefined (reading 'max_tokens')`)
   when `body` is null or undefined. Primitive bodies (number, string,
   boolean, bigint) read as `undefined` → default applies.
2. `body.max_tokens || 64000` — JS `||`: falsy
   (`undefined, null, false, 0, -0, NaN, ""`, `$undefined`, `$num:"NaN"`,
   `$num:"0"`, `$num:"-0"`, `$bigint:"0"`, empty string) → `64000`;
   anything else (including `"0"`, `{}`, `[]`, objects) is used raw.
3. Tools bump: `body.tools && Array.isArray(body.tools) &&
   body.tools.length > 0 && maxTokens < 32000` → `maxTokens = 32000`.
   `body.tools` is read once; only a real array with ≥1 element counts.
   The `<` is a full Abstract Relational Comparison (see below).
4. Thinking bump: `body.thinking?.budget_tokens &&
   maxTokens <= body.thinking.budget_tokens` →
   `maxTokens = budget_tokens + 1024`. The `?.` short-circuits only on
   null/undefined `thinking`; primitives read `budget_tokens` as
   `undefined`. `+` is the JS `+` operator — string concat wins
   (`"5000" + 1024` → `"50001024"`), BigInt mixes throw TypeError.
   `budget_tokens` is read twice (once for truthiness/compare, once for
   the `+`) but plain data makes that unobservable.
5. Ceiling: the default parameter applies **only for `undefined`**
   (absent or explicit `undefined`/`$undefined`) → `64000`. `null`,
   `false`, `0`, strings, objects, BigInt, Date all flow into the `>`
   comparison raw.
6. `maxTokens > ceiling` → `maxTokens = ceiling`. Again a relational
   compare; `undefined` result (NaN involved) → false → keep `maxTokens`.

### Coercion semantics implemented

- **Relational** (`<`, `<=`, `>`): ToPrimitive(Number hint) both sides;
  both-strings → UTF-16 code-unit lexicographic compare; otherwise
  ToNumber both → numeric compare (`NaN` → comparison false, `-0 == +0`,
  infinities ordered). BigInt↔Number is legal (exact i128 path, f64
  fallback documented); BigInt↔BigInt compares exact decimal strings
  (arbitrary precision). `$date` ToPrimitive(Number) → epoch ms via
  `Date#valueOf`.
- **`+`**: ToPrimitive(default) — every wire object stringifies
  (`$num` unwraps to number, `$buffer` → UTF-8 decode, `$bytes` →
  `"1,2,3"` join, `$map`/`$set` → `"[object Map]"`/`"[object Set]"`,
  arrays → `join(",")`, plain objects → `"[object Object]"`, `$date` →
  `"Invalid Date"` approximation). String concat wins; BigInt+BigInt adds;
  BigInt mixed with non-string throws `TypeError: Cannot mix BigInt and
  other types, use explicit conversions`.
- **ToNumber(string)**: full JS literal grammar — whitespace trim
  (incl. NBSP/IDEOGRAPHIC SPACE/BOM), `Infinity`/`+Infinity`/`-Infinity`,
  `0x`/`0X`/`0b`/`0B`/`0o`/`0O` radix prefixes, decimal with optional
  fraction/exponent; anything else → `NaN`.
- **Truthiness**: standard falsy set plus marker-aware (`$undefined`,
  `$num` NaN/±0, `$bigint:"0"`, empty `$utf16` string falsy; empty
  `$map`/`$set`/`$bytes`/`$buffer` objects are truthy).

## Documented approximations / UNKNOWNs

- `$date` through a **string** path (`String(date)`, `date + x` concat,
  template literals) yields `"Invalid Date"` — `Date#toString` is
  locale/TZ-bound and unrecoverable. Recorded/fuzz inputs never route a
  `$date` into `budget_tokens + 1024` (the only `+` site reachable with
  a Date operand); `$date` in `max_tokens`/`ceiling`/relational positions
  is exact via `valueOf` → epoch ms.
- BigInt↔Number relational compare uses an exact i128 path when the
  number is an integer within ±9.3e18; otherwise an f64 approximation
  (unreachable for recorded inputs — generated BigInts stay small).
- `budget_tokens` getter side-effects (twice-read) are unobservable for
  plain JSON data.

## Adapter

`formats/maxTokens.js` delegates to `rust/max-tokens/index.cjs` after a
`wireSafe()` walk mirroring `wDyn` — functions, symbols, BigInt, circular
references, and non-plain-prototype objects (Date/Map/Set/Uint8Array/
class instances with `valueOf` overrides) go to `.maxTokens.orig.js`
instead. No in-place mutation contract exists for this function, so the
wrapper is a straight pass-through.
