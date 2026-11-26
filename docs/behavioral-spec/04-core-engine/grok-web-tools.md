# `open-sse/executors/grok-web-tools.js` — Grok Web client-tool bridge

Source: `js/9router/open-sse/executors/grok-web-tools.js` (462 lines, 7 exports,
no imports — fully self-contained).
Port: `rust/grok-web-tools` (`grok-web-tools-rs` N-API crate). Adapter:
`grok-web-tools.js` delegates all seven exports.

Consumer: `open-sse/executors/grok-web.js` imports 5 of 7
(`buildToolRegistry`, `buildGrokMessage`, `mapNativeToolCard`,
`parseClientToolCallMarkup`, `hasOpenToolCallMarkup`).
`buildClientToolManifest`/`stripClientToolManifest` are exported for
completeness (manifest is also used internally by `buildGrokMessage`).
No dedicated unit suite — executor is browser/network-bound; module-load
verified.

## What it does

Grok's web stream exposes four native tool cards (bash / readFile /
webSearch / browsePage). When the client declares OpenAI `tools`, the bridge
(1) injects a `CLIENT_TOOLS` manifest into the prompt so Grok can call
arbitrary tools via `<tool_call>` markup, and (2) maps native cards onto the
best-matching declared tool by name/description/schema scoring — emitting
standard OpenAI `tool_calls` in both cases.

## Exports (all ported)

| Export | Behavior |
|---|---|
| `buildToolRegistry(body)` | Builds `{enabled, toolsByName: Map, lastUserText, executedToolKeys: Set, completedToolCalls}` from `body.tools`/`body.messages`/`body.tool_choice`. `tool_choice === "none"` → disabled empty registry. `tool_choice.function.name` (string) filters visible tools (`""` is falsy → no filter). Function tools need `type==="function"`, object `function`, non-blank trimmed string `name`; `parameters` defaults to `{type:"object",properties:{}}`. Duplicate names: last wins at first Map position. |
| `buildClientToolManifest(registry, toolChoice)` | `""` when `!registry.enabled`. Lines: fixed CLIENT_TOOLS preamble, `tool_choice=${JSON.stringify(toolChoice ?? "auto")}`, completed-call summaries (`- ${s}` per element), priority-ordered tool list (`baseToolOrderScore` desc, stable by Map index) with `formatToolArgsSummary` (`args=`/`required=` segments) and optional `\n   description:` line. |
| `buildGrokMessage(messages, registry, toolChoice)` | Single-message Grok format. `buildClientToolManifest` runs FIRST (its errors precede `messages.length` TypeErrors). Backward user-scan uses `String(role \|\| "")`; forward loop uses `String(role \|\| "user")` with `developer→system`. `tool`/`assistant+tool_calls` messages before the last user index are dropped; `tool` content is wrapped in `CLIENT TOOL RESULT …`; assistant tool_calls are JSON-stringified (`call.id`/`call.function` member reads — null/undefined elements throw `Cannot read properties of … (reading 'id')`). Last user message emitted bare; others `role: text`; manifest appended when non-blank; joined `\n\n`. |
| `mapNativeToolCard(card, cardId, registry)` | `null` when `!registry.enabled`, card nullish, or non-object. `cardId \|\| call_${crypto.randomUUID()}` — **nondeterministic path**; port emits `{"$randcall":true}` revived by `index.cjs` to `call_${crypto.randomUUID()}`. Tries intents bash → readFile/read_file → webSearch → browsePage/browse_page; each requires truthy object `args`, a positive `toolScore` pick, non-executed `semanticToolKey`. |
| `parseClientToolCallMarkup(text, registry)` | `null` when disabled or `!text.includes("<tool_call>")` (raw `.includes` — TypeErrors for non-strings except arrays/typed arrays which have `.includes`). Scans `<tool_call>…</tool_call>` blocks, `JSON.parse(trim)` each, requires string `name` in `toolsByName`, `adaptArguments` + executed-key dedup; `id` = trimmed string `parsed.id` or uuid fallback. Returns call array or `null`. |
| `hasOpenToolCallMarkup(text)` | `/<tool(?:_call)?$\|<tool_call[^>]*$/.test(text)` (ToString coercion) OR (`text.includes("<tool_call>") && !text.includes("</tool_call>")`). |
| `stripClientToolManifest(text)` | `String(text \|\| "").replace(/CLIENT_TOOLS: [\s\S]*?(?=\n\n\|$)/, "").trim()` — removes from first `CLIENT_TOOLS: ` to just before the first `\n\n` (or end). |

## Port internals

- Registry crosses the wire as `{enabled, toolsByName: {$map|$set|$bytes|$buffer|array},
  lastUserText, executedToolKeys: {$set|$map}, completedToolCalls}` — the
  `buildToolRegistry` return shape. `.values()/.get()/.has()` reproduce real
  JS method availability per container kind (typed arrays and arrays have
  `.values()`; `$set` has no `.get`; plain objects/strings throw the exact
  V8 messages incl. the spread variant `… is not a function or its return
  value is not iterable`).
- Internal strings are UTF-16 units end-to-end (lone surrogates survive in
  tool names, summaries, markup, manifest).
- `JSON.parse` engine copied from `claude-cloaking` (`$utf16obj` for
  non-UTF16 keys, duplicate-key last-wins, depth cap); `JSON.stringify`
  engine added here with JS key ordering (canonical array indices first),
  `undefined`-drops, `$bytes→{"0":…}`, `$buffer→{"type":"Buffer","data":…}`,
  `$date→toJSON`, `$bigint→TypeError`.
- `semanticToolKey`/`summarizeCompletedToolCall`: `Object.keys` sorted
  (UTF-16 lexicographic), `normalizeLike` (whitespace-collapse + strip
  `["'\`]` + lowercase) for keys, `String(v).slice(0,60)` briefs.
- `adaptArguments`: `{...args}` spread (string→index keys), seven
  `"x" in properties && !hasValue(out.x)` remaps reading original `args`,
  `required` defaults via `defaultRequiredValue` (`Grok Web ${intent} tool
  call`), then schema-known-key filtering with `Object.keys` order.
- Tool classifiers replicate every regex with JS `\b` → scoped `(?-u:\b)`
  and JS `.` → `[^\n\r\u2028\u2029]`; `tool.name.toLowerCase()` TypeErrors
  propagate verbatim.
- `toolScore` intent branches (bash/readFile/webSearch|browsePage) ported
  line-for-line incl. `wantsUrlFetch(userText)` and meta/memory penalties.

## Bugs caught by parity/fuzz/diff

- `member_get` missed array index reads (`record["0"]` on `[1,2]` args →
  `5(1, 2)` not `5(undefined, undefined)`).
- Backward user-scan in `buildGrokMessage` uses `|| ""`, forward loop `||
  "user"` — mixing them dropped tool messages.
- `registry.enabled`/`completedToolCalls`/`toolsByName` member reads on
  nullish/non-object registries throw exact V8 TypeErrors; `.values()` on
  typed arrays/arrays iterates elements; `TypedArray.map` coerces `- N` →
  `NaN` → `0` (manifest lines become literal `0`).
- `forcedToolChoiceName` returning `""` is falsy → no visible-tools filter.
- `defaultRequiredValue` embeds the real `intent` (`Grok Web browsePage tool
  call`), not a constant.
- `completed_tool_calls` returns POST-map items (`- ${s}` strings for
  arrays; coerced numbers for typed arrays) — manifest no longer re-prefixes.
- `hasOpenToolCallMarkup`/`parseClientToolCallMarkup` `.includes` exists on
  arrays/typed arrays (element/SameValueZero or NaN-never-matches), not just
  strings.

## Documented divergences

- `$date`/`Date` args → `Date.prototype.toString` is tz-bound
  (`GMT+0800 (Indochina Time)` needs ICU); port emits `"Invalid Date"`
  exactly and ISO-approximates valid dates — same class as
  gemini-web-mode-selection. Unreachable in production (tool names/args are
  strings); excluded from fuzz pools.
- `crypto.randomUUID()` fallback ids (`cardId`/`parsed.id` falsy) emit
  `call_<uuid>` — nondeterministic by design; recorded inputs always supply
  ids; parity normalizes the `call_*` shape.

## Verification

- `rust-anything record`: **1812 cases** (158 throws) — `diff` **1812/1812**.
- Curated parity: **589/589**; fuzz: **80,000/80,000** (40k re-run post-gates).
- `cargo fmt`/`clippy`/`test` clean; `grok-web.js` loads clean.
