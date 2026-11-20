# CLI client detection (`open-sse/utils/clientDetector.js`)

Status: **RUST_PASS** — `rust/client-detector` crate, N-API, both exports ported.

## Contract

- `detectClientTool(headers = {}, body = {})` → `"claude" | "gemini-cli" |
  "antigravity" | "codex" | "github-copilot" | "deepseek-tui" | null`.
  Order matters: `body.userAgent === "antigravity"` is checked after all
  header reads but before the UA heuristics. Header values go through
  `(v || "").toLowerCase()` — truthy non-strings throw the V8 TypeError.
  `headers`/`body` `undefined` → default `{}`; `null` throws on property
  access (`user-agent` first, `userAgent` second).
- `isNativePassthrough(clientTool, provider)` → bool. Falsy `clientTool` →
  false. `NATIVE_PAIRS[clientTool]` uses JS property-key coercion —
  `__proto__`/`constructor`/Object.prototype members are truthy non-arrays
  → `nativeProviders.includes is not a function` TypeError. `provider` must
  be a string (`provider.startsWith is not a function` / null-undefined
  property-access TypeErrors otherwise); `anthropic-compatible*` normalizes
  to `"anthropic"`.

## Verification

- Recorded diff: **344/344** (20 throw paths) against the pre-integration
  corpus. Post-integration the source hash changed (delegation), so
  `rust-anything diff` reports "stale recording" — expected; the corpus in
  `cases.jsonl`/`recorded-from.json` remains the parity evidence.
- `cargo fmt`/`clippy -D warnings`/`cargo test` clean (3/3).
- Consumers: `force-stream-config.test.js`, `minimax-transport-target-format.test.js`
  4/4 pass; manual smoke covers claude/codex/antigravity/null paths.
- `index.cjs` `__proto__` decode fix reapplied (refresh regenerates it).
