# Claude signature validation (`open-sse/utils/claudeSignature.js`)

Status: **RUST_PASS** — `rust/claude-signature` crate, N-API.

## Contract

- `stripCachePrefix`: `(rawSignature || "").trim()`, then everything after
  the FIRST `#` (UTF-16 index) trimmed; falsy → `""`; truthy non-string →
  TypeError `(rawSignature || "").trim is not a function` (arrays are
  truthy, incl. `[]`).
- `hasClaudeSignaturePrefix`: stripped sig non-empty and starts with `E`/`R`.
- `isValidClaudeSignature`: len ≤ 32MiB (UTF-16 units); `E`-form = single
  base64 layer decoding to first byte `0x12`; `R`-form = outer base64 →
  UTF-8 string → inner base64 → first byte `0x12`. Decode errors → `false`.
- Node `Buffer.from(s,"base64")` leniency replicated: `+`/`/` AND `-`/`_`
  alphabets, non-alphabet chars skipped, `=` terminates, unpadded tails emit.

## Verification

- Recorded diff: 24/24 (18 throw paths). Manual parity: 44/44 incl. real
  E/R-form vectors, `#` cache prefixes, non-string inputs.
- fmt/clippy/test clean; consumer `translator/formats/claude.js` verified.
