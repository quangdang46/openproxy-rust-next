# DeepSeek proof-of-work (`open-sse/lib/deepseek-pow{,-hash}.js`)

Status: **RUST_PASS** — `rust/deepseek-pow` crate, N-API via `index.cjs`.

Source of truth: `js/9router/open-sse/lib/deepseek-pow-hash.js` and
`js/9router/open-sse/lib/deepseek-pow.js` @ 9Router baseline commit.

## Contract

- Algorithm: `"DeepSeekHashV1"` — SHA3-256 (Keccak-f[1600]) variant with
  round 0 skipped; challenge is a 64-char hex digest.
- `findDeepSeekPowNonce(prefix, challenge, difficulty)` — brute-force nonce
  starting at 0 until `DeepSeekHashV1(prefix + String(nonce))`'s first 32
  digest bytes match `challenge`; returns nonce or `-1`.
- `solveDeepSeekPow(algorithm, challenge, salt, difficulty, expireAt)` —
  validates inputs (algorithm string, 64-hex challenge, salt length 1–1024,
  difficulty int 1–250000, expireAt non-negative safe integer), builds
  prefix `` `${salt}_${expireAt}_` ``, returns the nonce.
- `solveDeepSeekPowAsync` — stays JS: `worker_threads` pool (max 2),
  timeout ≤30s, AbortSignal, worker path resolution. Not bridge-portable.

## Verification

- Recorded diff: 431/431 cases (365 throw paths).
- Manual parity: 60/60, including a real solvable challenge (nonce 7).
- `cargo fmt`, `clippy -D warnings`, `cargo test`: clean.
- JS integration: both sync exports delegate via `createRequire` →
  `rust/deepseek-pow/index.cjs`; Rust errors propagate (plain `Error`
  messages carry no `Error: ` prefix duplication — plain errors only).

## Notes

- JS coercion edge cases replicated: `Number()` parsing (hex/bin/octal/
  exponent/Infinity/NaN/whitespace/array/object), UTF-16 string units,
  `__proto__`/marker handling on the JSON wire.
- Keccak-f implemented with 64-bit hi/lo word pairs matching the JS
  reference exactly (23 rounds).
