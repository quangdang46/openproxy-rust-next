# reasoningContentInjector — assistant `reasoning_content` placeholder injection

Source: `js/9router/open-sse/utils/reasoningContentInjector.js` (9Router
`open-sse/utils/reasoningContentInjector.js`, 76 lines).
Crate: `rust/reasoning-content-injector` (N-API).

## Ported (RUST_PASS)

- `injectReasoningContent({ provider, model, body })` — the only export;
  the whole module is pure data transformation, fully ported.

### Rule resolution

- `providerRuleFor(provider)` = `PROVIDERS[provider]?.reasoningInject`.
  Only four registry entries define it — `deepseek`, `minimax`,
  `minimax-cn`, `opencode` — all `{ scope: "all" }`
  (`open-sse/providers/registry/{deepseek,minimax,minimax-cn,opencode}.js`).
  The port embeds this as a static table keyed by JS `ToPropertyKey`
  coercion (arrays/numbers/bools coerce; `["deepseek"]` hits).
- `MODEL_RULES` (first match wins): `/^kimi-/i` → `scope: "toolCalls"`,
  `/deepseek/i` → `scope: "all"`, tested against `String(model || "")`.
  Case-insensitive matching replicates ECMAScript `Canonicalize`
  (single-char `toUppercase`, multi-char expansions rejected).
- `rule = providerRule || modelRule` — provider rule always wins when
  present; otherwise the first matching model rule; otherwise no rule.

### Injection (`shouldInject` / `applyRule`)

- Only `role === "assistant"` messages are candidates; an existing
  non-empty string `reasoning_content` is preserved; `toolCalls` scope
  requires a non-empty array `tool_calls`; `all` scope injects unconditionally.
- Injected value is `reasoning_content: " "` via `{ ...m, reasoning_content }`
  (copy-on-write; original message objects are never mutated).
- `body?.messages` falsy → body returned unchanged. Truthy non-array
  `messages` throws `TypeError: body.messages.map is not a function`
  — except `Uint8Array` (`$bytes`), whose `.map` exists and is the
  identity for numeric elements (result stays a `Uint8Array`).
- Result is `{ ...body, messages }` — own-enumerable spread; `messages`
  keeps its original key position.

### DeepSeek v4 alias (`applyDeepSeekV4ProAlias`)

- Runs for every call, before rule application, independent of `rule`.
- `DEEPSEEK_V4_PRO_ALIASES[model]` via `ToPropertyKey`:
  `deepseek-v4-pro-max` → `model: "deepseek-v4-pro"`,
  `extra_body.thinking.type: "enabled"`, `reasoning_effort: "max"`;
  `deepseek-v4-pro-none` → `type: "disabled"`, `reasoning_effort` deleted.
- Only when `provider === "deepseek"` (strict) and `body` is truthy.
- `extra_body`/`thinking` are rebuilt with JS spread semantics
  (`...(x || {})`): objects clone, strings/arrays/typed-arrays contribute
  indexed elements, other primitives contribute nothing.

### Destructure contract

- `injectReasoningContent(null)` →
  `TypeError: Cannot destructure property 'provider' of 'object null' as it is null.`
- `undefined`/missing arg →
  `TypeError: Cannot destructure property 'provider' of 'undefined' as it is undefined.`
- Primitives, arrays, and marker objects destructure to `undefined`
  properties (no throw) and return `undefined` when no rule applies.

## Wire/marker semantics replicated

- `$undefined`, `$num` (NaN/±Infinity/-0), `$utf16` (lone-surrogate
  strings), `$bytes` (Uint8Array), `$map`, `$set`, `$date`.
- JS truthiness, `String()`/`ToPropertyKey` coercion, UTF-16 code-unit
  string spreading (lone surrogates stay lone via `$utf16`),
  `Object.entries`-free own-enumerable spread.

## Verification

- `rust-anything diff`: 53/53 recorded cases (4 throw paths:
  destructure null + three `messages.map` TypeErrors), including a
  hand-written `inputs.jsonl` covering all four providers, model rules,
  both aliases, coercion edges, and every marker type.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (6 tests) — clean.
- `rust-anything gate`: all checks pass except `build`, which fails
  env-wide (`manifest path .\Cargo.toml does not exist` — known tooling
  issue; `.node` produced via `cargo build --release` + DLL copy).
- Repo test `tests/unit/reasoningContentInjector.test.js`: 12/12 pass
  against the Rust-backed module.
- JS module `open-sse/utils/reasoningContentInjector.js` is now a thin
  N-API adapter; no JS fallback remains.
