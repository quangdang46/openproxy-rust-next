# cursorToOpenAIResponse — behavioral spec

Source: `js/9router/open-sse/translator/response/cursor-to-openai.js`
(30 lines, single export + `register(FORMATS.CURSOR, FORMATS.OPENAI,
null, cursorToOpenAIResponse)` side effect). Port: `rust/cursor-resp`
(crate `cursor-resp`, `src/port.rs`). Adapter:
`response/cursor-to-openai.js` keeps the `register()` call and delegates
to `rust/cursor-resp/index.cjs`; oracle preserved at
`response/.cursor-to-openai.orig.js` (function-only copy — the register
side effect stays in the wrapper so the oracle imports without the
translator registry).

Status: **RUST_PASS** — diff 272/272, parity-manual 291/0, fuzz-parity
20000/0, gate all-pass (size 5.5x accepted: the port is `js_truthy` +
return; the JS-semantics helper block dominates).

## Contract

`cursorToOpenAIResponse(chunk, state)`:

- `!chunk` (JS falsy: `undefined, null, false, 0, -0, NaN, ""`,
  `$undefined`, `$num` NaN/±0, `$bigint:"0"`, empty string) → `null`.
- Every truthy path returns `chunk` **unchanged** — the
  `chunk.object === "chat.completion.chunk" && chunk.choices` and
  `chunk.object === "chat.completion" && chunk.choices` checks only
  document expected shapes; no branch filters or transforms. `state` is
  accepted for signature parity and unused, as in the source.
- Falsy→`null`, truthy→identity: the port is `js_truthy(chunk) ? chunk :
  null` with full marker-aware truthiness.

## Recording note

The unit's `import { register } from "../index.js"` pulls the whole
translator registry (which imports `@/lib` DB paths that hang plain-node
record). `rust-anything.json` therefore points `unit`/`file` at
`rust/cursor-resp/oracle.mjs` — a verbatim copy of the function — and
`.cursor-to-openai.orig.js` is the same function kept beside the adapter.

## Adapter

`wireSafe()` mirrors `wDyn`: functions, symbols, BigInt, circular refs,
and non-plain-prototype objects delegate to `.cursor-to-openai.orig.js`.
Symbol/function args are wire-unencodable (JSON.stringify drops them);
excluded from parity/fuzz which run at the `index.cjs` layer — the gate
is the same proven pattern as openai-format/max-tokens.

Parity harnesses normalize `Date` values recursively before
`deepStrictEqual` (two Invalid Dates are never reference-equal — NaN
time — a harness artifact, not a port divergence).
