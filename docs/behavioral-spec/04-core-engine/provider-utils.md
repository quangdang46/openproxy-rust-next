# `open-sse/services/provider.js` — provider format/transport resolution

Source: `js/9router/open-sse/services/provider.js` (177 lines, 7 exports).
Port: `rust/provider-utils` (`providerutils-rs` N-API crate).
Adapter: `provider.js` re-exports the native functions; only
`normalizeThinkingConfig` keeps a JS body (edit replay).

## Exports

| Export | Behavior |
|---|---|
| `resolveOpenAICompatibleApiType(provider, credentials=null)` | `credentials.providerSpecificData.apiType` wins when `"chat"`/`"responses"`; else `"responses"` iff `provider` is a string containing `"responses"`, else `"chat"`. |
| `detectFormat(body)` | Shape-sniffs the request body → `"openai-responses"` / `"antigravity"` / `"gemini"` / `"openai"` / `"claude"`. Order: `input` (array/string, no `messages`) → `request.contents` + `userAgent==="antigravity"` → `contents` array → OpenAI indicators (`stream_options`, `response_format` truthy; `logprobs`, `top_logprobs`, `n`, `presence_penalty`, `frequency_penalty` defined; `logit_bias`, `user` truthy) → Claude block. |
| `getTargetFormat(provider, credentials=null)` | `openai-compatible-*` → apiType-derived `"openai"`/`"openai-responses"`; `anthropic-compatible-*` → `"claude"`; else `PROVIDERS[provider].format || "openai"`. |
| `resolveTransport(provider, sourceFormat)` | `PROVIDERS[provider].transports` — first entry whose `format === sourceFormat` (strict), else `null`; non-array/empty → `null`. |
| `isLastMessageFromUser(body)` | `body.messages || body.contents`; falsy/zero `.length` → `true`; else `messages[length-1]?.role === "user"`. |
| `hasThinkingConfig(body)` | `!!(body.reasoning_effort || body.thinking?.type === "enabled")`. |
| `normalizeThinkingConfig(body)` | Deletes `body.thinking` in place when `!isLastMessageFromUser(body) && lastMessage?.role !== "tool"`; returns `body`. |

## Claude discrimination details (detectFormat)

Inside `messages[]` with `firstMsg.content` a non-empty-truthy array whose
first element has `type === "text"` and `body.model?.includes("/")` is falsy:

1. `body.system` truthy or `body.anthropic_version` truthy → `"claude"`.
2. Three **eager** `.some()` passes over `firstMsg.content` (all run before any
   return): `image`+`source.type==="base64"` → claude; `image_url`+truthy
   `image_url.url` → openai; `tool_use`/`tool_result` → claude. Decision order:
   claude-image, openai-image, claude-tool.
3. A `null` element throws `TypeError` when a pass reaches it (passes stop at
   first match, so a null after a match in an earlier pass is never read).

`body.model?.includes("/")`: `null`/`undefined` model → falsy (branch entered);
string → substring; array → `Array.prototype.includes`; other non-nullish →
`TypeError: body.model.includes is not a function`.

After the content-array branch (or when content isn't an array):
`body.system !== undefined || body.anthropic_version` truthy → `"claude"`
(any defined `system`, including `null`, qualifies here — note this differs
from step 1's truthy check).

## PROVIDERS embedding

`PROVIDERS` (103 providers, ~29 KB serialized) is embedded as
`rust/provider-utils/providers.json` at port time — functions are absent from
the registry anyway. **Staleness contract:** regenerate
(`gen-providers-json.mjs`) whenever `open-sse/providers/registry/` changes;
`rust-anything diff` does not detect registry drift. Inherited-key lookups
(`"__proto__"`, `"constructor"`, …) resolve to `undefined` fields in JS,
coinciding with the port's absent-key fallback.

## Mutation handling

`normalizeThinkingConfig` mutates `body` (`delete body.thinking`). The port
returns `{edits, body}` where `body` is the mutated clone; `edits` is an
ordered `[{op:"delete",path:["thinking"]}]` list replayed by the JS adapter
onto the caller's object (fail-open per edit). The adapter returns the
original (mutated) object, preserving identity semantics.

## Verification

- `rust-anything record --count 0 --inputs inputs.jsonl`: **950 cases**
  (10 throws) → `rust-anything diff`: **950/950 match** (stale-fingerprint
  warning expected post-adapter).
- `parity-manual.mjs`: **896/896** vs original (pre-adapter) and **896/896**
  through the adapter (verifies edit replay).
- `fuzz-parity.mjs`: **35,000/35,000** randomized bodies/provider/credential
  combos vs original.
- Repo tests: `kimi-responses-transport`, `muse-responses-wire`,
  `openai-compatible-apitype-resolution`, `opencode-go-models`,
  `opencode-go-muse-spark-responses`, `opencode-zen-models`,
  `provider-thinking-config` — **101/101 pass**.
- `cargo fmt`/`clippy`/`test` clean.
